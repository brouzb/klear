use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileCategory {
    Image,
    Video,
    Audio,
    Document,
    Archive,
    Executable,
    Other,
}

impl FileCategory {
    pub fn from_extension(ext: &str) -> Self {
        match ext {
            "jpg" | "jpeg" | "png" | "webp" | "heic" | "heif" | "bmp" | "gif" | "tif" | "tiff"
            | "raw" | "cr2" | "nef" | "arw" | "dng" => Self::Image,
            "mp4" | "mkv" | "mov" | "avi" | "webm" | "m4v" | "wmv" => Self::Video,
            "mp3" | "flac" | "wav" | "m4a" | "ogg" | "aac" | "opus" | "wma" => Self::Audio,
            "pdf" | "docx" | "xlsx" | "pptx" | "doc" | "xls" | "ppt" | "txt" | "csv" | "json"
            | "md" => Self::Document,
            "zip" | "rar" | "7z" | "tar" | "gz" => Self::Archive,
            "exe" | "msi" | "dll" | "bat" | "ps1" => Self::Executable,
            _ => Self::Other,
        }
    }

    pub fn normalize_extension(ext: &str) -> String {
        match ext.to_lowercase().as_str() {
            "jpeg" => "jpg".to_string(),
            "tiff" => "tif".to_string(),
            other => other.to_string(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileMetadata {
    pub details: BTreeMap<String, String>,
    pub richness_score: i32,
    pub content_timestamp: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateFileItem {
    pub id: u64,
    pub file_name: String,
    pub parent_dir: String,
    pub display_path: String,
    pub extension: String,
    pub category: FileCategory,
    pub size_bytes: u64,
    pub created_ts: Option<u64>,
    pub modified_ts: Option<u64>,
    pub metadata: FileMetadata,
    pub score: i32,
    pub score_breakdown: Vec<String>,
    pub recommended_keep: bool,
    pub selected_for_delete: bool,
    pub keep_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateGroup {
    pub group_id: String,
    pub category: FileCategory,
    pub extension: String,
    pub size_bytes: u64,
    pub reclaimable_bytes: u64,
    pub files: Vec<DuplicateFileItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanSummary {
    pub total_files_scanned: usize,
    pub skipped_cloud_files: usize,
    pub skipped_hardlinks: usize,
    pub skipped_by_policy: usize,
    pub skipped_errors: usize,
    pub stopped_early: bool,
    pub duplicate_groups_count: usize,
    pub duplicate_files_count: usize,
    pub total_reclaimable_bytes: u64,
    pub elapsed_ms: u128,
    pub groups: Vec<DuplicateGroup>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgressEvent {
    pub stage: String,
    pub processed: usize,
    pub total: Option<usize>,
    pub bytes_processed: u64,
    pub bytes_total: Option<u64>,
    pub speed_bytes_per_sec: u64,
    pub confirmed_groups_so_far: usize,
    pub skipped_by_policy: usize,
    pub current_item: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrashResult {
    pub deleted_ids: Vec<u64>,
    pub failed: Vec<(u64, String)>,
    pub reclaimed_bytes: u64,
    pub batch_id: Option<u64>,
    pub undo_count: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UndoResult {
    pub batch_id: u64,
    pub restored_ids: Vec<u64>,
    pub failed: Vec<(u64, String)>,
    pub remaining_undo_count: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefreshResult {
    pub removed_ids: Vec<u64>,
    pub resolved_groups_count: usize,
    pub remaining_groups_count: usize,
    pub elapsed_ms: u128,
}