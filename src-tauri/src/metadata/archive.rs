use crate::models::FileMetadata;
use std::fs::File;
use std::path::Path;

pub fn extract(path: &Path, extension: &str) -> FileMetadata {
    let mut meta = FileMetadata::default();
    if extension != "zip" {
        return meta;
    }

    let Ok(file) = File::open(path) else {
        return meta;
    };
    let Ok(mut archive) = zip::ZipArchive::new(file) else {
        return meta;
    };

    let count = archive.len();
    let mut uncompressed_total: u64 = 0;
    for i in 0..count {
        if let Ok(entry) = archive.by_index_raw(i) {
            uncompressed_total = uncompressed_total.saturating_add(entry.size());
        }
    }

    meta.details.insert("Archived Items".into(), count.to_string());
    meta.details.insert(
        "Uncompressed Size".into(),
        format!("{:.2} MB", uncompressed_total as f64 / (1024.0 * 1024.0)),
    );
    meta.richness_score += 3;
    meta
}