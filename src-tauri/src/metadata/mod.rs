mod archive;
mod audio;
mod document;
mod image;
mod video;

use crate::models::{FileCategory, FileMetadata};
use std::path::Path;

pub fn extract_metadata(
    path: &Path,
    category: FileCategory,
    extension: &str,
    size_bytes: u64,
) -> FileMetadata {
    match category {
        FileCategory::Image => image::extract(path),
        FileCategory::Audio => audio::extract(path),
        FileCategory::Video => video::extract(path, extension),
        FileCategory::Document => document::extract(path, extension, size_bytes),
        FileCategory::Archive => archive::extract(path, extension),
        FileCategory::Executable | FileCategory::Other => FileMetadata::default(),
    }
}