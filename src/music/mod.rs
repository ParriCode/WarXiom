use std::path::PathBuf;
use std::time::Duration;

use kira::{
    AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Tween,
    sound::{
        FromFileError, PlaybackState,
        streaming::{StreamingSoundData, StreamingSoundHandle, StreamingSoundSettings},
    },
};
use macroquad::prelude::get_time;
use macroquad::rand::gen_range;

use crate::core::game_manager::GameEvent;

const MASTER_VOLUME: f32 = 0.55;
const FADE_OUT_SECONDS: f64 = 1.2;
const MENU_TRACK_INDEX: usize = 0;

const TRACKS: [&str; 6] = [
    "pista1.ogg",
    "pista2.ogg",
    "pista3.ogg",
    "pista4.ogg",
    "pista5.ogg",
    "pista6.ogg",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MusicMode {
    Menu,
    Game,
}

struct PendingInterrupt {
    track_index: usize,
    started_at: f64,
}

pub struct MusicPlayer {
    manager: Option<AudioManager<DefaultBackend>>,
    current: Option<StreamingSoundHandle<FromFileError>>,
    current_track: Option<usize>,
    last_track: Option<usize>,
    mode: MusicMode,
    pending_interrupt: Option<PendingInterrupt>,
    music_dir: PathBuf,
    ready: bool,
}

impl MusicPlayer {
    pub fn new() -> Self {
        let manager = match AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()) {
            Ok(manager) => Some(manager),
            Err(err) => {
                eprintln!("No se pudo inicializar Kira: {err}");
                None
            }
        };

        Self {
            manager,
            current: None,
            current_track: None,
            last_track: None,
            mode: MusicMode::Menu,
            pending_interrupt: None,
            music_dir: project_music_dir(),
            ready: false,
        }
    }

    pub fn begin_menu_load(&mut self) {
        self.ready = self.play_track_now(MENU_TRACK_INDEX);
    }

    pub fn menu_ready(&self) -> bool {
        self.ready
    }

    pub fn play_menu(&mut self) {
        self.mode = MusicMode::Menu;
        self.pending_interrupt = None;

        if self.current_track != Some(MENU_TRACK_INDEX) {
            self.play_track_now(MENU_TRACK_INDEX);
        }
    }

    pub fn play_game(&mut self) {
        self.mode = MusicMode::Game;
        self.pending_interrupt = None;
        self.play_random_track();
    }

    pub fn update(&mut self) {
        if self.manager.is_none() {
            self.ready = true;
            return;
        }

        if self.update_pending_interrupt() {
            return;
        }

        if self
            .current
            .as_ref()
            .map_or(true, |sound| sound.state() == PlaybackState::Stopped)
        {
            self.play_random_track();
        }
    }

    pub fn handle_game_event(&mut self, event: GameEvent) {
        match event {
            GameEvent::CapitalConquered | GameEvent::CityConquered => {
                self.interrupt_with_random_track();
            }
        }
    }

    fn interrupt_with_random_track(&mut self) {
        if self.manager.is_none() {
            return;
        }

        let track_index = self.random_track_index();
        self.fade_out_current();
        self.pending_interrupt = Some(PendingInterrupt {
            track_index,
            started_at: get_time(),
        });
    }

    fn update_pending_interrupt(&mut self) -> bool {
        let Some(pending) = &self.pending_interrupt else {
            return false;
        };

        if get_time() - pending.started_at >= FADE_OUT_SECONDS {
            let track_index = pending.track_index;
            self.pending_interrupt = None;
            self.play_track_now(track_index);
        }

        true
    }

    fn play_random_track(&mut self) {
        let track_index = self.random_track_index();
        self.play_track_now(track_index);
    }

    fn play_track_now(&mut self, track_index: usize) -> bool {
        if self.manager.is_none() {
            return true;
        }

        let path = self.track_path(track_index);
        let settings = StreamingSoundSettings::new()
            .volume(master_volume_db())
            .fade_in_tween(Some(instant_tween()));

        let sound_data = match StreamingSoundData::from_file(&path) {
            Ok(sound_data) => sound_data.with_settings(settings),
            Err(err) => {
                eprintln!("No se pudo abrir la pista {}: {err}", path.display());
                return true;
            }
        };

        self.stop_current_immediately();
        let Some(manager) = self.manager.as_mut() else {
            return true;
        };
        match manager.play(sound_data) {
            Ok(handle) => {
                self.current = Some(handle);
                self.current_track = Some(track_index);
                self.last_track = Some(track_index);
                true
            }
            Err(err) => {
                eprintln!("No se pudo reproducir la pista {}: {err}", path.display());
                true
            }
        }
    }

    fn fade_out_current(&mut self) {
        if let Some(sound) = self.current.as_mut() {
            sound.stop(fade_tween());
        }
    }

    fn stop_current_immediately(&mut self) {
        if let Some(sound) = self.current.as_mut() {
            sound.stop(instant_tween());
        }
        self.current = None;
        self.current_track = None;
    }

    fn track_path(&self, track_index: usize) -> PathBuf {
        self.music_dir.join(TRACKS[track_index])
    }

    fn random_track_index(&self) -> usize {
        if TRACKS.len() <= 1 {
            return 0;
        }

        let mut track_index = gen_range(0, TRACKS.len() as i32) as usize;
        while Some(track_index) == self.last_track {
            track_index = gen_range(0, TRACKS.len() as i32) as usize;
        }
        track_index
    }
}

fn project_music_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/musica")
}

fn master_volume_db() -> Decibels {
    if MASTER_VOLUME <= 0.0 {
        Decibels::SILENCE
    } else {
        Decibels(20.0 * MASTER_VOLUME.log10())
    }
}

fn fade_tween() -> Tween {
    Tween {
        duration: Duration::from_secs_f64(FADE_OUT_SECONDS),
        ..Default::default()
    }
}

fn instant_tween() -> Tween {
    Tween {
        duration: Duration::ZERO,
        ..Default::default()
    }
}
