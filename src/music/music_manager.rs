use kira::{
    AudioManager, AudioManagerSettings, DefaultBackend,
    sound::{
        FromFileError, PlaybackState,
        streaming::{StreamingSoundData, StreamingSoundHandle, StreamingSoundSettings},
    },
};
use macroquad::prelude::get_time;

use crate::core::game_manager::GameEvent;
use crate::music::config::{
    FADE_OUT_SECONDS, MASTER_VOLUME, MusicEvent, MusicMode, MusicTrack, fade_tween, instant_tween,
    volume_to_db,
};

struct PendingInterrupt {
    track: MusicTrack,
    started_at: f64,
}

pub struct MusicPlayer {
    manager: Option<AudioManager<DefaultBackend>>,
    current: Option<StreamingSoundHandle<FromFileError>>,
    current_track: Option<MusicTrack>,
    last_track: Option<MusicTrack>,
    mode: MusicMode,
    pending_interrupt: Option<PendingInterrupt>,
    ready: bool,
    volume: f32,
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
            ready: false,
            volume: MASTER_VOLUME,
        }
    }

    pub fn begin_menu_load(&mut self) {
        self.ready = self.play_track_now(MusicTrack::MenuTheme);
    }

    pub fn menu_ready(&self) -> bool {
        self.ready
    }

    pub fn play_menu(&mut self) {
        self.handle_music_event(MusicEvent::MenuRequested);
    }

    pub fn play_game(&mut self) {
        self.handle_music_event(MusicEvent::GameStarted);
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

    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        if let Some(sound) = self.current.as_mut() {
            sound.set_volume(volume_to_db(self.volume), instant_tween());
        }
    }

    pub fn handle_game_event(&mut self, event: GameEvent) {
        match event {
            GameEvent::CapitalConquered | GameEvent::CityConquered => {
                self.handle_music_event(MusicEvent::ImportantConquest);
            }
            GameEvent::DiceRolled => {}
        }
    }

    fn handle_music_event(&mut self, event: MusicEvent) {
        match event {
            MusicEvent::MenuRequested => {
                self.mode = MusicMode::Menu;
                self.pending_interrupt = None;

                if self.current_track != Some(MusicTrack::MenuTheme) {
                    self.play_track_now(MusicTrack::MenuTheme);
                }
            }
            MusicEvent::GameStarted => {
                self.mode = MusicMode::Game;
                self.pending_interrupt = None;
                self.play_random_track();
            }
            MusicEvent::ImportantConquest => {
                self.interrupt_with_random_track();
            }
        }
    }

    fn interrupt_with_random_track(&mut self) {
        if self.manager.is_none() {
            return;
        }

        let track = self.random_track();
        self.fade_out_current();
        self.pending_interrupt = Some(PendingInterrupt {
            track,
            started_at: get_time(),
        });
    }
    //Si una pendiente una interrupción que aun no se ha gestionado , se toca ahora mismo la pieza de música
    fn update_pending_interrupt(&mut self) -> bool {
        let Some(pending) = &self.pending_interrupt else {
            return false;
        };

        if get_time() - pending.started_at >= FADE_OUT_SECONDS {
            let track = pending.track;
            self.pending_interrupt = None;
            self.play_track_now(track);
        }

        true
    }

    fn play_random_track(&mut self) {
        let track = self.random_track();
        self.play_track_now(track);
    }

    fn random_track(&self) -> MusicTrack {
        match self.mode {
            MusicMode::Menu => MusicTrack::MenuTheme,
            MusicMode::Game => MusicTrack::random_gameplay_except(self.last_track),
        }
    }
    /// Cuando se manda tocar una pista ahora, se debe de realizar una interrupción
    /// de la anterior canción
    fn play_track_now(&mut self, track: MusicTrack) -> bool {
        if self.manager.is_none() {
            return true;
        }

        let path = track.path();
        let settings = StreamingSoundSettings::new()
            .volume(volume_to_db(self.volume))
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
                self.current_track = Some(track);
                self.last_track = Some(track);
                true
            }
            Err(err) => {
                eprintln!("No se pudo reproducir la pista {}: {err}", path.display());
                true
            }
        }
    }
    //parar de reproducirse suavemente
    fn fade_out_current(&mut self) {
        if let Some(sound) = self.current.as_mut() {
            sound.stop(fade_tween());
        }
    }
    //pararla inmediatamente
    fn stop_current_immediately(&mut self) {
        if let Some(sound) = self.current.as_mut() {
            sound.stop(instant_tween());
        }
        self.current = None;
        self.current_track = None;
    }
}
