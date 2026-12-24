use crate::hasher::{
    filter_hardlinks, find_confirmed_duplicates_live, group_by_format_and_size,
};
use crate::models::{
    DuplicateGroup, RefreshResult, ScanProgressEvent, ScanSummary, TrashResult, UndoResult,
};
use crate::policy::ScanPolicy;
use crate::ranker::rank_duplicate_group;
use crate::scanner::{clean_display_path, scan_folders, ScannedFile};
use crate::state::{AppState, TrackedFile, UndoEntry};
use crate::undo::execute_undo;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, State};

fn now_unix_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn prune_state_ids(
    state: &AppState,
    removed_ids: &[u64],
) -> Result<(usize, usize, Vec<(u64, TrackedFile)>), String> {
    let removed_set: HashSet<u64> = removed_ids.iter().copied().collect();

    let mut reg = state.file_registry.lock().map_err(|_| "State lock failed")?;
    let mut groups = state.group_members.lock().map_err(|_| "State lock failed")?;

    for id in removed_ids {
        reg.remove(id);
    }

    let mut resolved_keys = Vec::new();
    for (group_id, members) in groups.iter_mut() {
        members.retain(|id| !removed_set.contains(id));
        if members.len() <= 1 {
            resolved_keys.push(group_id.clone());
        }
    }

    let mut removed_survivors = Vec::new();
    for key in &resolved_keys {
        if let Some(survivors) = groups.remove(key) {
            for lone_id in survivors {
                if let Some(tf) = reg.remove(&lone_id) {
                    removed_survivors.push((lone_id, tf));
                }
            }
        }
    }

    Ok((resolved_keys.len(), groups.len(), removed_survivors))
}

pub(crate) fn run_quick_refresh(state: &AppState) -> Result<RefreshResult, String> {
    let started = Instant::now();

    let snapshot: Vec<(u64, PathBuf, u64)> = {
        let reg = state.file_registry.lock().map_err(|_| "State lock failed")?;
        reg.iter()
            .map(|(id, tf)| (*id, tf.path.clone(), tf.size_bytes))
            .collect()
    };

    let removed_ids: Vec<u64> = snapshot
        .into_par_iter()
        .filter_map(|(id, path, expected_size)| {
            let still_valid = std::fs::metadata(&path)
                .map(|m| m.is_file() && m.len() == expected_size)
                .unwrap_or(false);
            if still_valid {
                None
            } else {
                Some(id)
            }
        })
        .collect();

    let (resolved_groups_count, remaining_groups_count) = if removed_ids.is_empty() {
        let groups = state.group_members.lock().map_err(|_| "State lock failed")?;
        (0, groups.len())
    } else {
        let (resolved, remaining, _) = prune_state_ids(state, &removed_ids)?;
        (resolved, remaining)
    };

    Ok(RefreshResult {
        removed_ids,
        resolved_groups_count,
        remaining_groups_count,
        elapsed_ms: started.elapsed().as_millis(),
    })
}

#[tauri::command]
pub async fn start_scan(
    folders: Vec<String>,
    policy: Option<ScanPolicy>,
    app: AppHandle,
) -> Result<ScanSummary, String> {
    if folders.is_empty() {
        return Err("Please select at least one folder.".into());
    }

    let roots: Vec<PathBuf> = folders.into_iter().map(PathBuf::from).collect();
    let initial_policy = policy.unwrap_or_default();
    let app_for_task = app.clone();

    tauri::async_runtime::spawn_blocking(move || {
        let state = app_for_task.state::<AppState>();
        state.reset_scan_controls(initial_policy);
        let started = Instant::now();

        let emit_event = |ev: ScanProgressEvent| {
            let _ = app_for_task.emit("scan-progress", ev);
        };

        let raw = scan_folders(&roots, &state, |count, current| {
            emit_event(ScanProgressEvent {
                stage: "scanning".to_string(),
                processed: count,
                total: None,
                bytes_processed: 0,
                bytes_total: None,
                speed_bytes_per_sec: 0,
                confirmed_groups_so_far: 0,
                skipped_by_policy: 0,
                current_item: current.to_string(),
            });
        })?;
        let total_files_scanned = raw.files.len();

        let size_groups = group_by_format_and_size(raw.files);
        let (deduped_groups, skipped_hardlinks) = filter_hardlinks(size_groups);

        let hash_out = find_confirmed_duplicates_live(
            deduped_groups,
            raw.skipped_by_policy,
            &state,
            |ev| emit_event(ev),
        )?;

        let indexed: Vec<(String, Vec<ScannedFile>)> = hash_out
            .confirmed
            .into_iter()
            .enumerate()
            .map(|(idx, (_hash_key, files))| (format!("grp_{}", idx + 1), files))
            .collect();

        let mut registry: HashMap<u64, TrackedFile> = HashMap::new();
        let mut group_members: HashMap<String, Vec<u64>> = HashMap::new();

        for (group_id, files) in &indexed {
            let mut ids = Vec::with_capacity(files.len());
            for f in files {
                ids.push(f.id);
                registry.insert(
                    f.id,
                    TrackedFile {
                        path: f.path.clone(),
                        group_id: group_id.clone(),
                        size_bytes: f.size_bytes,
                    },
                );
            }
            group_members.insert(group_id.clone(), ids);
        }

        let total_groups = indexed.len();
        let processed_groups = AtomicUsize::new(0);
        let mut groups: Vec<DuplicateGroup> = indexed
            .into_par_iter()
            .filter_map(|(group_id, files)| {
                if state.is_cancelled() {
                    return None;
                }
                let done = processed_groups.fetch_add(1, Ordering::Relaxed) + 1;
                if done % 25 == 0 || done == total_groups {
                    emit_event(ScanProgressEvent {
                        stage: "analyzing".to_string(),
                        processed: done,
                        total: Some(total_groups),
                        bytes_processed: 0,
                        bytes_total: None,
                        speed_bytes_per_sec: 0,
                        confirmed_groups_so_far: total_groups,
                        skipped_by_policy: hash_out.skipped_by_policy,
                        current_item: files[0].file_name.clone(),
                    });
                }
                Some(rank_duplicate_group(group_id, files))
            })
            .collect();

        if state.is_cancelled() {
            return Err("Scan cancelled by user".to_string());
        }

        groups.sort_by(|a, b| {
            b.reclaimable_bytes
                .cmp(&a.reclaimable_bytes)
                .then_with(|| b.size_bytes.cmp(&a.size_bytes))
        });

        let duplicate_files_count: usize = groups.iter().map(|g| g.files.len().saturating_sub(1)).sum();
        let total_reclaimable_bytes: u64 = groups.iter().map(|g| g.reclaimable_bytes).sum();

        state.replace_registry(registry, group_members);

        Ok(ScanSummary {
            total_files_scanned,
            skipped_cloud_files: raw.skipped_cloud_files,
            skipped_hardlinks: raw.skipped_hardlinks + skipped_hardlinks,
            skipped_by_policy: hash_out.skipped_by_policy,
            skipped_errors: raw.skipped_errors,
            stopped_early: hash_out.stopped_early,
            duplicate_groups_count: groups.len(),
            duplicate_files_count,
            total_reclaimable_bytes,
            elapsed_ms: started.elapsed().as_millis(),
            groups,
        })
    })
    .await
    .map_err(|e| format!("Worker thread error: {}", e))?
}

#[tauri::command]
pub fn update_scan_policy(policy: ScanPolicy, state: State<'_, AppState>) {
    state.update_policy(policy);
}

#[tauri::command]
pub fn stop_scan_early(state: State<'_, AppState>) {
    state.request_stop_early();
}

#[tauri::command]
pub fn cancel_scan(state: State<'_, AppState>) {
    state.request_cancel();
}

#[tauri::command]
pub async fn refresh_results(app: AppHandle) -> Result<RefreshResult, String> {
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app_clone.state::<AppState>();
        run_quick_refresh(&state)
    })
    .await
    .map_err(|e| format!("Refresh worker error: {}", e))?
}

#[tauri::command]
pub async fn trash_files(
    file_ids: Vec<u64>,
    allow_delete_all: bool,
    app: AppHandle,
) -> Result<TrashResult, String> {
    let app_clone = app.clone();

    tauri::async_runtime::spawn_blocking(move || {
        let state = app_clone.state::<AppState>();
        let requested_set: HashSet<u64> = file_ids.iter().copied().collect();

        if !allow_delete_all {
            let groups = state.group_members.lock().map_err(|_| "State lock failed")?;
            for (group_id, members) in groups.iter() {
                if !members.is_empty() && members.iter().all(|id| requested_set.contains(id)) {
                    return Err(format!(
                        "Safety guard blocked deletion: all copies in group {} are selected.",
                        group_id
                    ));
                }
            }
        }

        let targets: Vec<(u64, TrackedFile)> = {
            let reg = state.file_registry.lock().map_err(|_| "State lock failed")?;
            file_ids
                .into_iter()
                .filter_map(|id| reg.get(&id).cloned().map(|tf| (id, tf)))
                .collect()
        };

        let mut deleted_ids = Vec::new();
        let mut undo_entries = Vec::new();
        let mut failed = Vec::new();
        let mut reclaimed_bytes: u64 = 0;

        for (id, tracked) in targets {
            let deleted_at_unix = now_unix_secs();
            match trash::delete(&tracked.path) {
                Ok(()) => {
                    deleted_ids.push(id);
                    reclaimed_bytes = reclaimed_bytes.saturating_add(tracked.size_bytes);
                    undo_entries.push(UndoEntry {
                        file_id: id,
                        tracked,
                        deleted_at_unix,
                    });
                }
                Err(err) => failed.push((id, err.to_string())),
            }
        }

        let (batch_id, undo_count) = if !deleted_ids.is_empty() {
            let (_, _, resolved_survivors) = prune_state_ids(&state, &deleted_ids)?;
            let (bid, cnt) = state.push_undo(undo_entries, resolved_survivors);
            (Some(bid), cnt)
        } else {
            (None, state.undo_count())
        };

        Ok(TrashResult {
            deleted_ids,
            failed,
            reclaimed_bytes,
            batch_id,
            undo_count,
        })
    })
    .await
    .map_err(|e| format!("Trash worker error: {}", e))?
}

#[tauri::command]
pub async fn undo_last_trash(app: AppHandle) -> Result<UndoResult, String> {
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app_clone.state::<AppState>();
        execute_undo(&state)
    })
    .await
    .map_err(|e| format!("Undo worker error: {}", e))?
}

#[tauri::command]
pub fn open_file(file_id: u64, state: State<'_, AppState>) -> Result<(), String> {
    let path = {
        let reg = state.file_registry.lock().map_err(|_| "State lock failed")?;
        reg.get(&file_id)
            .map(|tf| clean_display_path(&tf.path))
            .ok_or_else(|| "File not found in active scan".to_string())?
    };

    if !std::path::Path::new(&path).exists() {
        return Err("File no longer exists on disk".to_string());
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let safe_path = path.replace('"', "");
        std::process::Command::new("explorer.exe")
            .raw_arg(format!("\"{}\"", safe_path))
            .spawn()
            .map_err(|e| format!("Failed to open file: {}", e))?;
    }
    Ok(())
}

#[tauri::command]
pub fn reveal_in_explorer(file_id: u64, state: State<'_, AppState>) -> Result<(), String> {
    let path = {
        let reg = state.file_registry.lock().map_err(|_| "State lock failed")?;
        reg.get(&file_id)
            .map(|tf| clean_display_path(&tf.path))
            .ok_or_else(|| "File not found in active scan".to_string())?
    };

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let safe_path = path.replace('"', "");
        std::process::Command::new("explorer.exe")
            .raw_arg(format!("/select,\"{}\"", safe_path))
            .spawn()
            .map_err(|e| format!("Failed to open Explorer: {}", e))?;
    }
    Ok(())
}