use crate::models::FileCategory;
use crate::policy::ScanPolicy;
use crate::state::AppState;
use jwalk::WalkDir;
use std::fs::Metadata;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone)]
pub struct ScannedFile {
    pub id: u64,
    pub path: PathBuf,
    pub display_path: String,
    pub file_name: String,
    pub parent_dir: String,
    pub extension: String,
    pub category: FileCategory,
    pub size_bytes: u64,
    pub created_ts: Option<u64>,
    pub modified_ts: Option<u64>,
    pub is_readonly: bool,
    pub in_dev_or_cache: bool,
}

pub struct RawScanOutput {
    pub files: Vec<ScannedFile>,
    pub skipped_cloud_files: usize,
    pub skipped_hardlinks: usize,
    pub skipped_by_policy: usize,
    pub skipped_errors: usize,
}

#[cfg(windows)]
fn is_cloud_placeholder(meta: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_OFFLINE: u32 = 0x0000_1000;
    const FILE_ATTRIBUTE_RECALL_ON_OPEN: u32 = 0x0004_0000;
    const FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;
    let attrs = meta.file_attributes();
    (attrs & (FILE_ATTRIBUTE_OFFLINE | FILE_ATTRIBUTE_RECALL_ON_OPEN | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS)) != 0
}

#[cfg(not(windows))]
fn is_cloud_placeholder(_meta: &Metadata) -> bool {
    false
}

pub fn to_extended_path(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        if let Ok(canon) = std::fs::canonicalize(path) {
            return canon;
        }
    }
    path.to_path_buf()
}

pub fn clean_display_path(path: &Path) -> String {
    let raw = path.to_string_lossy();
    if let Some(stripped) = raw.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{}", stripped)
    } else if let Some(stripped) = raw.strip_prefix(r"\\?\") {
        stripped.to_string()
    } else {
        raw.into_owned()
    }
}

fn system_time_to_secs(time: std::io::Result<std::time::SystemTime>) -> Option<u64> {
    time.ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
}

fn normalize_roots(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut resolved: Vec<PathBuf> = roots
        .iter()
        .filter_map(|p| {
            let meta = std::fs::metadata(p).ok()?;
            let dir = if meta.is_file() {
                p.parent()?.to_path_buf()
            } else {
                p.to_path_buf()
            };
            Some(to_extended_path(&dir))
        })
        .collect();

    resolved.sort_by_key(|p| p.as_os_str().len());
    let mut unique: Vec<PathBuf> = Vec::with_capacity(resolved.len());
    for candidate in resolved {
        let covered = unique.iter().any(|existing| candidate.starts_with(existing));
        if !covered {
            unique.push(candidate);
        }
    }
    unique
}

fn rel_path_has_dev_or_cache(root: &Path, full_path: &Path) -> bool {
    let Ok(rel) = full_path.strip_prefix(root) else {
        return false;
    };
    let Some(parent) = rel.parent() else {
        return false;
    };
    parent
        .components()
        .filter_map(|c| c.as_os_str().to_str())
        .any(ScanPolicy::is_dev_or_cache_dir)
}

pub fn scan_folders<F>(
    roots: &[PathBuf],
    state: &AppState,
    mut on_progress: F,
) -> Result<RawScanOutput, String>
where
    F: FnMut(usize, &str),
{
    let clean_roots = normalize_roots(roots);
    if clean_roots.is_empty() {
        return Err("No readable folder found to scan.".to_string());
    }

    let mut files = Vec::new();
    let mut skipped_cloud_files = 0usize;
    let mut skipped_by_policy = 0usize;
    let mut skipped_errors = 0usize;
    let mut next_id: u64 = 1;
    let mut seen_entries: usize = 0;
    let mut policy = state.current_policy();

    'roots: for extended_root in clean_roots {
        let skip_dev_at_start = policy.skip_dev_and_cache;
        let walker = WalkDir::new(&extended_root)
            .skip_hidden(false)
            .follow_links(false)
            .process_read_dir(move |_depth, _path, _state, children| {
                children.retain(|entry_res| {
                    if let Ok(entry) = entry_res {
                        if entry.file_type().is_dir() {
                            if let Some(name) = entry.file_name().to_str() {
                                let lower = name.to_ascii_lowercase();
                                if matches!(
                                    lower.as_str(),
                                    "$recycle.bin" | "system volume information"
                                ) {
                                    return false;
                                }
                                if skip_dev_at_start && ScanPolicy::is_dev_or_cache_dir(name) {
                                    return false;
                                }
                            }
                        }
                    }
                    true
                });
            });

        for entry_res in walker {
            if state.is_cancelled() {
                return Err("Scan cancelled by user".to_string());
            }
            if state.is_stop_early() {
                break 'roots;
            }

            seen_entries += 1;
            if seen_entries % 128 == 0 {
                policy = state.current_policy();
            }

            let entry = match entry_res {
                Ok(e) => e,
                Err(_) => {
                    skipped_errors += 1;
                    continue;
                }
            };

            let ft = entry.file_type();
            if !ft.is_file() || ft.is_symlink() {
                continue;
            }

            let meta = match entry.metadata() {
                Ok(m) => m,
                Err(_) => {
                    skipped_errors += 1;
                    continue;
                }
            };

            if is_cloud_placeholder(&meta) {
                skipped_cloud_files += 1;
                continue;
            }

            let size_bytes = meta.len();
            if size_bytes == 0 {
                continue;
            }

            let path = entry.path();
            let raw_ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            let extension = FileCategory::normalize_extension(raw_ext);
            let category = FileCategory::from_extension(&extension);
            let in_dev_or_cache = rel_path_has_dev_or_cache(&extended_root, &path);

            if !policy.matches_file(category, &extension, size_bytes, in_dev_or_cache) {
                skipped_by_policy += 1;
                continue;
            }

            let display_path = clean_display_path(&path);
            let file_name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let parent_dir = path.parent().map(clean_display_path).unwrap_or_default();
            let is_readonly = meta.permissions().readonly();

            files.push(ScannedFile {
                id: next_id,
                path,
                display_path: display_path.clone(),
                file_name,
                parent_dir,
                extension,
                category,
                size_bytes,
                created_ts: system_time_to_secs(meta.created()),
                modified_ts: system_time_to_secs(meta.modified()),
                is_readonly,
                in_dev_or_cache,
            });

            if next_id % 300 == 0 {
                on_progress(files.len(), &display_path);
            }
            next_id += 1;
        }
    }

    Ok(RawScanOutput {
        files,
        skipped_cloud_files,
        skipped_hardlinks: 0,
        skipped_by_policy,
        skipped_errors,
    })
}