use crate::models::FileMetadata;
use std::fs::File;
use std::io::Read;
use std::path::Path;

const MAX_PDF_PARSE_BYTES: u64 = 50 * 1024 * 1024;

pub fn extract(path: &Path, extension: &str, size_bytes: u64) -> FileMetadata {
    match extension {
        "pdf" => extract_pdf(path, size_bytes),
        "docx" | "xlsx" | "pptx" => extract_ooxml(path),
        _ => FileMetadata::default(),
    }
}

fn decode_pdf_string(bytes: &[u8]) -> String {
    if bytes.len() >= 2 && bytes[0] == 0xFE && bytes[1] == 0xFF {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&units).trim().to_string();
    }
    if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&units).trim().to_string();
    }
    if let Ok(utf8) = std::str::from_utf8(bytes) {
        return utf8.trim().to_string();
    }
    bytes
        .iter()
        .map(|&b| b as char)
        .collect::<String>()
        .trim()
        .to_string()
}

fn extract_pdf(path: &Path, size_bytes: u64) -> FileMetadata {
    let mut meta = FileMetadata::default();
    if size_bytes > MAX_PDF_PARSE_BYTES {
        meta.details
            .insert("Note".into(), "Large PDF (skipped deep parse)".into());
        return meta;
    }

    if let Ok(doc) = lopdf::Document::load(path) {
        meta.details
            .insert("Pages".into(), doc.get_pages().len().to_string());
        meta.richness_score += 3;

        if let Ok(info_ref) = doc.trailer.get(b"Info").and_then(|o| o.as_reference()) {
            if let Ok(info_dict) = doc.get_dictionary(info_ref) {
                for (key, label) in [(b"Title".as_slice(), "Title"), (b"Author".as_slice(), "Author")] {
                    if let Ok(obj) = info_dict.get(key) {
                        if let Ok(bytes) = obj.as_str() {
                            let val = decode_pdf_string(bytes);
                            if !val.is_empty() {
                                meta.details.insert(label.into(), val);
                                meta.richness_score += 4;
                            }
                        }
                    }
                }
            }
        }
    }
    meta
}

fn extract_ooxml(path: &Path) -> FileMetadata {
    let mut meta = FileMetadata::default();
    let Ok(file) = File::open(path) else {
        return meta;
    };
    let Ok(mut archive) = zip::ZipArchive::new(file) else {
        return meta;
    };

    if let Ok(mut core_xml) = archive.by_name("docProps/core.xml") {
        let mut xml = String::new();
        if core_xml.read_to_string(&mut xml).is_ok() {
            if let Some(author) = extract_xml_tag(&xml, "dc:creator") {
                meta.details.insert("Author".into(), author);
                meta.richness_score += 4;
            }
            if let Some(title) = extract_xml_tag(&xml, "dc:title") {
                meta.details.insert("Title".into(), title);
                meta.richness_score += 4;
            }
            if let Some(rev) = extract_xml_tag(&xml, "cp:revision") {
                meta.details.insert("Revision".into(), rev);
            }
        }
    }

    if let Ok(mut app_xml) = archive.by_name("docProps/app.xml") {
        let mut xml = String::new();
        if app_xml.read_to_string(&mut xml).is_ok() {
            if let Some(pages) = extract_xml_tag(&xml, "Pages") {
                meta.details.insert("Pages".into(), pages);
            } else if let Some(slides) = extract_xml_tag(&xml, "Slides") {
                meta.details.insert("Slides".into(), slides);
            }
        }
    }

    meta
}

fn extract_xml_tag(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{}>", tag);
    let close = format!("</{}>", tag);
    let start = xml.find(&open)? + open.len();
    let end = xml[start..].find(&close)?;
    let value = xml[start..start + end].trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}