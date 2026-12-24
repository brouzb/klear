use crate::models::UndoResult;
use crate::scanner::clean_display_path;
use crate::state::AppState;
use std::collections::HashSet;
use std::path::Path;

fn normalize_win_path(path: &Path) -> String {
    clean_display_path(path).to_lowercase()
}

/// Restores the most recent trash batch directly from Windows Recycle Bin.
/// Never overwrites existing files and re-registers restored items into AppState.
pub fn execute_undo(state: &AppState) -> Result<UndoResult, String> {
    let Some((batch, remaining_undo_count)) = state.pop_undo() else {
        return Err("Nothing to undo.".to_string());
    };

    #[cfg(not(windows))]
    {
        let _ = (batch, remaining_undo_count);
        return Err("Recycle Bin undo is only supported on Windows.".to_string());
    }

    #[cfg(windows)]
    {
        let mut bin_items = trash::os_limited::list()
            .map_err(|e| format!("Failed to read Windows Recycle Bin: {}", e))?;

        let mut restored_ids: Vec<u64> = Vec::new();
        let mut restored_entries = Vec::new();
        let mut failed: Vec<(u64, String)> = Vec::new();

        for entry in batch.entries {
            let dest_clean = clean_display_path(&entry.tracked.path);
            let dest_path = Path::new(&dest_clean);

            // Safety guardrail: never overwrite if user created a new file at the same path
            if dest_path.exists() {
                failed.push((
                    entry.file_id,
                    "A file already exists at the original path".to_string(),
                ));
                continue;
            }

            let target_norm = normalize_win_path(&entry.tracked.path);
            let best_idx = bin_items
                .iter()
                .enumerate()
                .filter(|(_, item)| normalize_win_path(&item.original_path()) == target_norm)
                .max_by_key(|(_, item)| {
                    (
                        item.time_deleted >= entry.deleted_at_unix.saturating_sub(15),
                        item.time_deleted,
                    )
                })
                .map(|(idx, _)| idx);

            let Some(idx) = best_idx else {
                failed.push((
                    entry.file_id,
                    "Not found in Recycle Bin (emptied or already restored)".to_string(),
                ));
                continue;
            };

            // Recreate parent folder if it was removed externally before undo
            if let Some(parent) = dest_path.parent() {
                if !parent.exists() {
                    let _ = std::fs::create_dir_all(parent);
                }
            }

            let matched_item = bin_items.swap_remove(idx);
            match trash::os_limited::restore_all([matched_item]) {
                Ok(()) => {
                    restored_ids.push(entry.file_id);
                    restored_entries.push(entry);
                }
                Err(err) => {
                    failed.push((entry.file_id, format!("Restore failed: {}", err)));
                }
            }
        }

        // Re-register restored files & surviving group peers in AppState
        if !restored_entries.is_empty() {
            let restored_groups: HashSet<String> = restored_entries
                .iter()
                .map(|e| e.tracked.group_id.clone())
                .collect();

            let mut reg = state.file_registry.lock().map_err(|_| "State lock failed")?;
            let mut groups = state.group_members.lock().map_err(|_| "State lock failed")?;

            for (surv_id, surv_tf) in batch.resolved_survivors {
                if restored_groups.contains(&surv_tf.group_id) && surv_tf.path.exists() {
                    let gid = surv_tf.group_id.clone();
                    reg.insert(surv_id, surv_tf);
                    let members = groups.entry(gid).or_default();
                    if !members.contains(&surv_id) {
                        members.push(surv_id);
                    }
                }
            }

            for entry in restored_entries {
                let gid = entry.tracked.group_id.clone();
                reg.insert(entry.file_id, entry.tracked);
                let members = groups.entry(gid).or_default();
                if !members.contains(&entry.file_id) {
                    members.push(entry.file_id);
                }
            }
        }

        Ok(UndoResult {
            batch_id: batch.batch_id,
            restored_ids,
            failed,
            remaining_undo_count,
        })
    }
}