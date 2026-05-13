use std::path::PathBuf;
use std::time::Duration;

use kira::{Decibels, Tween};
use macroquad::rand::gen_range;

pub const MASTER_VOLUME: f32 = 0.55;
pub const FADE_OUT_SECONDS: f64 = 1.2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicMode {
    Menu,
    Game,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicTrack {
    MenuTheme,
    GameTrackA,
    GameTrackB,
    GameTrackC,
    GameTrackD,
    GameTrackE,
    GameTrackF,
}

impl MusicTrack {
    #[allow(dead_code)]
    pub const ALL: [Self; 7] = [
        Self::MenuTheme,
        Self::GameTrackA,
        Self::GameTrackB,
        Self::GameTrackC,
        Self::GameTrackD,
        Self::GameTrackE,
        Self::GameTrackF,
    ];

    pub const GAMEPLAY: [Self; 6] = [
        Self::GameTrackA,
        Self::GameTrackB,
        Self::GameTrackC,
        Self::GameTrackD,
        Self::GameTrackE,
        Self::GameTrackF,
    ];

    pub fn file_name(self) -> &'static str {
        match self {
            Self::MenuTheme => "intro.ogg",
            Self::GameTrackF => "pista1.ogg",
            Self::GameTrackA => "pista2.ogg",
            Self::GameTrackB => "pista3.ogg",
            Self::GameTrackC => "pista4.ogg",
            Self::GameTrackD => "pista5.ogg",
            Self::GameTrackE => "pista6.ogg",
        }
    }

    pub fn path(self) -> PathBuf {
        music_dir().join(self.file_name())
    }

    pub fn random_gameplay_except(last_track: Option<Self>) -> Self {
        random_from_slice_except(&Self::GAMEPLAY, last_track)
    }

    #[allow(dead_code)]
    pub fn random_any_except(last_track: Option<Self>) -> Self {
        random_from_slice_except(&Self::ALL, last_track)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicEvent {
    MenuRequested,
    GameStarted,
    ImportantConquest,
}

pub fn music_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/musica")
}

#[allow(dead_code)]
pub fn master_volume_db() -> Decibels {
    volume_to_db(MASTER_VOLUME)
}

pub fn volume_to_db(volume: f32) -> Decibels {
    let volume = volume.clamp(0.0, 1.0);
    if volume <= 0.0 {
        Decibels::SILENCE
    } else {
        Decibels(20.0 * volume.log10())
    }
}

pub fn fade_tween() -> Tween {
    Tween {
        duration: Duration::from_secs_f64(FADE_OUT_SECONDS),
        ..Default::default()
    }
}

pub fn instant_tween() -> Tween {
    Tween {
        duration: Duration::ZERO,
        ..Default::default()
    }
}

fn random_from_slice_except(tracks: &[MusicTrack], last_track: Option<MusicTrack>) -> MusicTrack {
    if tracks.is_empty() {
        return MusicTrack::MenuTheme;
    }
    if tracks.len() == 1 {
        return tracks[0];
    }

    let mut track = tracks[gen_range(0, tracks.len() as i32) as usize];
    while Some(track) == last_track {
        track = tracks[gen_range(0, tracks.len() as i32) as usize];
    }
    track
}
