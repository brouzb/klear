use crate::policy::ScanPolicy;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, RwLock};

const MAX_UNDO_BATCHES: usize = 20;

#[derive(Debug, Clone)]
pub struct TrackedFile {
    pub path: PathBuf,
    pub group_id: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct UndoEntry {
    pub file_id: u64,
    pub tracked: TrackedFile,
    pub deleted_at_unix: i64,
}

#[derive(Debug, Clone)]
pub struct UndoBatch {
    pub batch_id: u64,
    pub entries: Vec<UndoEntry>,
    pub resolved_survivors: Vec<(u64, TrackedFile)>,
}

pub struct AppState {
    pub cancel_flag: AtomicBool,
    pub stop_early_flag: AtomicBool,
    pub live_policy: RwLock<ScanPolicy>,
    pub file_registry: Mutex<HashMap<u64, TrackedFile>>,
    pub group_members: Mutex<HashMap<String, Vec<u64>>>,
    pub undo_stack: Mutex<Vec<UndoBatch>>,
    next_batch_id: AtomicU64,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            cancel_flag: AtomicBool::new(false),
            stop_early_flag: AtomicBool::new(false),
            live_policy: RwLock::new(ScanPolicy::default()),
            file_registry: Mutex::new(HashMap::new()),
            group_members: Mutex::new(HashMap::new()),
            undo_stack: Mutex::new(Vec::new()),
            next_batch_id: AtomicU64::new(1),
        }
    }
}

impl AppState {
    pub fn reset_scan_controls(&self, policy: ScanPolicy) {
        self.cancel_flag.store(false, Ordering::SeqCst);
        self.stop_early_flag.store(false, Ordering::SeqCst);
        self.update_policy(policy);
    }

    pub fn request_cancel(&self) {
        self.cancel_flag.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancel_flag.load(Ordering::Relaxed)
    }

    pub fn request_stop_early(&self) {
        self.stop_early_flag.store(true, Ordering::SeqCst);
    }

    pub fn is_stop_early(&self) -> bool {
        self.stop_early_flag.load(Ordering::Relaxed)
    }

    pub fn update_policy(&self, policy: ScanPolicy) {
        if let Ok(mut guard) = self.live_policy.write() {
            *guard = policy.normalized();
        }
    }

    pub fn current_policy(&self) -> ScanPolicy {
        self.live_policy
            .read()
            .map(|p| p.clone())
            .unwrap_or_default()
    }

    pub fn replace_registry(
        &self,
        registry: HashMap<u64, TrackedFile>,
        groups: HashMap<String, Vec<u64>>,
    ) {
        if let Ok(mut reg) = self.file_registry.lock() {
            *reg = registry;
        }
        if let Ok(mut grp) = self.group_members.lock() {
            *grp = groups;
        }
        self.clear_undo();
    }

    pub fn push_undo(
        &self,
        entries: Vec<UndoEntry>,
        resolved_survivors: Vec<(u64, TrackedFile)>,
    ) -> (u64, usize) {
        let batch_id = self.next_batch_id.fetch_add(1, Ordering::Relaxed);
        let mut count = 0;
        if let Ok(mut stack) = self.undo_stack.lock() {
            stack.push(UndoBatch {
                batch_id,
                entries,
                resolved_survivors,
            });
            if stack.len() > MAX_UNDO_BATCHES {
                let overflow = stack.len() - MAX_UNDO_BATCHES;
                stack.drain(0..overflow);
            }
            count = stack.len();
        }
        (batch_id, count)
    }

    pub fn pop_undo(&self) -> Option<(UndoBatch, usize)> {
        let mut stack = self.undo_stack.lock().ok()?;
        let batch = stack.pop()?;
        let remaining = stack.len();
        Some((batch, remaining))
    }

    pub fn undo_count(&self) -> usize {
        self.undo_stack.lock().map(|s| s.len()).unwrap_or(0)
    }

    pub fn clear_undo(&self) {
        if let Ok(mut stack) = self.undo_stack.lock() {
            stack.clear();
        }
    }
}