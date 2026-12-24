use crate::hasher::{find_confirmed_duplicates, group_by_format_and_size};
use crate::metadata::extract_metadata;
use crate::models::{DuplicateGroup, FileCategory};
use crate::ranker::rank_duplicate_group;
use crate::scanner::scan_folders;
use crate::state::AppState;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const MINI_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A,
    0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01,
    0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41,
    0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
    0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00,
    0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE,
    0x42, 0x60, 0x82,
];

fn make_temp_dir(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("klear_t_{}_{}", name, nanos));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn scan_and_rank_single_group(root: &PathBuf) -> DuplicateGroup {
    let state = AppState::default();
    let raw = scan_folders(&[root.clone()], &state, |_, _| {}).unwrap();
    let size_groups = group_by_format_and_size(raw.files);
    let confirmed = find_confirmed_duplicates(size_groups, &state, |_, _, _, _| {}).unwrap();
    assert_eq!(confirmed.len(), 1, "Expected exactly 1 duplicate group");
    rank_duplicate_group("grp_1".into(), confirmed.into_iter().next().unwrap().1)
}

#[test]
fn t1_same_size_different_content_is_not_duplicate() {
    let root = make_temp_dir("no_fp");
    fs::write(root.join("a.txt"), b"AAAAAAAAAAAAAAAAAAAA").unwrap();
    fs::write(root.join("b.txt"), b"BBBBBBBBBBBBBBBBBBBB").unwrap();

    let state = AppState::default();
    let raw = scan_folders(&[root.clone()], &state, |_, _| {}).unwrap();
    let size_groups = group_by_format_and_size(raw.files);
    let confirmed = find_confirmed_duplicates(size_groups, &state, |_, _, _, _| {}).unwrap();
    assert!(confirmed.is_empty());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn t2_deeper_categorized_subfolder_beats_loose_root_file() {
    let root = make_temp_dir("deep_clean_wins");
    let deep = root.join("1405").join("سفر شمال").join("ساحل");
    fs::create_dir_all(&deep).unwrap();

    let data = vec![7u8; 24 * 1024];
    fs::write(root.join("photo.jpg"), &data).unwrap();
    fs::write(deep.join("photo.jpg"), &data).unwrap();

    let grp = scan_and_rank_single_group(&root);
    assert!(grp.files[0].parent_dir.contains("ساحل"));
    assert!(grp.files[0].recommended_keep);
    assert!(grp.files[1].selected_for_delete);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn t3_organized_shallow_beats_deep_backup_dump() {
    let root = make_temp_dir("backup_trap");
    let clean = root.join("Projects").join("Logo");
    let deep_backup = root
        .join("Backup")
        .join("Old_PC")
        .join("Desktop")
        .join("New folder")
        .join("Copy");
    fs::create_dir_all(&clean).unwrap();
    fs::create_dir_all(&deep_backup).unwrap();

    let data = vec![9u8; 20 * 1024];
    fs::write(clean.join("brand.png"), &data).unwrap();
    fs::write(deep_backup.join("brand.png"), &data).unwrap();

    let grp = scan_and_rank_single_group(&root);
    assert!(grp.files[0].parent_dir.contains("Logo"));
    assert!(!grp.files[0].selected_for_delete);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn t4_both_inside_backup_deeper_categorized_still_wins() {
    let root = make_temp_dir("both_in_backup");
    let backup_root = root.join("Backup");
    let backup_nested = backup_root.join("2025").join("Contracts");
    fs::create_dir_all(&backup_nested).unwrap();

    let data = vec![11u8; 18 * 1024];
    fs::write(backup_root.join("contract.pdf"), &data).unwrap();
    fs::write(backup_nested.join("contract.pdf"), &data).unwrap();

    let grp = scan_and_rank_single_group(&root);
    assert!(grp.files[0].parent_dir.contains("Contracts"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn t5_copy_prefix_and_persian_suffix_penalized() {
    let root = make_temp_dir("copy_patterns");
    let dir = root.join("اسناد");
    fs::create_dir_all(&dir).unwrap();

    let data = vec![13u8; 18 * 1024];
    fs::write(dir.join("قرارداد.txt"), &data).unwrap();
    fs::write(dir.join("کپی از قرارداد.txt"), &data).unwrap();
    fs::write(dir.join("Copy of قرارداد.txt"), &data).unwrap();
    fs::write(dir.join("قرارداد (1).txt"), &data).unwrap();

    let grp = scan_and_rank_single_group(&root);
    assert_eq!(grp.files[0].file_name, "قرارداد.txt");
    assert_eq!(grp.files.iter().filter(|f| f.selected_for_delete).count(), 3);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn t6_messenger_folder_loses_to_sorted_album() {
    let root = make_temp_dir("messenger");
    let wa = root.join("WhatsApp Images");
    let album = root.join("Albums").join("Family").join("2026");
    fs::create_dir_all(&wa).unwrap();
    fs::create_dir_all(&album).unwrap();

    let data = vec![21u8; 16 * 1024];
    fs::write(wa.join("IMG-20260101-WA0001.jpg"), &data).unwrap();
    fs::write(album.join("عید_خانوادگی.jpg"), &data).unwrap();

    let grp = scan_and_rank_single_group(&root);
    assert_eq!(grp.files[0].file_name, "عید_خانوادگی.jpg");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn t7_new_folder_inside_downloads_does_not_get_depth_bonus() {
    let root = make_temp_dir("new_folder_trap");
    let dl = root.join("Downloads");
    let nf = dl.join("پوشه جدید (2)");
    fs::create_dir_all(&nf).unwrap();

    let data = vec![33u8; 16 * 1024];
    fs::write(dl.join("invoice.pdf"), &data).unwrap();
    fs::write(nf.join("invoice.pdf"), &data).unwrap();

    let grp = scan_and_rank_single_group(&root);
    assert!(!grp.files[0].parent_dir.contains("پوشه جدید"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn t8_image_metadata_reads_dimensions() {
    let root = make_temp_dir("img_meta");
    let png_path = root.join("نمونه.png");
    fs::write(&png_path, MINI_PNG).unwrap();

    let meta = extract_metadata(&png_path, FileCategory::Image, "png", MINI_PNG.len() as u64);
    assert_eq!(meta.details.get("Dimensions").map(String::as_str), Some("1 x 1 px"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn t9_middle_byte_difference_caught_by_full_blake3_hash() {
    let root = make_temp_dir("middle_byte_diff");
    let mut a = vec![0x55u8; 32 * 1024];
    let mut b = a.clone();
    // Same first 4KB and same last 4KB, only 1 byte differs in the middle
    a[16 * 1024] = 0x00;
    b[16 * 1024] = 0xFF;

    fs::write(root.join("sample_a.bin"), &a).unwrap();
    fs::write(root.join("sample_b.bin"), &b).unwrap();

    let state = AppState::default();
    let raw = scan_folders(&[root.clone()], &state, |_, _| {}).unwrap();
    let size_groups = group_by_format_and_size(raw.files);
    assert_eq!(size_groups.len(), 1);

    let confirmed = find_confirmed_duplicates(size_groups, &state, |_, _, _, _| {}).unwrap();
    assert!(
        confirmed.is_empty(),
        "Full BLAKE3 stage must reject files whose middle bytes differ"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn t10_small_files_under_8kb_fast_path_confirmed() {
    let root = make_temp_dir("small_fast_path");
    let payload = b"Small Persian file test - \xd8\xb3\xd9\x84\xd8\xa7\xd9\x85";
    fs::write(root.join("note.txt"), payload).unwrap();
    fs::write(root.join("note (1).txt"), payload).unwrap();

    let grp = scan_and_rank_single_group(&root);
    assert_eq!(grp.files.len(), 2);
    assert_eq!(grp.files[0].file_name, "note.txt");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn t11_telegram_auto_filename_loses_to_human_renamed_file() {
    let root = make_temp_dir("telegram_name");
    let tg = root.join("Telegram Desktop");
    let sorted = root.join("Photos").join("1405");
    fs::create_dir_all(&tg).unwrap();
    fs::create_dir_all(&sorted).unwrap();

    let payload = vec![88u8; 20 * 1024];
    fs::write(tg.join("photo_2026-12-24_10-15-00.jpg"), &payload).unwrap();
    fs::write(sorted.join("طرح_نهایی_کلیر.jpg"), &payload).unwrap();

    let grp = scan_and_rank_single_group(&root);
    assert_eq!(grp.files[0].file_name, "طرح_نهایی_کلیر.jpg");
    assert!(
        grp.files[1]
            .score_breakdown
            .iter()
            .any(|s| s.contains("messenger")),
        "Telegram copy should be flagged as messenger auto-name/folder"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn t12_timestamps_never_affect_smart_ranking() {
    let root = make_temp_dir("no_timestamp_bias");
    let tg_dir = root.join("Telegram Desktop");
    let clean_dir = root.join("Archive").join("Designs");
    fs::create_dir_all(&tg_dir).unwrap();
    fs::create_dir_all(&clean_dir).unwrap();

    let payload = vec![99u8; 20 * 1024];
    // Write Telegram file first (older timestamp), then organized copy later
    fs::write(tg_dir.join("poster.jpg"), &payload).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(40));
    fs::write(clean_dir.join("poster.jpg"), &payload).unwrap();

    let grp = scan_and_rank_single_group(&root);
    assert!(grp.files[0].parent_dir.contains("Designs"));
    assert!(
        grp.files
            .iter()
            .all(|f| !f.score_breakdown.iter().any(|s| s.to_lowercase().contains("timestamp"))),
        "Smart ranking must not rely on filesystem timestamps"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn t13_reclaimable_space_sorts_many_medium_above_two_large() {
    let root = make_temp_dir("reclaimable_sort");
    let medium_payload = vec![0x11u8; 100 * 1024]; // 10 copies => 900 KB reclaimable
    let large_payload = vec![0x22u8; 500 * 1024];  // 2 copies  => 500 KB reclaimable

    for i in 0..10 {
        fs::write(root.join(format!("med_{}.bin", i)), &medium_payload).unwrap();
    }
    for i in 0..2 {
        fs::write(root.join(format!("big_{}.bin", i)), &large_payload).unwrap();
    }

    let state = AppState::default();
    let raw = scan_folders(&[root.clone()], &state, |_, _| {}).unwrap();
    let size_groups = group_by_format_and_size(raw.files);
    let confirmed = find_confirmed_duplicates(size_groups, &state, |_, _, _, _| {}).unwrap();
    let mut ranked: Vec<DuplicateGroup> = confirmed
        .into_iter()
        .enumerate()
        .map(|(i, (_, files))| rank_duplicate_group(format!("g{}", i), files))
        .collect();
    ranked.sort_by(|a, b| {
        b.reclaimable_bytes
            .cmp(&a.reclaimable_bytes)
            .then_with(|| b.size_bytes.cmp(&a.size_bytes))
    });

    assert_eq!(ranked.len(), 2);
    assert_eq!(ranked[0].size_bytes, 100 * 1024);
    assert_eq!(ranked[0].reclaimable_bytes, 900 * 1024);
    assert_eq!(ranked[1].size_bytes, 500 * 1024);
    assert_eq!(ranked[1].reclaimable_bytes, 500 * 1024);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn t14_quick_refresh_prunes_externally_deleted_folder() {
    use crate::commands::run_quick_refresh;
    use crate::state::TrackedFile;
    use std::collections::HashMap;

    let root = make_temp_dir("quick_refresh");
    let keep_dir = root.join("Projects");
    let keep_sub = keep_dir.join("Archive");
    let del_dir = root.join("OldFolder");
    fs::create_dir_all(&keep_sub).unwrap();
    fs::create_dir_all(&del_dir).unwrap();

    let p_a1 = keep_dir.join("a.bin");
    let p_a2 = del_dir.join("a.bin");
    let p_b1 = keep_dir.join("b.bin");
    let p_b2 = keep_sub.join("b.bin");
    let p_b3 = del_dir.join("b.bin");

    let data_a = vec![1u8; 4096];
    let data_b = vec![2u8; 8192];
    fs::write(&p_a1, &data_a).unwrap();
    fs::write(&p_a2, &data_a).unwrap();
    fs::write(&p_b1, &data_b).unwrap();
    fs::write(&p_b2, &data_b).unwrap();
    fs::write(&p_b3, &data_b).unwrap();

    let state = AppState::default();
    let mut reg = HashMap::new();
    reg.insert(1, TrackedFile { path: p_a1, group_id: "g1".into(), size_bytes: 4096 });
    reg.insert(2, TrackedFile { path: p_a2, group_id: "g1".into(), size_bytes: 4096 });
    reg.insert(3, TrackedFile { path: p_b1, group_id: "g2".into(), size_bytes: 8192 });
    reg.insert(4, TrackedFile { path: p_b2, group_id: "g2".into(), size_bytes: 8192 });
    reg.insert(5, TrackedFile { path: p_b3, group_id: "g2".into(), size_bytes: 8192 });

    let mut groups = HashMap::new();
    groups.insert("g1".into(), vec![1, 2]);
    groups.insert("g2".into(), vec![3, 4, 5]);
    state.replace_registry(reg, groups);

    // User deletes OldFolder directly in Windows Explorer
    fs::remove_dir_all(&del_dir).unwrap();

    let res = run_quick_refresh(&state).unwrap();
    assert_eq!(res.removed_ids.len(), 2);
    assert!(res.removed_ids.contains(&2));
    assert!(res.removed_ids.contains(&5));
    assert_eq!(res.resolved_groups_count, 1);
    assert_eq!(res.remaining_groups_count, 1);

    let remaining_reg = state.file_registry.lock().unwrap();
    assert_eq!(remaining_reg.len(), 2);
    assert!(remaining_reg.contains_key(&3));
    assert!(remaining_reg.contains_key(&4));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn t15_same_downloads_folder_reason_is_accurate() {
    let root = make_temp_dir("same_dl_reason");
    let dl = root.join("Downloads");
    fs::create_dir_all(&dl).unwrap();

    let payload = vec![5u8; 4096];
    fs::write(dl.join("222002.pdf"), &payload).unwrap();
    fs::write(dl.join("222002 (1).pdf"), &payload).unwrap();

    let grp = scan_and_rank_single_group(&root);
    assert_eq!(grp.files[0].file_name, "222002.pdf");
    let reason = grp.files[0].keep_reason.as_deref().unwrap_or("");
    assert!(
        !reason.to_lowercase().contains("outside download"),
        "File inside Downloads must not claim to be outside download folder, got: {}",
        reason
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn t16_undo_restores_persian_file_from_recycle_bin() {
    use crate::state::{TrackedFile, UndoEntry};
    use crate::undo::execute_undo;
    use std::collections::HashMap;

    let root = make_temp_dir("undo_recycle_bin");
    let keep_path = root.join("فایل_اصلی.txt");
    let dup_path = root.join("فایل_اصلی (1).txt");
    let content = b"Klear Recycle Bin Undo Verification Payload 2026";
    fs::write(&keep_path, content).unwrap();
    fs::write(&dup_path, content).unwrap();

    let state = AppState::default();
    let surv = TrackedFile {
        path: keep_path.clone(),
        group_id: "g1".into(),
        size_bytes: content.len() as u64,
    };
    let dup = TrackedFile {
        path: dup_path.clone(),
        group_id: "g1".into(),
        size_bytes: content.len() as u64,
    };

    let deleted_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    trash::delete(&dup_path).unwrap();
    assert!(!dup_path.exists(), "Duplicate file must be moved to Recycle Bin");

    state.replace_registry(HashMap::new(), HashMap::new());
    let (batch_id, count) = state.push_undo(
        vec![UndoEntry {
            file_id: 2,
            tracked: dup,
            deleted_at_unix: deleted_at,
        }],
        vec![(1, surv)],
    );
    assert_eq!(count, 1);

    let res = execute_undo(&state).unwrap();
    assert_eq!(res.batch_id, batch_id);
    assert_eq!(res.restored_ids, vec![2]);
    assert!(res.failed.is_empty(), "Unexpected undo failures: {:?}", res.failed);
    assert_eq!(res.remaining_undo_count, 0);
    assert!(dup_path.exists(), "Restored file must exist back at original path");
    assert_eq!(fs::read(&dup_path).unwrap(), content);

    // Verify both restored file & surviving peer are re-registered in AppState
    let reg = state.file_registry.lock().unwrap();
    assert!(reg.contains_key(&1));
    assert!(reg.contains_key(&2));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn t17_policy_filters_min_size_extensions_and_dev_folders() {
    use crate::policy::ScanPolicy;

    let root = make_temp_dir("policy_filter");
    let nm = root.join("node_modules").join("pkg");
    let app = root.join("Assets");
    fs::create_dir_all(&nm).unwrap();
    fs::create_dir_all(&app).unwrap();

    let small = vec![1u8; 4096];
    let big = vec![2u8; 200 * 1024];
    fs::write(nm.join("dup.bin"), &big).unwrap();
    fs::write(app.join("dup.bin"), &big).unwrap();
    fs::write(app.join("font_a.eot"), &big).unwrap();
    fs::write(app.join("font_b.eot"), &big).unwrap();
    fs::write(app.join("tiny_a.txt"), &small).unwrap();
    fs::write(app.join("tiny_b.txt"), &small).unwrap();
    fs::write(app.join("photo_a.jpg"), &big).unwrap();
    fs::write(app.join("photo_b.jpg"), &big).unwrap();

    let state = AppState::default();
    state.reset_scan_controls(ScanPolicy {
        min_size_bytes: 100 * 1024,
        max_size_bytes: None,
        excluded_categories: vec![],
        excluded_extensions: vec![".eot".into()],
        skip_dev_and_cache: true,
        fast_verify_large: false,
    });

    let raw = scan_folders(&[root.clone()], &state, |_, _| {}).unwrap();
    assert_eq!(raw.files.len(), 3); // dup.bin (Assets only) + photo_a.jpg + photo_b.jpg
    let size_groups = group_by_format_and_size(raw.files);
    assert_eq!(size_groups.len(), 1);
    assert_eq!(size_groups[0][0].extension, "jpg");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn t18_heavy_first_ordering_and_live_policy_skip_mid_pipeline() {
    use crate::hasher::find_confirmed_duplicates_live;
    use crate::policy::ScanPolicy;

    let root = make_temp_dir("live_policy_mid");
    let big_img = vec![7u8; 150 * 1024];
    let small_font = vec![9u8; 20 * 1024];
    fs::write(root.join("pic1.jpg"), &big_img).unwrap();
    fs::write(root.join("pic2.jpg"), &big_img).unwrap();
    fs::write(root.join("f1.eot"), &small_font).unwrap();
    fs::write(root.join("f2.eot"), &small_font).unwrap();

    let state = AppState::default();
    state.reset_scan_controls(ScanPolicy::default());
    let raw = scan_folders(&[root.clone()], &state, |_, _| {}).unwrap();
    let size_groups = group_by_format_and_size(raw.files);
    assert_eq!(size_groups.len(), 2);
    // Heavy-first invariant
    assert_eq!(size_groups[0][0].extension, "jpg");
    assert_eq!(size_groups[1][0].extension, "eot");

    // Simulate user tightening policy mid-scan before hashing starts
    state.update_policy(ScanPolicy {
        min_size_bytes: 100 * 1024,
        max_size_bytes: None,
        excluded_categories: vec![FileCategory::Other],
        excluded_extensions: vec![],
        skip_dev_and_cache: true,
        fast_verify_large: false,
    });

    let out = find_confirmed_duplicates_live(size_groups, 0, &state, |_| {}).unwrap();
    assert_eq!(out.confirmed.len(), 1);
    assert_eq!(out.confirmed[0].1[0].extension, "jpg");
    assert!(out.skipped_by_policy >= 2);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn t19_stop_early_returns_partial_results_without_error() {
    use crate::hasher::find_confirmed_duplicates_live;
    use crate::policy::ScanPolicy;

    let root = make_temp_dir("stop_early");
    let small = b"exact small duplicate payload under 8kb";
    fs::write(root.join("a1.txt"), small).unwrap();
    fs::write(root.join("a2.txt"), small).unwrap();

    let state = AppState::default();
    state.reset_scan_controls(ScanPolicy::default());
    let raw = scan_folders(&[root.clone()], &state, |_, _| {}).unwrap();
    let size_groups = group_by_format_and_size(raw.files);
    state.request_stop_early();

    let out = find_confirmed_duplicates_live(size_groups, 0, &state, |_| {}).unwrap();
    assert!(out.stopped_early);
    let _ = fs::remove_dir_all(&root);
}