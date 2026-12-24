mod rules;

use crate::metadata::extract_metadata;
use crate::models::{DuplicateFileItem, DuplicateGroup, FileMetadata};
use crate::scanner::ScannedFile;
use rules::{evaluate_file, is_noisy_segment, pick_reason, split_dir_segments, ScoreBreakdown};

fn common_prefix_len(all_segments: &[Vec<String>]) -> usize {
    if all_segments.is_empty() {
        return 0;
    }
    let min_len = all_segments.iter().map(Vec::len).min().unwrap_or(0);
    let mut prefix = 0;
    while prefix < min_len {
        let candidate = all_segments[0][prefix].to_lowercase();
        if all_segments
            .iter()
            .skip(1)
            .all(|segs| segs[prefix].to_lowercase() == candidate)
        {
            prefix += 1;
        } else {
            break;
        }
    }
    prefix
}

fn is_clean_descendant(candidate: &[String], all_segments: &[Vec<String>]) -> bool {
    for other in all_segments {
        if candidate.len() > other.len() {
            let matches_prefix = other
                .iter()
                .zip(candidate.iter())
                .all(|(a, b)| a.eq_ignore_ascii_case(b));
            if matches_prefix {
                let extra = &candidate[other.len()..];
                if !extra.iter().any(|seg| is_noisy_segment(seg)) {
                    return true;
                }
            }
        }
    }
    false
}

pub fn rank_duplicate_group(group_id: String, raw_files: Vec<ScannedFile>) -> DuplicateGroup {
    let category = raw_files[0].category;
    let extension = raw_files[0].extension.clone();
    let size_bytes = raw_files[0].size_bytes;

    // Extract format-specific metadata ONCE for Inspector display (all copies are byte-identical)
    let shared_meta: FileMetadata = extract_metadata(
        &raw_files[0].path,
        category,
        &extension,
        size_bytes,
    );

    let enriched: Vec<(ScannedFile, Vec<String>)> = raw_files
        .into_iter()
        .map(|f| {
            let segs = split_dir_segments(&f.parent_dir);
            (f, segs)
        })
        .collect();

    let all_segments: Vec<Vec<String>> = enriched.iter().map(|(_, s)| s.clone()).collect();
    let common_len = common_prefix_len(&all_segments);

    let mut scored: Vec<(ScannedFile, ScoreBreakdown)> = enriched
        .into_iter()
        .map(|(f, segs)| {
            let rel_segs = &segs[common_len.min(segs.len())..];
            let descendant = is_clean_descendant(&segs, &all_segments);
            let breakdown = evaluate_file(&f, rel_segs, descendant);
            (f, breakdown)
        })
        .collect();

    // Deterministic & timestamp-free tie-breaking:
    // Score -> Clean (non-noisy) folder -> Deeper clean subfolder -> Shorter filename -> Path
    scored.sort_by(|a, b| {
        b.1.total
            .cmp(&a.1.total)
            .then_with(|| a.1.is_noisy.cmp(&b.1.is_noisy))
            .then_with(|| b.1.meaningful_depth.cmp(&a.1.meaningful_depth))
            .then_with(|| a.0.file_name.len().cmp(&b.0.file_name.len()))
            .then_with(|| a.0.display_path.cmp(&b.0.display_path))
    });

    let any_peer_noisy = scored.iter().any(|(_, b)| b.is_noisy);
    let count = scored.len() as u64;
    let files: Vec<DuplicateFileItem> = scored
        .into_iter()
        .enumerate()
        .map(|(idx, (f, breakdown))| {
            let is_winner = idx == 0;
            let reason = if is_winner {
                Some(pick_reason(&breakdown, any_peer_noisy))
            } else {
                None
            };
            DuplicateFileItem {
                id: f.id,
                file_name: f.file_name,
                parent_dir: f.parent_dir,
                display_path: f.display_path,
                extension: f.extension,
                category: f.category,
                size_bytes: f.size_bytes,
                created_ts: f.created_ts,
                modified_ts: f.modified_ts,
                metadata: shared_meta.clone(),
                score: breakdown.total,
                score_breakdown: breakdown.signals,
                recommended_keep: is_winner,
                selected_for_delete: !is_winner,
                keep_reason: reason,
            }
        })
        .collect();

    DuplicateGroup {
        group_id,
        category,
        extension,
        size_bytes,
        reclaimable_bytes: size_bytes.saturating_mul(count.saturating_sub(1)),
        files,
    }
}