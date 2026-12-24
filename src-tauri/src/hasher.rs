use crate::models::ScanProgressEvent;
use crate::policy::ScanPolicy;
use crate::scanner::ScannedFile;
use crate::state::AppState;
use rayon::prelude::*;
use same_file::Handle;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Instant;

const PARTIAL_CHUNK_SIZE: usize = 4 * 1024;            // 4 KB head + 4 KB tail
const SMALL_FILE_THRESHOLD: u64 = (PARTIAL_CHUNK_SIZE as u64) * 2; // 8 KB
const LARGE_GROUP_THRESHOLD: u64 = 1024 * 1024;        // 1 MB -> heavy-first group processing
const SEQUENTIAL_IO_THRESHOLD: u64 = 4 * 1024 * 1024;  // >= 4 MB -> read 1 file at a time (no HDD thrashing)
const FULL_BUFFER_SIZE: usize = 1024 * 1024;           // 1 MB sequential read buffer
const CANCEL_CHECK_INTERVAL: usize = 4 * 1024 * 1024;  // Check cancel/policy every 4 MB
const FAST_SAMPLE_POINTS: usize = 16;                  // 16 evenly-spaced 64 KB chunks = 1 MB total
const FAST_SAMPLE_CHUNK: usize = 64 * 1024;
const FAST_SAMPLE_TOTAL_BYTES: u64 = (FAST_SAMPLE_POINTS * FAST_SAMPLE_CHUNK) as u64;
const PROGRESS_THROTTLE_MS: u64 = 110;

pub struct HashPipelineOutput {
    pub confirmed: Vec<(String, Vec<ScannedFile>)>,
    pub skipped_by_policy: usize,
    pub stopped_early: bool,
}

fn format_size_tag(bytes: u64) -> String {
    if bytes >= 1024 * 1024 * 1024 {
        format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    } else if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.0} KB", bytes as f64 / 1024.0)
    } else {
        format!("{} B", bytes)
    }
}

fn label_with_size(file: &ScannedFile) -> String {
    format!("{} ({})", file.file_name, format_size_tag(file.size_bytes))
}

fn planned_bytes_for(file: &ScannedFile, policy: &ScanPolicy) -> u64 {
    if policy.should_fast_verify(file.size_bytes, &file.extension) {
        FAST_SAMPLE_TOTAL_BYTES
    } else {
        file.size_bytes
    }
}

fn potential_reclaimable(group: &[ScannedFile]) -> u64 {
    if group.len() <= 1 {
        return 0;
    }
    group[0]
        .size_bytes
        .saturating_mul((group.len() - 1) as u64)
}

fn saturating_sub_u64(atom: &AtomicU64, delta: u64) {
    let _ = atom.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |curr| {
        Some(curr.saturating_sub(delta))
    });
}

fn saturating_sub_usize(atom: &AtomicUsize, delta: usize) {
    let _ = atom.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |curr| {
        Some(curr.saturating_sub(delta))
    });
}

pub fn group_by_format_and_size(files: Vec<ScannedFile>) -> Vec<Vec<ScannedFile>> {
    let mut buckets: HashMap<(String, u64), Vec<ScannedFile>> = HashMap::new();
    for file in files {
        buckets
            .entry((file.extension.clone(), file.size_bytes))
            .or_default()
            .push(file);
    }
    let mut groups: Vec<Vec<ScannedFile>> =
        buckets.into_values().filter(|g| g.len() > 1).collect();
    groups.sort_by(|a, b| {
        potential_reclaimable(b)
            .cmp(&potential_reclaimable(a))
            .then_with(|| b[0].size_bytes.cmp(&a[0].size_bytes))
    });
    groups
}

pub fn filter_hardlinks(groups: Vec<Vec<ScannedFile>>) -> (Vec<Vec<ScannedFile>>, usize) {
    let mut skipped_hardlinks = 0usize;
    let mut cleaned = Vec::with_capacity(groups.len());

    for group in groups {
        let mut seen: HashSet<Handle> = HashSet::with_capacity(group.len());
        let mut unique = Vec::with_capacity(group.len());
        for file in group {
            match Handle::from_path(&file.path) {
                Ok(handle) => {
                    if seen.insert(handle) {
                        unique.push(file);
                    } else {
                        skipped_hardlinks += 1;
                    }
                }
                Err(_) => unique.push(file),
            }
        }
        if unique.len() > 1 {
            cleaned.push(unique);
        }
    }

    (cleaned, skipped_hardlinks)
}

fn read_up_to(file: &mut File, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut total = 0;
    while total < buf.len() {
        let n = file.read(&mut buf[total..])?;
        if n == 0 {
            break;
        }
        total += n;
    }
    Ok(total)
}

fn compute_partial_hash(path: &Path, size: u64) -> std::io::Result<(String, u64)> {
    let mut file = File::open(path)?;
    let mut hasher = blake3::Hasher::new();

    if size <= SMALL_FILE_THRESHOLD {
        let mut buf = [0u8; SMALL_FILE_THRESHOLD as usize];
        let n = read_up_to(&mut file, &mut buf)?;
        hasher.update(&buf[..n]);
        return Ok((hasher.finalize().to_hex().to_string(), n as u64));
    }

    let mut buf = [0u8; PARTIAL_CHUNK_SIZE];
    let head_n = read_up_to(&mut file, &mut buf)?;
    hasher.update(&buf[..head_n]);

    let tail_offset = size.saturating_sub(PARTIAL_CHUNK_SIZE as u64);
    file.seek(SeekFrom::Start(tail_offset))?;
    let tail_n = read_up_to(&mut file, &mut buf)?;
    hasher.update(&buf[..tail_n]);

    Ok((
        hasher.finalize().to_hex().to_string(),
        (head_n + tail_n) as u64,
    ))
}

/// 16-point 64 KB BLAKE3 verification (1 MB total spread across the entire file)
fn compute_fast_sample_hash(
    file_item: &ScannedFile,
    state: &AppState,
    bytes_read_counter: &AtomicU64,
) -> FullHashOutcome {
    let Ok(mut file) = File::open(&file_item.path) else {
        return FullHashOutcome::Aborted;
    };
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; FAST_SAMPLE_CHUNK];
    let max_offset = file_item.size_bytes.saturating_sub(FAST_SAMPLE_CHUNK as u64);

    for i in 0..FAST_SAMPLE_POINTS {
        if state.is_cancelled() || state.is_stop_early() {
            return FullHashOutcome::Aborted;
        }
        let offset = if FAST_SAMPLE_POINTS > 1 {
            (max_offset as u128 * i as u128 / (FAST_SAMPLE_POINTS - 1) as u128) as u64
        } else {
            0
        };
        if file.seek(SeekFrom::Start(offset)).is_err() {
            return FullHashOutcome::Aborted;
        }
        let Ok(n) = read_up_to(&mut file, &mut buf) else {
            return FullHashOutcome::Aborted;
        };
        hasher.update(&buf[..n]);
        bytes_read_counter.fetch_add(n as u64, Ordering::Relaxed);
    }

    FullHashOutcome::Hashed(format!("f16:{}", hasher.finalize().to_hex()))
}

enum FullHashOutcome {
    Hashed(String),
    SkippedByPolicy(u64),
    Aborted,
}

fn compute_full_hash_live<F>(
    file_item: &ScannedFile,
    state: &AppState,
    bytes_read_counter: &AtomicU64,
    on_chunk: F,
) -> FullHashOutcome
where
    F: Fn(),
{
    let Ok(mut file) = File::open(&file_item.path) else {
        return FullHashOutcome::Aborted;
    };
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; FULL_BUFFER_SIZE];
    let mut read_for_file: u64 = 0;
    let mut since_check: usize = 0;

    loop {
        let Ok(n) = file.read(&mut buf) else {
            return FullHashOutcome::Aborted;
        };
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        read_for_file = read_for_file.saturating_add(n as u64);
        bytes_read_counter.fetch_add(n as u64, Ordering::Relaxed);
        since_check += n;

        if since_check >= CANCEL_CHECK_INTERVAL {
            since_check = 0;
            if state.is_cancelled() || state.is_stop_early() {
                return FullHashOutcome::Aborted;
            }
            let policy = state.current_policy();
            if !policy.matches_file(
                file_item.category,
                &file_item.extension,
                file_item.size_bytes,
                file_item.in_dev_or_cache,
            ) {
                let unread = file_item.size_bytes.saturating_sub(read_for_file);
                return FullHashOutcome::SkippedByPolicy(unread);
            }
            on_chunk();
        }
    }

    FullHashOutcome::Hashed(hasher.finalize().to_hex().to_string())
}

fn build_io_pool() -> rayon::ThreadPool {
    let threads = std::thread::available_parallelism()
        .map(|n| n.get().clamp(2, 4))
        .unwrap_or(4);
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .expect("Failed to create I/O thread pool")
}

#[cfg(test)]
pub fn find_confirmed_duplicates<F>(
    size_groups: Vec<Vec<ScannedFile>>,
    state: &AppState,
    on_progress: F,
) -> Result<Vec<(String, Vec<ScannedFile>)>, String>
where
    F: Fn(&str, usize, usize, &str) + Sync,
{
    let out = find_confirmed_duplicates_live(size_groups, 0, state, |ev| {
        on_progress(&ev.stage, ev.processed, ev.total.unwrap_or(0), &ev.current_item);
    })?;
    Ok(out.confirmed)
}

pub fn find_confirmed_duplicates_live<F>(
    size_groups: Vec<Vec<ScannedFile>>,
    initial_skipped: usize,
    state: &AppState,
    on_progress: F,
) -> Result<HashPipelineOutput, String>
where
    F: Fn(ScanProgressEvent) + Sync,
{
    let io_pool = build_io_pool();
    let skipped_counter = AtomicUsize::new(initial_skipped);
    let confirmed_counter = AtomicUsize::new(0);

    // --- STAGE 2: Partial BLAKE3 (4 KB head + 4 KB tail), ordered heavy-first ---
    let candidates: Vec<ScannedFile> = size_groups.into_iter().flatten().collect();
    let total_partial_items = AtomicUsize::new(candidates.len());
    let processed_partial = AtomicUsize::new(0);
    let partial_bytes_read = AtomicU64::new(0);
    let stage2_start = Instant::now();
    let last_emit_ms = AtomicU64::new(0);

    let emit_throttled = |stage: &str,
                          processed: usize,
                          total: usize,
                          bytes_proc: u64,
                          bytes_tot: Option<u64>,
                          started: Instant,
                          item: &str,
                          force: bool| {
        let elapsed_ms = started.elapsed().as_millis() as u64;
        if !force {
            let prev = last_emit_ms.load(Ordering::Relaxed);
            if elapsed_ms.saturating_sub(prev) < PROGRESS_THROTTLE_MS {
                return;
            }
            if last_emit_ms
                .compare_exchange(prev, elapsed_ms, Ordering::Relaxed, Ordering::Relaxed)
                .is_err()
            {
                return;
            }
        } else {
            last_emit_ms.store(elapsed_ms, Ordering::Relaxed);
        }
        let speed = if elapsed_ms > 80 {
            (bytes_proc.saturating_mul(1000)) / elapsed_ms
        } else {
            0
        };
        on_progress(ScanProgressEvent {
            stage: stage.to_string(),
            processed,
            total: Some(total),
            bytes_processed: bytes_proc,
            bytes_total: bytes_tot,
            speed_bytes_per_sec: speed,
            confirmed_groups_so_far: confirmed_counter.load(Ordering::Relaxed),
            skipped_by_policy: skipped_counter.load(Ordering::Relaxed),
            current_item: item.to_string(),
        });
    };

    let mut partial_buckets: HashMap<String, Vec<ScannedFile>> = HashMap::new();
    for chunk in candidates.chunks(64) {
        if state.is_cancelled() {
            return Err("Scan cancelled by user".to_string());
        }
        if state.is_stop_early() {
            break;
        }
        let policy = state.current_policy();
        let chunk_results: Vec<(String, ScannedFile)> = io_pool.install(|| {
            chunk
                .par_iter()
                .filter_map(|file| {
                    if state.is_cancelled() || state.is_stop_early() {
                        return None;
                    }
                    if !policy.matches_file(
                        file.category,
                        &file.extension,
                        file.size_bytes,
                        file.in_dev_or_cache,
                    ) {
                        skipped_counter.fetch_add(1, Ordering::Relaxed);
                        saturating_sub_usize(&total_partial_items, 1);
                        return None;
                    }
                    let (hash, read_b) = compute_partial_hash(&file.path, file.size_bytes).ok()?;
                    let bp = partial_bytes_read.fetch_add(read_b, Ordering::Relaxed) + read_b;
                    let done = processed_partial.fetch_add(1, Ordering::Relaxed) + 1;
                    let tot = total_partial_items.load(Ordering::Relaxed);
                    emit_throttled(
                        "hashing_partial",
                        done,
                        tot,
                        bp,
                        None,
                        stage2_start,
                        &file.file_name,
                        false,
                    );
                    let key = format!("{}:{}:{}", file.extension, file.size_bytes, hash);
                    Some((key, file.clone()))
                })
                .collect()
        });
        for (k, f) in chunk_results {
            partial_buckets.entry(k).or_default().push(f);
        }
    }

    if state.is_cancelled() {
        return Err("Scan cancelled by user".to_string());
    }

    let mut confirmed_groups: Vec<(String, Vec<ScannedFile>)> = Vec::new();
    let mut full_groups: Vec<Vec<ScannedFile>> = Vec::new();

    for (key, group) in partial_buckets {
        if group.len() <= 1 {
            continue;
        }
        if group[0].size_bytes <= SMALL_FILE_THRESHOLD {
            confirmed_groups.push((key, group));
            confirmed_counter.fetch_add(1, Ordering::Relaxed);
        } else {
            full_groups.push(group);
        }
    }

    full_groups.sort_by(|a, b| {
        potential_reclaimable(b)
            .cmp(&potential_reclaimable(a))
            .then_with(|| b[0].size_bytes.cmp(&a[0].size_bytes))
    });

    if state.is_stop_early() {
        return Ok(HashPipelineOutput {
            confirmed: confirmed_groups,
            skipped_by_policy: skipped_counter.load(Ordering::Relaxed),
            stopped_early: true,
        });
    }

    // --- STAGE 3: Sequential 1MB Full BLAKE3 (or 16-pt >100MB Fast Verify) ---
    if !full_groups.is_empty() {
        let init_policy = state.current_policy();
        let init_items: usize = full_groups.iter().map(Vec::len).sum();
        let init_bytes: u64 = full_groups
            .iter()
            .flat_map(|g| g.iter())
            .map(|f| planned_bytes_for(f, &init_policy))
            .sum();

        let effective_total_items = AtomicUsize::new(init_items);
        let effective_total_bytes = AtomicU64::new(init_bytes);
        let processed_full = AtomicUsize::new(0);
        let bytes_read_full = AtomicU64::new(0);
        let stage3_start = Instant::now();
        last_emit_ms.store(0, Ordering::Relaxed);

        let first_label = label_with_size(&full_groups[0][0]);
        emit_throttled(
            "hashing_full",
            0,
            init_items,
            0,
            Some(init_bytes),
            stage3_start,
            &first_label,
            true,
        );

        let (large_groups, small_groups): (Vec<Vec<ScannedFile>>, Vec<Vec<ScannedFile>>) =
            full_groups
                .into_iter()
                .partition(|g| g[0].size_bytes >= LARGE_GROUP_THRESHOLD);

        let hash_single_group = |group: Vec<ScannedFile>| -> Vec<(String, Vec<ScannedFile>)> {
            let policy = state.current_policy();
            let mut eligible = Vec::with_capacity(group.len());
            for f in group {
                if policy.matches_file(f.category, &f.extension, f.size_bytes, f.in_dev_or_cache) {
                    eligible.push(f);
                } else {
                    skipped_counter.fetch_add(1, Ordering::Relaxed);
                    saturating_sub_usize(&effective_total_items, 1);
                    saturating_sub_u64(&effective_total_bytes, planned_bytes_for(&f, &init_policy));
                }
            }
            if eligible.len() <= 1 {
                if let Some(lone) = eligible.first() {
                    saturating_sub_usize(&effective_total_items, 1);
                    saturating_sub_u64(&effective_total_bytes, planned_bytes_for(lone, &init_policy));
                }
                return Vec::new();
            }

            // Decide verification mode ONCE for the whole group so copies stay comparable
            let use_fast_sample =
                policy.should_fast_verify(eligible[0].size_bytes, &eligible[0].extension);
            let use_sequential = eligible[0].size_bytes >= SEQUENTIAL_IO_THRESHOLD;

            // Adjust planned total bytes if user toggled fast_verify_large live mid-scan
            let init_fast =
                init_policy.should_fast_verify(eligible[0].size_bytes, &eligible[0].extension);
            if use_fast_sample && !init_fast {
                let saved = eligible[0]
                    .size_bytes
                    .saturating_sub(FAST_SAMPLE_TOTAL_BYTES)
                    .saturating_mul(eligible.len() as u64);
                saturating_sub_u64(&effective_total_bytes, saved);
            } else if !use_fast_sample && init_fast {
                let added = eligible[0]
                    .size_bytes
                    .saturating_sub(FAST_SAMPLE_TOTAL_BYTES)
                    .saturating_mul(eligible.len() as u64);
                effective_total_bytes.fetch_add(added, Ordering::Relaxed);
            }

            let process_one = |file: ScannedFile| -> Option<(String, ScannedFile)> {
                if state.is_cancelled() || state.is_stop_early() {
                    return None;
                }
                let lbl = label_with_size(&file);
                let outcome = if use_fast_sample {
                    compute_fast_sample_hash(&file, state, &bytes_read_full)
                } else {
                    compute_full_hash_live(&file, state, &bytes_read_full, || {
                        emit_throttled(
                            "hashing_full",
                            processed_full.load(Ordering::Relaxed),
                            effective_total_items.load(Ordering::Relaxed),
                            bytes_read_full.load(Ordering::Relaxed),
                            Some(effective_total_bytes.load(Ordering::Relaxed)),
                            stage3_start,
                            &lbl,
                            false,
                        );
                    })
                };
                match outcome {
                    FullHashOutcome::Hashed(hash) => {
                        let done = processed_full.fetch_add(1, Ordering::Relaxed) + 1;
                        emit_throttled(
                            "hashing_full",
                            done,
                            effective_total_items.load(Ordering::Relaxed),
                            bytes_read_full.load(Ordering::Relaxed),
                            Some(effective_total_bytes.load(Ordering::Relaxed)),
                            stage3_start,
                            &lbl,
                            false,
                        );
                        let key = format!("{}:{}:{}", file.extension, file.size_bytes, hash);
                        Some((key, file))
                    }
                    FullHashOutcome::SkippedByPolicy(unread) => {
                        skipped_counter.fetch_add(1, Ordering::Relaxed);
                        saturating_sub_usize(&effective_total_items, 1);
                        saturating_sub_u64(&effective_total_bytes, unread);
                        None
                    }
                    FullHashOutcome::Aborted => None,
                }
            };

            let hashed: Vec<(String, ScannedFile)> = if use_sequential {
                // Read large files ONE BY ONE sequentially to saturate HDD/SSD with zero thrashing
                eligible.into_iter().filter_map(process_one).collect()
            } else {
                io_pool.install(|| eligible.into_par_iter().filter_map(process_one).collect())
            };

            let mut buckets: HashMap<String, Vec<ScannedFile>> = HashMap::new();
            for (k, f) in hashed {
                buckets.entry(k).or_default().push(f);
            }
            buckets.into_iter().filter(|(_, g)| g.len() > 1).collect()
        };

        for group in large_groups {
            if state.is_cancelled() {
                return Err("Scan cancelled by user".to_string());
            }
            if state.is_stop_early() {
                break;
            }
            let found = hash_single_group(group);
            if !found.is_empty() {
                confirmed_counter.fetch_add(found.len(), Ordering::Relaxed);
                confirmed_groups.extend(found);
            }
        }

        if !state.is_stop_early() && !state.is_cancelled() {
            for chunk in small_groups.chunks(32) {
                if state.is_cancelled() {
                    return Err("Scan cancelled by user".to_string());
                }
                if state.is_stop_early() {
                    break;
                }
                let policy = state.current_policy();
                let mut eligible_files = Vec::new();
                for grp in chunk {
                    let mut keep_in_grp = Vec::new();
                    for f in grp {
                        if policy.matches_file(
                            f.category,
                            &f.extension,
                            f.size_bytes,
                            f.in_dev_or_cache,
                        ) {
                            keep_in_grp.push(f.clone());
                        } else {
                            skipped_counter.fetch_add(1, Ordering::Relaxed);
                            saturating_sub_usize(&effective_total_items, 1);
                            saturating_sub_u64(&effective_total_bytes, f.size_bytes);
                        }
                    }
                    if keep_in_grp.len() > 1 {
                        eligible_files.extend(keep_in_grp);
                    } else if let Some(lone) = keep_in_grp.first() {
                        saturating_sub_usize(&effective_total_items, 1);
                        saturating_sub_u64(&effective_total_bytes, lone.size_bytes);
                    }
                }

                if eligible_files.is_empty() {
                    emit_throttled(
                        "hashing_full",
                        processed_full.load(Ordering::Relaxed),
                        effective_total_items.load(Ordering::Relaxed),
                        bytes_read_full.load(Ordering::Relaxed),
                        Some(effective_total_bytes.load(Ordering::Relaxed)),
                        stage3_start,
                        "Skipped by live filter",
                        false,
                    );
                    continue;
                }

                let hashed: Vec<(String, ScannedFile)> = io_pool.install(|| {
                    eligible_files
                        .into_par_iter()
                        .filter_map(|file| {
                            if state.is_cancelled() || state.is_stop_early() {
                                return None;
                            }
                            match compute_full_hash_live(&file, state, &bytes_read_full, || {}) {
                                FullHashOutcome::Hashed(hash) => {
                                    let done = processed_full.fetch_add(1, Ordering::Relaxed) + 1;
                                    let lbl = label_with_size(&file);
                                    emit_throttled(
                                        "hashing_full",
                                        done,
                                        effective_total_items.load(Ordering::Relaxed),
                                        bytes_read_full.load(Ordering::Relaxed),
                                        Some(effective_total_bytes.load(Ordering::Relaxed)),
                                        stage3_start,
                                        &lbl,
                                        false,
                                    );
                                    let key =
                                        format!("{}:{}:{}", file.extension, file.size_bytes, hash);
                                    Some((key, file))
                                }
                                FullHashOutcome::SkippedByPolicy(unread) => {
                                    skipped_counter.fetch_add(1, Ordering::Relaxed);
                                    saturating_sub_usize(&effective_total_items, 1);
                                    saturating_sub_u64(&effective_total_bytes, unread);
                                    None
                                }
                                FullHashOutcome::Aborted => None,
                            }
                        })
                        .collect()
                });

                let mut buckets: HashMap<String, Vec<ScannedFile>> = HashMap::new();
                for (k, f) in hashed {
                    buckets.entry(k).or_default().push(f);
                }
                for (k, g) in buckets {
                    if g.len() > 1 {
                        confirmed_groups.push((k, g));
                        confirmed_counter.fetch_add(1, Ordering::Relaxed);
                    }
                }
            }
        }
    }

    if state.is_cancelled() {
        return Err("Scan cancelled by user".to_string());
    }

    Ok(HashPipelineOutput {
        confirmed: confirmed_groups,
        skipped_by_policy: skipped_counter.load(Ordering::Relaxed),
        stopped_early: state.is_stop_early(),
    })
}