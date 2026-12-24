use crate::scanner::ScannedFile;
use regex::Regex;
use std::sync::OnceLock;

pub struct ScoreBreakdown {
    pub total: i32,
    pub meaningful_depth: usize,
    pub is_noisy: bool,
    pub clean_name: i32,
    pub folder_score: i32,
    pub subfolder_bonus: i32,
    pub signals: Vec<String>,
}

fn copy_suffix_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)(\s*[\(\[]\d+[\)\]]|\s*[-_]\s*copy(\s*\(\d+\))?|\s+copy(\s+\d+)?|\s*[-_]\s*کپی(\s*\d+)?|\s+کپی(\s*\d+)?|\s*رونوشت|\s*تکراری|\s*نسخه\s*\d+)$")
            .expect("valid copy suffix regex")
    })
}

fn copy_prefix_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)^(copy\s+of\s+|copy[_\-\s]+|کپی\s+از\s+|کپی\s+)")
            .expect("valid copy prefix regex")
    })
}

/// Auto-generated Telegram, WhatsApp, camera, screenshot, UUID & numeric dump filenames
fn generic_name_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)^(photo|video|doc|document|audio|image|file|voice|sticker|img|dsc|vid|pxl|wa|whatsapp|screenshot|untitled|new\s+text\s+document|new\s+file|سند\s+جدید)[_\-\s0-9@]+$|^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$|^[0-9a-f]{16,}$|^-?\d{5,}(_\d+)*$",
        )
        .expect("valid generic name regex")
    })
}

fn noisy_generic_folder_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)^(new\s*folder(\s*\(\d+\))?|پوشه\s*جدید(\s*\(\d+\))?|untitled\s*folder(\s*\d+)?|temp\d*|backup[_\-\s]*\d*|old[_\-\s]*\d*)$")
            .expect("valid noisy folder regex")
    })
}

fn year_folder_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?:^|\D)(19[89]\d|20[0-4]\d|13[6-9]\d|14[0-4]\d)(?:\D|$)")
            .expect("valid year regex")
    })
}

pub fn normalize_digits(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
            '۰'..='۹' => char::from_u32(('0' as u32) + (c as u32 - '۰' as u32)).unwrap_or(c),
            '٠'..='٩' => char::from_u32(('0' as u32) + (c as u32 - '٠' as u32)).unwrap_or(c),
            _ => c,
        })
        .collect()
}

pub fn split_dir_segments(dir: &str) -> Vec<String> {
    dir.split('\\')
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect()
}

pub fn is_noisy_segment(seg: &str) -> bool {
    let norm = normalize_digits(seg).trim().to_lowercase();
    if noisy_generic_folder_re().is_match(&norm) {
        return true;
    }

    const NOISY_EXACT: &[&str] = &[
        "downloads", "download", "desktop", "temp", "tmp", "cache", "trash", "recycle",
        "backup", "backups", "bak", "old", "old_files", "old files", "copy", "copies",
        "duplicate", "duplicates", "misc", "unsorted", "inbox", "incoming", "recovered",
        "export", "exports", "whatsapp", "whatsapp images", "whatsapp video",
        "whatsapp documents", "telegram", "telegram desktop", "telegram images",
        "telegram video", "telegram documents", "telegram audio", "instagram",
        "screenshots", "sent", "received", "دانلود", "دانلودها", "دسکتاپ", "موقت",
        "بکاپ", "پشتیبان", "قدیمی", "کپی", "تکراری", "متفرقه", "نامرتب", "تلگرام",
        "واتساپ", "اسکرین شات",
    ];
    if NOISY_EXACT.iter().any(|k| norm == *k) {
        return true;
    }

    const NOISY_TOKENS: &[&str] = &[
        "backup", "old_pc", "old pc", "new folder", "whatsapp", "telegram",
        "بکاپ", "پشتیبان", "پوشه جدید", "کپی ", " کپی", "قدیمی", "تلگرام", "واتساپ",
    ];
    NOISY_TOKENS.iter().any(|k| norm.contains(k))
}

fn is_organized_segment(seg: &str) -> bool {
    let norm = normalize_digits(seg).trim().to_lowercase();
    const ORGANIZED_TOKENS: &[&str] = &[
        "documents", "projects", "project", "work", "clients", "client", "photos",
        "pictures", "albums", "album", "music", "videos", "movies", "books", "library",
        "archive", "final", "assets", "design", "invoices", "contracts", "family",
        "travel", "trips", "پروژه", "اسناد", "مدارک", "کار", "مشتری", "عکس", "آلبوم",
        "موسیقی", "کتاب", "آرشیو", "نهایی", "طراحی", "قرارداد", "خانواده", "سفر", "مالی",
    ];
    ORGANIZED_TOKENS.iter().any(|k| norm.contains(k))
}

fn has_year_marker(seg: &str) -> bool {
    let norm = normalize_digits(seg);
    year_folder_re().is_match(&norm)
}

pub fn evaluate_file(
    file: &ScannedFile,
    relative_segments: &[String],
    is_clean_descendant_of_peer: bool,
) -> ScoreBreakdown {
    let mut signals: Vec<String> = Vec::new();
    let stem = std::path::Path::new(&file.file_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(&file.file_name)
        .trim();
    let norm_stem = normalize_digits(stem).to_lowercase();

    // 1. Filename Hygiene (penalizes copy markers & Telegram/camera auto-names)
    let mut clean_name = 0;
    if copy_suffix_re().is_match(stem) || copy_prefix_re().is_match(stem) {
        clean_name -= 38;
        signals.push("-38 Copy pattern in filename".into());
    } else if generic_name_re().is_match(&norm_stem) {
        clean_name -= 12;
        signals.push("-12 Auto-generated messenger/camera filename".into());
    } else if stem.chars().count() >= 3 {
        clean_name += 14;
        signals.push("+14 Clean human filename".into());
    }

    const DRAFT_TOKENS: &[&str] = &[
        "draft", "temp", "tmp", "old", "test", "پیش نویس", "پیشنویس", "موقت", "تست",
    ];
    const FINAL_TOKENS: &[&str] = &[
        "final", "master", "original", "signed", "approved", "نهایی", "اصلی", "امضا",
    ];

    if FINAL_TOKENS.iter().any(|k| norm_stem.contains(k)) {
        clean_name += 8;
        signals.push("+8 Final/original marker in name".into());
    } else if DRAFT_TOKENS.iter().any(|k| norm_stem.contains(k)) {
        clean_name -= 8;
        signals.push("-8 Draft/temp marker in name".into());
    }

    // 2. Semantic Subfolder Depth & Folder Quality (relative to group's common root)
    let mut folder_score = 0;
    let mut meaningful_depth: usize = 0;
    let mut hit_noisy_branch = false;
    let mut noisy_count = 0usize;
    let mut organized_bonus_applied = false;
    let mut year_bonus_applied = false;

    for seg in relative_segments {
        if is_noisy_segment(seg) {
            hit_noisy_branch = true;
            noisy_count += 1;
            continue;
        }
        if !hit_noisy_branch {
            meaningful_depth += 1;
            if !organized_bonus_applied && is_organized_segment(seg) {
                folder_score += 10;
                organized_bonus_applied = true;
                signals.push(format!("+10 Organized folder ({})", seg));
            }
            if !year_bonus_applied && has_year_marker(seg) {
                folder_score += 6;
                year_bonus_applied = true;
                signals.push(format!("+6 Dated folder ({})", seg));
            }
        }
    }

    if meaningful_depth > 0 {
        let depth_pts = ((meaningful_depth as i32) * 8).min(32);
        folder_score += depth_pts;
        signals.push(format!(
            "+{} Categorized subfolder depth ({} level{})",
            depth_pts,
            meaningful_depth,
            if meaningful_depth > 1 { "s" } else { "" }
        ));
    }

    if hit_noisy_branch {
        let penalty = -26 - (((noisy_count.saturating_sub(1)) as i32) * 6).min(18);
        folder_score += penalty;
        signals.push(format!("{} Inside messenger/download/backup folder", penalty));
    }

    // 3. Direct Subfolder Refinement Bonus
    let subfolder_bonus = if is_clean_descendant_of_peer && !hit_noisy_branch {
        signals.push("+12 Filed in subfolder of duplicate".into());
        12
    } else {
        0
    };

    // 4. Explicit User Protection (Read-Only attribute)
    let readonly_bonus = if file.is_readonly {
        signals.push("+4 Read-only protected file".into());
        4
    } else {
        0
    };

    let total = clean_name + folder_score + subfolder_bonus + readonly_bonus;

    ScoreBreakdown {
        total,
        meaningful_depth,
        is_noisy: hit_noisy_branch,
        clean_name,
        folder_score,
        subfolder_bonus,
        signals,
    }
}

pub fn pick_reason(b: &ScoreBreakdown, any_peer_noisy: bool) -> String {
    if b.subfolder_bonus > 0 && b.meaningful_depth >= 1 {
        "Filed in deeper subfolder".into()
    } else if b.meaningful_depth >= 2 && b.folder_score >= 16 {
        "Deeper categorized subfolder".into()
    } else if b.folder_score >= 10 && b.clean_name >= 14 {
        "Cleaner name & organized folder".into()
    } else if b.folder_score >= 10 {
        "Organized folder path".into()
    } else if b.clean_name >= 14 {
        "Cleaner human filename".into()
    } else if !b.is_noisy && any_peer_noisy {
        "Outside download/temp folder".into()
    } else {
        "Cleaner original copy".into()
    }
}