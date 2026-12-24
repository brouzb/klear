use crate::models::FileCategory;
use serde::{Deserialize, Serialize};

pub const FAST_VERIFY_THRESHOLD_BYTES: u64 = 100 * 1024 * 1024; // 100 MB

const ALWAYS_FULL_HASH_EXTS: &[&str] = &[
    "vhd", "vhdx", "vmdk", "vdi", "qcow2", "db", "sqlite", "sqlite3", "mdb", "accdb", "pst", "ost",
];

const DEV_AND_CACHE_DIRS: &[&str] = &[
    "node_modules",
    ".git",
    ".svn",
    ".hg",
    "__pycache__",
    ".venv",
    ".next",
    ".nuxt",
    ".gradle",
    ".cache",
    ".npm",
    ".pnpm-store",
    ".yarn",
    "code cache",
    "gpucache",
    "shadercache",
    "crashpad",
    "webcache",
    "bower_components",
    ".vs",
    ".idea",
];

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanPolicy {
    #[serde(default)]
    pub min_size_bytes: u64,
    #[serde(default)]
    pub max_size_bytes: Option<u64>,
    #[serde(default)]
    pub excluded_categories: Vec<FileCategory>,
    #[serde(default)]
    pub excluded_extensions: Vec<String>,
    #[serde(default = "default_true")]
    pub skip_dev_and_cache: bool,
    #[serde(default = "default_true")]
    pub fast_verify_large: bool,
}

impl Default for ScanPolicy {
    fn default() -> Self {
        Self {
            min_size_bytes: 0,
            max_size_bytes: None,
            excluded_categories: Vec::new(),
            excluded_extensions: Vec::new(),
            skip_dev_and_cache: true,
            fast_verify_large: true,
        }
    }
}

impl ScanPolicy {
    pub fn normalized(mut self) -> Self {
        self.excluded_extensions = self
            .excluded_extensions
            .into_iter()
            .map(|e| e.trim().trim_start_matches('.').to_ascii_lowercase())
            .filter(|e| !e.is_empty())
            .map(|e| FileCategory::normalize_extension(&e))
            .collect();
        self.excluded_extensions.sort();
        self.excluded_extensions.dedup();
        self
    }

    pub fn is_dev_or_cache_dir(dir_name: &str) -> bool {
        let lower = dir_name.trim().to_ascii_lowercase();
        DEV_AND_CACHE_DIRS.iter().any(|d| *d == lower)
    }

    pub fn should_fast_verify(&self, size_bytes: u64, ext: &str) -> bool {
        self.fast_verify_large
            && size_bytes > FAST_VERIFY_THRESHOLD_BYTES
            && !ALWAYS_FULL_HASH_EXTS.iter().any(|e| *e == ext)
    }

    pub fn matches_file(
        &self,
        category: FileCategory,
        ext: &str,
        size_bytes: u64,
        in_dev_or_cache: bool,
    ) -> bool {
        if self.skip_dev_and_cache && in_dev_or_cache {
            return false;
        }
        if size_bytes < self.min_size_bytes {
            return false;
        }
        if let Some(max_sz) = self.max_size_bytes {
            if size_bytes > max_sz {
                return false;
            }
        }
        if self.excluded_categories.contains(&category) {
            return false;
        }
        if !self.excluded_extensions.is_empty()
            && self.excluded_extensions.iter().any(|e| e == ext)
        {
            return false;
        }
        true
    }
}