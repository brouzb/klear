use crate::models::FileMetadata;
use lofty::prelude::{Accessor, AudioFile, TaggedFileExt};
use lofty::probe::Probe;
use std::path::Path;

pub fn extract(path: &Path) -> FileMetadata {
    let mut meta = FileMetadata::default();

    let Ok(probe) = Probe::open(path) else {
        return meta;
    };
    let Ok(tagged_file) = probe.read() else {
        return meta;
    };

    let props = tagged_file.properties();
    let secs = props.duration().as_secs();
    if secs > 0 {
        meta.details
            .insert("Duration".into(), format!("{:02}:{:02}", secs / 60, secs % 60));
    }
    if let Some(br) = props.audio_bitrate() {
        meta.details.insert("Bitrate".into(), format!("{} kbps", br));
    }
    if let Some(sr) = props.sample_rate() {
        meta.details.insert("Sample Rate".into(), format!("{} Hz", sr));
    }

    if let Some(tag) = tagged_file.primary_tag().or_else(|| tagged_file.first_tag()) {
        if let Some(artist) = tag.artist() {
            meta.details.insert("Artist".into(), artist.to_string());
            meta.richness_score += 4;
        }
        if let Some(album) = tag.album() {
            meta.details.insert("Album".into(), album.to_string());
            meta.richness_score += 3;
        }
        if let Some(title) = tag.title() {
            meta.details.insert("Title".into(), title.to_string());
            meta.richness_score += 3;
        }
        if tag.picture_count() > 0 {
            meta.details.insert("Cover Art".into(), "Embedded".into());
            meta.richness_score += 5;
        }
    }

    meta
}