use crate::models::FileMetadata;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

pub fn extract(path: &Path, extension: &str) -> FileMetadata {
    let mut meta = FileMetadata::default();
    if !matches!(extension, "mp4" | "mov" | "m4v") {
        return meta;
    }

    let Ok(file) = File::open(path) else {
        return meta;
    };
    let Ok(file_meta) = file.metadata() else {
        return meta;
    };
    let reader = BufReader::new(file);

    if let Ok(mp4_reader) = mp4::Mp4Reader::read_header(reader, file_meta.len()) {
        let secs = mp4_reader.duration().as_secs();
        if secs > 0 {
            meta.details
                .insert("Duration".into(), format!("{:02}:{:02}", secs / 60, secs % 60));
        }

        let mut audio_tracks = 0usize;
        let mut sub_tracks = 0usize;

        for track in mp4_reader.tracks().values() {
            match track.track_type() {
                Ok(mp4::TrackType::Video) => {
                    meta.details.insert(
                        "Resolution".into(),
                        format!("{} x {}", track.width(), track.height()),
                    );
                    if track.bitrate() > 0 {
                        meta.details
                            .insert("Video Bitrate".into(), format!("{} kbps", track.bitrate() / 1000));
                    }
                    meta.richness_score += 5;
                }
                Ok(mp4::TrackType::Audio) => audio_tracks += 1,
                Ok(mp4::TrackType::Subtitle) => sub_tracks += 1,
                _ => {}
            }
        }

        if audio_tracks > 0 {
            meta.details.insert("Audio Streams".into(), audio_tracks.to_string());
        }
        if sub_tracks > 0 {
            meta.details.insert("Subtitles".into(), sub_tracks.to_string());
            meta.richness_score += 3;
        }
    }

    meta
}