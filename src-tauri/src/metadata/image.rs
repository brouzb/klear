use crate::models::FileMetadata;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - if month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = month as u64;
    let d = day as u64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + (doe as i64) - 719_468
}

fn parse_exif_datetime(raw: &str) -> Option<u64> {
    let cleaned = raw.trim().trim_matches('"');
    let mut parts = cleaned.split(|c| c == ' ' || c == 'T');
    let date_part = parts.next()?;
    let time_part = parts.next().unwrap_or("00:00:00");

    let d: Vec<u32> = date_part
        .split(|c| c == '-' || c == ':')
        .filter_map(|p| p.parse().ok())
        .collect();
    if d.len() < 3 || d[0] < 1970 || d[1] == 0 || d[1] > 12 || d[2] == 0 || d[2] > 31 {
        return None;
    }

    let t: Vec<u32> = time_part
        .split(':')
        .filter_map(|p| p.parse().ok())
        .collect();
    let (h, m, s) = (
        *t.first().unwrap_or(&0) as i64,
        *t.get(1).unwrap_or(&0) as i64,
        *t.get(2).unwrap_or(&0) as i64,
    );

    let days = days_from_civil(d[0] as i64, d[1], d[2]);
    let secs = days * 86_400 + h * 3_600 + m * 60 + s;
    u64::try_from(secs).ok()
}

pub fn extract(path: &Path) -> FileMetadata {
    let mut meta = FileMetadata::default();

    if let Ok(dim) = imagesize::size(path) {
        meta.details
            .insert("Dimensions".into(), format!("{} x {} px", dim.width, dim.height));
        meta.richness_score += 4;
    }

    if let Ok(file) = File::open(path) {
        let mut reader = BufReader::new(file);
        if let Ok(exif_data) = exif::Reader::new().read_from_container(&mut reader) {
            if let Some(dt) = exif_data.get_field(exif::Tag::DateTimeOriginal, exif::In::PRIMARY) {
                let text = dt.display_value().to_string();
                meta.content_timestamp = parse_exif_datetime(&text);
                meta.details.insert("Taken Date".into(), text);
                meta.richness_score += 8;
            }
            if let Some(model) = exif_data.get_field(exif::Tag::Model, exif::In::PRIMARY) {
                meta.details.insert(
                    "Camera".into(),
                    model.display_value().to_string().trim_matches('"').to_string(),
                );
                meta.richness_score += 5;
            }
            if exif_data
                .get_field(exif::Tag::GPSLatitude, exif::In::PRIMARY)
                .is_some()
            {
                meta.details.insert("GPS Data".into(), "Present".into());
                meta.richness_score += 3;
            }
        }
    }

    meta
}