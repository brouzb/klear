# Klear

**Fast, safe duplicate file finder for Windows 10 & 11** — built with **Rust**, **Tauri v2**, and a **Material Design 3** interface.

Drop any folder into Klear to find exact duplicate files at high speed, inspect format-specific properties, and automatically keep the cleanest original copy.

## Highlights

- **Heavy-First, Zero-Thrashing Engine:** Groups by normalized extension and exact byte size -> 4 KB head/tail partial BLAKE3 -> sequential 1 MB streaming BLAKE3 for files `>= 4 MB` (preventing HDD head thrashing). Optional **Fast Verify > 100 MB** uses 16 evenly-spaced 64 KB BLAKE3 samples across large archives/videos while still full-hashing mutable containers (`.vhd`, `.vmdk`, `.sqlite`, `.db`).
- **Live Mid-Scan Controls & Stop-and-Show-Found:** Adjust minimum/maximum file sizes, toggle categories, exclude custom extensions (e.g. `eot, dll`), toggle fast >100 MB verification, or skip dev/cache folders (`node_modules`, `.git`, caches) live during a scan — or click **Stop & Show Found** to inspect confirmed duplicates immediately.
- **Timestamp-Free Smart Auto-Keep:** Favors clean human filenames and deeper categorized subfolders while penalizing copy suffixes, Telegram/WhatsApp dumps, and backup folders — with transparent ranking signals in the Inspector.
- **Realistic Recycle Bin Undo (`Undo` / `Ctrl+Z`):** Multi-step undo (up to 20 actions) restores deleted files directly from the Windows Recycle Bin back to their exact original paths and groups without ever overwriting existing files.
- **Double-Click Open, Stable Layout & Instant Refresh (`F5`):** Double-click any file row to open it in its default Windows app. Cards stay anchored in place during deletion; press `Refresh` (`F5`) to prune externally deleted files and re-sort by reclaimable space without rescanning.
- **Format-Aware Inspector & Full RTL/LTR Path Isolation:** Image/video thumbnails, native PDF/media preview, EXIF/ID3/MP4/PDF/OOXML/ZIP metadata, OneDrive cloud-placeholder safety, and bundled offline `Vazirmatn` fallback for Persian filenames.

## Download

Download the standalone portable binary (`Klear_Portable_v1.0.0.exe` — no installation required) from [Releases](../../releases/latest) and verify integrity with `SHA256SUMS.txt`.

> Requires Windows 10 or 11 (x64) with Microsoft Edge WebView2 Runtime (pre-installed on modern Windows).

## Build From Source

Prerequisites: **Node.js 20+** and **Rust (stable MSVC toolchain)**.

```powershell
npm install
npm run tauri dev
```

Build the standalone portable Windows executable:

```powershell
npm run tauri build -- --no-bundle
```

Run backend unit tests (19 scenarios):

```powershell
cd src-tauri
cargo test
```

## License

MIT — see [LICENSE](LICENSE).