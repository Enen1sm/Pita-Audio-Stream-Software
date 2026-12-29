//! Global audio playback engine, queue state, Media Session API, and keyboard shortcuts.
use gloo_net::http::Request;
use leptos::html;
use leptos::prelude::*;
use pita_shared::model::{
    MaterializeTrackRequest, PlaybackDescriptor, PlaybackKind, ProviderId, RecordPlayRequest,
    TrackSummary,
};
use pita_shared::queue::{PrevStep, QueueState, RepeatMode};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{
    HtmlAudioElement, MediaMetadata, MediaMetadataInit, MediaPositionState, MediaSessionAction,
    MediaSessionActionDetails, MediaSessionPlaybackState,
};

type MediaClosure = Closure<dyn FnMut(MediaSessionActionDetails) -> js_sys::Undefined>;

/// Holds the single persistent HTMLAudioElement and browser event closures on the main thread.
struct AudioRuntime {
    audio: HtmlAudioElement,
    _audio_listeners: Vec<Closure<dyn FnMut(web_sys::Event)>>,
    _media_handlers: Vec<MediaClosure>,
    _key_listener: Option<Closure<dyn FnMut(web_sys::KeyboardEvent)>>,
}

/// Global reactive player state shared across all routes so playback persists during navigation.
#[derive(Clone, Copy)]
pub struct PlayerState {
    pub current_track: RwSignal<Option<TrackSummary>>,
    pub queue_state: RwSignal<QueueState>,
    pub is_playing: RwSignal<bool>,
    pub is_loading: RwSignal<bool>,
    pub shuffle: RwSignal<bool>,
    pub repeat: RwSignal<RepeatMode>,
    pub position_ms: RwSignal<i64>,
    pub duration_ms: RwSignal<i64>,
    pub volume: RwSignal<f64>,
    pub is_muted: RwSignal<bool>,
    pub is_seeking: RwSignal<bool>,
    pub queue_open: RwSignal<bool>,
    pub error_message: RwSignal<Option<String>>,
    pub status_notice: RwSignal<Option<String>>,
    pub undo_queue_snapshot: RwSignal<Option<QueueState>>,
    pub youtube_video_id: RwSignal<Option<String>>,
    pub queue_toggle_ref: NodeRef<html::Button>,
    last_logged_track_id: RwSignal<Option<String>>,
    runtime: StoredValue<Option<AudioRuntime>, LocalStorage>,
}

impl PlayerState {
    pub fn new() -> Self {
        let state = Self {
            current_track: RwSignal::new(None),
            queue_state: RwSignal::new(QueueState::default()),
            is_playing: RwSignal::new(false),
            is_loading: RwSignal::new(false),
            shuffle: RwSignal::new(false),
            repeat: RwSignal::new(RepeatMode::Off),
            position_ms: RwSignal::new(0),
            duration_ms: RwSignal::new(0),
            volume: RwSignal::new(0.84),
            is_muted: RwSignal::new(false),
            is_seeking: RwSignal::new(false),
            queue_open: RwSignal::new(false),
            error_message: RwSignal::new(None),
            status_notice: RwSignal::new(None),
            undo_queue_snapshot: RwSignal::new(None),
            youtube_video_id: RwSignal::new(None),
            queue_toggle_ref: NodeRef::new(),
            last_logged_track_id: RwSignal::new(None),
            runtime: StoredValue::new_local(None),
        };
        state.init_runtime();
        state
    }

    fn init_runtime(&self) {
        let Ok(audio) = HtmlAudioElement::new() else {
            return;
        };
        audio.set_preload("metadata");
        audio.set_volume(self.volume.get_untracked());

        let mut audio_listeners: Vec<Closure<dyn FnMut(web_sys::Event)>> = Vec::new();
        let target: &web_sys::EventTarget = audio.as_ref();

        // loadstart / waiting -> buffering
        for evt in ["loadstart", "waiting"] {
            let this = *self;
            let cb = Closure::wrap(Box::new(move |_ev: web_sys::Event| {
                this.is_loading.set(true);
            }) as Box<dyn FnMut(web_sys::Event)>);
            let _ = target.add_event_listener_with_callback(evt, cb.as_ref().unchecked_ref());
            audio_listeners.push(cb);
        }

        // canplay -> ready
        {
            let this = *self;
            let cb = Closure::wrap(Box::new(move |_ev: web_sys::Event| {
                this.is_loading.set(false);
            }) as Box<dyn FnMut(web_sys::Event)>);
            let _ = target.add_event_listener_with_callback("canplay", cb.as_ref().unchecked_ref());
            audio_listeners.push(cb);
        }

        // loadedmetadata
        {
            let this = *self;
            let audio_ref = audio.clone();
            let cb = Closure::wrap(Box::new(move |_ev: web_sys::Event| {
                let dur = audio_ref.duration();
                if dur.is_finite() && dur > 0.0 {
                    this.duration_ms.set((dur * 1000.0) as i64);
                    this.sync_media_position();
                }
            }) as Box<dyn FnMut(web_sys::Event)>);
            let _ = target
                .add_event_listener_with_callback("loadedmetadata", cb.as_ref().unchecked_ref());
            audio_listeners.push(cb);
        }

        // timeupdate
        {
            let this = *self;
            let audio_ref = audio.clone();
            let cb = Closure::wrap(Box::new(move |_ev: web_sys::Event| {
                if !this.is_seeking.get_untracked() {
                    let pos_ms = (audio_ref.current_time() * 1000.0).max(0.0) as i64;
                    this.position_ms.set(pos_ms);
                    this.maybe_log_play_history(pos_ms);
                }
            }) as Box<dyn FnMut(web_sys::Event)>);
            let _ =
                target.add_event_listener_with_callback("timeupdate", cb.as_ref().unchecked_ref());
            audio_listeners.push(cb);
        }

        // play / playing
        for evt in ["play", "playing"] {
            let this = *self;
            let cb = Closure::wrap(Box::new(move |_ev: web_sys::Event| {
                this.is_playing.set(true);
                this.is_loading.set(false);
                this.error_message.set(None);
                this.set_media_playback_state(MediaSessionPlaybackState::Playing);
                this.sync_media_position();
            }) as Box<dyn FnMut(web_sys::Event)>);
            let _ = target.add_event_listener_with_callback(evt, cb.as_ref().unchecked_ref());
            audio_listeners.push(cb);
        }

        // pause
        {
            let this = *self;
            let cb = Closure::wrap(Box::new(move |_ev: web_sys::Event| {
                this.is_playing.set(false);
                this.is_loading.set(false);
                this.set_media_playback_state(MediaSessionPlaybackState::Paused);
                this.sync_media_position();
            }) as Box<dyn FnMut(web_sys::Event)>);
            let _ = target.add_event_listener_with_callback("pause", cb.as_ref().unchecked_ref());
            audio_listeners.push(cb);
        }

        // ended
        {
            let this = *self;
            let cb = Closure::wrap(Box::new(move |_ev: web_sys::Event| {
                this.advance_track(true);
            }) as Box<dyn FnMut(web_sys::Event)>);
            let _ = target.add_event_listener_with_callback("ended", cb.as_ref().unchecked_ref());
            audio_listeners.push(cb);
        }

        // error
        {
            let this = *self;
            let cb = Closure::wrap(Box::new(move |_ev: web_sys::Event| {
                this.is_playing.set(false);
                this.is_loading.set(false);
                this.error_message
                    .set(Some("Gagal memutar aliran audio lagu ini.".to_string()));
                this.set_media_playback_state(MediaSessionPlaybackState::Paused);
            }) as Box<dyn FnMut(web_sys::Event)>);
            let _ = target.add_event_listener_with_callback("error", cb.as_ref().unchecked_ref());
            audio_listeners.push(cb);
        }

        let media_handlers = self.register_media_session_handlers();
        let key_listener = self.register_keyboard_shortcuts();

        self.runtime.set_value(Some(AudioRuntime {
            audio,
            _audio_listeners: audio_listeners,
            _media_handlers: media_handlers,
            _key_listener: key_listener,
        }));
    }

    fn register_media_session_handlers(&self) -> Vec<MediaClosure> {
        let mut handlers = Vec::new();
        let Some(window) = web_sys::window() else {
            return handlers;
        };
        let session = window.navigator().media_session();

        let actions = [
            MediaSessionAction::Play,
            MediaSessionAction::Pause,
            MediaSessionAction::Previoustrack,
            MediaSessionAction::Nexttrack,
            MediaSessionAction::Seekto,
        ];

        for action in actions {
            let this = *self;
            let cb = Closure::wrap(Box::new(move |details: MediaSessionActionDetails| {
                match action {
                    MediaSessionAction::Play => this.resume(),
                    MediaSessionAction::Pause => this.pause(),
                    MediaSessionAction::Previoustrack => this.prev(),
                    MediaSessionAction::Nexttrack => this.next(),
                    MediaSessionAction::Seekto => {
                        if let Some(secs) = details.get_seek_time() {
                            this.seek_to_ms((secs * 1000.0).max(0.0) as i64);
                        }
                    }
                    _ => {}
                }
                js_sys::Undefined::UNDEFINED
            })
                as Box<dyn FnMut(MediaSessionActionDetails) -> js_sys::Undefined>);

            session.set_action_handler(action, Some(cb.as_ref().unchecked_ref()));
            handlers.push(cb);
        }

        handlers
    }

    fn register_keyboard_shortcuts(&self) -> Option<Closure<dyn FnMut(web_sys::KeyboardEvent)>> {
        let window = web_sys::window()?;
        let this = *self;
        let cb = Closure::wrap(Box::new(move |ev: web_sys::KeyboardEvent| {
            // Escape always closes the queue drawer, even when focus is on a button or link inside it.
            if ev.key() == "Escape" && this.queue_open.get_untracked() {
                ev.prevent_default();
                this.close_queue();
                return;
            }
            if ev.ctrl_key() || ev.meta_key() || ev.alt_key() {
                return;
            }
            if is_interactive_target(&ev) {
                return;
            }
            match ev.key().as_str() {
                " " if this.current_track.get_untracked().is_some() => {
                    ev.prevent_default();
                    this.toggle_play();
                }
                "m" | "M" => {
                    this.toggle_mute();
                }
                "ArrowRight" if this.current_track.get_untracked().is_some() => {
                    ev.prevent_default();
                    this.seek_to_ms(this.position_ms.get_untracked() + 5_000);
                }
                "ArrowLeft" if this.current_track.get_untracked().is_some() => {
                    ev.prevent_default();
                    this.seek_to_ms(this.position_ms.get_untracked() - 5_000);
                }
                _ => {}
            }
        }) as Box<dyn FnMut(web_sys::KeyboardEvent)>);

        let target: &web_sys::EventTarget = window.as_ref();
        let _ = target.add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
        Some(cb)
    }

    /// Closes the queue drawer and restores focus to the queue toggle button.
    pub fn close_queue(&self) {
        self.queue_open.set(false);
        if let Some(btn) = self.queue_toggle_ref.get_untracked() {
            let _ = btn.focus();
        }
    }

    /// Loads a queue of tracks and immediately plays the track at `start_index`.
    pub fn play_queue(&self, tracks: Vec<TrackSummary>, start_index: usize) {
        let mut selected: Option<TrackSummary> = None;
        self.undo_queue_snapshot.set(None);
        self.queue_state.update(|q| {
            q.shuffle = self.shuffle.get_untracked();
            q.repeat = self.repeat.get_untracked();
            selected = q.set_tracks(tracks, start_index).cloned();
        });
        if let Some(track) = selected {
            self.load_and_play(track);
        }
    }

    /// Appends a track to the queue; starts playback if the queue was empty.
    pub fn enqueue(&self, track: TrackSummary) {
        let mut started = false;
        self.undo_queue_snapshot.set(None);
        let title = track.title.clone();
        self.queue_state.update(|q| {
            started = q.enqueue(track.clone());
        });
        if started {
            self.load_and_play(track);
        } else {
            self.status_notice
                .set(Some(format!("Ditambahkan ke antrean: {title}")));
        }
    }

    /// Jumps directly to an index inside the existing queue.
    pub fn play_queue_index(&self, index: usize) {
        let mut selected = None;
        self.queue_state.update(|q| {
            selected = q.jump_to(index).cloned();
        });
        if let Some(track) = selected {
            self.load_and_play(track);
        }
    }

    /// Removes an item at `index` from the queue, switching playback if the active track changed.
    pub fn remove_from_queue(&self, index: usize) {
        let mut next_active: Option<TrackSummary> = None;
        let mut active_changed = false;
        self.queue_state.update(|q| {
            active_changed = q.remove_at(index);
            next_active = q.current().cloned();
        });
        if active_changed {
            if let Some(track) = next_active {
                self.load_and_play(track);
            } else {
                self.stop_playback();
            }
        }
    }

    /// Clears all upcoming tracks while keeping a snapshot so the user can undo immediately.
    pub fn clear_upcoming(&self) {
        let prev = self.queue_state.get_untracked();
        if prev.items.len() > 1 {
            self.undo_queue_snapshot.set(Some(prev));
        }
        self.queue_state.update(|q| q.clear_upcoming());
        self.status_notice
            .set(Some("Antrean berikutnya dikosongkan.".to_string()));
    }

    /// Restores the queue from the undo snapshot if available.
    pub fn undo_clear_upcoming(&self) {
        if let Some(snapshot) = self.undo_queue_snapshot.get_untracked() {
            self.queue_state.set(snapshot);
            self.undo_queue_snapshot.set(None);
            self.status_notice
                .set(Some("Daftar antrean dipulihkan.".to_string()));
        }
    }

    /// Toggles between play and pause.
    pub fn toggle_play(&self) {
        if self.is_playing.get_untracked() {
            self.pause();
        } else {
            self.resume();
        }
    }

    /// Plays the currently loaded audio track and surfaces playback errors if rejected.
    pub fn resume(&self) {
        let this = *self;
        self.runtime.with_value(|rt| {
            if let Some(rt) = rt {
                match rt.audio.play() {
                    Ok(promise) => {
                        spawn_local(async move {
                            if JsFuture::from(promise).await.is_err() {
                                this.is_playing.set(false);
                                this.is_loading.set(false);
                                this.error_message.set(Some(
                                    "Pemutaran diblokir browser. Klik Putar kembali.".to_string(),
                                ));
                            }
                        });
                    }
                    Err(_) => {
                        this.error_message
                            .set(Some("Tidak dapat memulai pemutaran audio.".to_string()));
                    }
                }
            }
        });
    }

    /// Pauses audio playback.
    pub fn pause(&self) {
        self.runtime.with_value(|rt| {
            if let Some(rt) = rt {
                let _ = rt.audio.pause();
            }
        });
    }

    /// Retries loading and playing the current track after a playback failure.
    pub fn retry_current(&self) {
        if let Some(track) = self.current_track.get_untracked() {
            self.load_and_play(track);
        }
    }

    /// Skips to the next track in the queue.
    pub fn next(&self) {
        self.advance_track(false);
    }

    /// Restarts current track if > 3s, otherwise skips to previous track.
    pub fn prev(&self) {
        let pos = self.position_ms.get_untracked();
        let mut step = PrevStep::NoChange;
        let mut next_track: Option<TrackSummary> = None;
        self.queue_state.update(|q| {
            q.repeat = self.repeat.get_untracked();
            step = q.step_prev(pos);
            if matches!(step, PrevStep::SwitchTo(_)) {
                next_track = q.current().cloned();
            }
        });

        match step {
            PrevStep::RestartCurrent => self.seek_to_ms(0),
            PrevStep::SwitchTo(_) => {
                if let Some(track) = next_track {
                    self.load_and_play(track);
                }
            }
            PrevStep::NoChange => {}
        }
    }

    /// Seeks playback to `target_ms`.
    pub fn seek_to_ms(&self, target_ms: i64) {
        let clamped_ms = target_ms.clamp(0, self.duration_ms.get_untracked().max(0));
        self.position_ms.set(clamped_ms);
        self.runtime.with_value(|rt| {
            if let Some(rt) = rt {
                rt.audio.set_current_time(clamped_ms as f64 / 1000.0);
            }
        });
        self.sync_media_position();
    }

    /// Sets volume (0.0 .. 1.0) and unmutes if raised above zero.
    pub fn set_volume(&self, level: f64) {
        let clamped = level.clamp(0.0, 1.0);
        self.volume.set(clamped);
        if clamped > 0.0 && self.is_muted.get_untracked() {
            self.is_muted.set(false);
        }
        self.runtime.with_value(|rt| {
            if let Some(rt) = rt {
                rt.audio.set_muted(self.is_muted.get_untracked());
                rt.audio.set_volume(clamped);
            }
        });
    }

    /// Toggles audio mute state.
    pub fn toggle_mute(&self) {
        let next = !self.is_muted.get_untracked();
        self.is_muted.set(next);
        self.runtime.with_value(|rt| {
            if let Some(rt) = rt {
                rt.audio.set_muted(next);
            }
        });
    }

    /// Toggles shuffle order.
    pub fn toggle_shuffle(&self) {
        let next = !self.shuffle.get_untracked();
        self.shuffle.set(next);
        self.queue_state.update(|q| q.shuffle = next);
    }

    /// Cycles repeat mode: Off -> All -> One -> Off.
    pub fn cycle_repeat(&self) {
        let next = self.repeat.get_untracked().next_mode();
        self.repeat.set(next);
        self.queue_state.update(|q| q.repeat = next);
    }

    fn advance_track(&self, automatic: bool) {
        let mut next_track: Option<TrackSummary> = None;
        self.queue_state.update(|q| {
            q.shuffle = self.shuffle.get_untracked();
            q.repeat = self.repeat.get_untracked();
            next_track = q.advance_next(automatic).cloned();
        });
        if let Some(track) = next_track {
            self.load_and_play(track);
        } else {
            self.pause();
            self.seek_to_ms(0);
        }
    }

    /// Closes the visible YouTube IFrame panel and clears active video state.
    pub fn close_youtube(&self) {
        self.youtube_video_id.set(None);
        if self
            .current_track
            .get_untracked()
            .is_some_and(|t| t.playback_kind == PlaybackKind::YoutubeEmbed)
        {
            self.is_playing.set(false);
        }
    }

    fn load_and_play(&self, track: TrackSummary) {
        self.current_track.set(Some(track.clone()));
        self.position_ms.set(0);
        self.duration_ms.set(track.duration_ms.max(0));
        self.error_message.set(None);
        self.last_logged_track_id.set(None);
        self.update_media_metadata(&track);

        // Materialize external track metadata in the background so play history & FK links work.
        if track.provider != ProviderId::Local {
            let mat_track = track.clone();
            spawn_local(async move {
                let body = MaterializeTrackRequest { track: mat_track };
                if let Ok(req) = Request::post("/api/tracks/materialize").json(&body) {
                    let _ = req.send().await;
                }
            });
        }

        if track.playback_kind == PlaybackKind::YoutubeEmbed {
            self.pause();
            self.is_loading.set(false);
            let video_id = track
                .external_id
                .clone()
                .unwrap_or_else(|| track.id.trim_start_matches("youtube:").to_string());
            self.youtube_video_id.set(Some(video_id));
            self.is_playing.set(true);
            self.set_media_playback_state(MediaSessionPlaybackState::Playing);
            return;
        }

        // Switching back to a standard AudioStream closes any open YouTube panel.
        self.youtube_video_id.set(None);
        self.is_loading.set(true);

        let direct_url = if track.provider == ProviderId::Local {
            Some(format!("/api/tracks/{}/stream", track.id))
        } else {
            track.stream_url.clone().filter(|s| !s.is_empty())
        };

        if let Some(stream_url) = direct_url {
            self.runtime.with_value(|rt| {
                if let Some(rt) = rt {
                    rt.audio.set_src(&stream_url);
                    rt.audio.load();
                }
            });
            self.resume();
            return;
        }

        // Internet Archive & expiring streams resolve playback URL on demand from backend.
        let this = *self;
        let track_id = track.id.clone();
        spawn_local(async move {
            match Request::get(&format!("/api/tracks/{track_id}/playback"))
                .send()
                .await
            {
                Ok(resp) if resp.ok() => {
                    if let Ok(desc) = resp.json::<PlaybackDescriptor>().await {
                        match desc {
                            PlaybackDescriptor::AudioStream { url, .. } => {
                                this.runtime.with_value(|rt| {
                                    if let Some(rt) = rt {
                                        rt.audio.set_src(&url);
                                        rt.audio.load();
                                    }
                                });
                                this.resume();
                            }
                            PlaybackDescriptor::YoutubeEmbed { video_id, .. } => {
                                this.is_loading.set(false);
                                this.youtube_video_id.set(Some(video_id));
                                this.is_playing.set(true);
                            }
                        }
                    } else {
                        this.is_loading.set(false);
                        this.error_message.set(Some(
                            "Metadata aliran audio tidak dapat dibaca.".to_string(),
                        ));
                    }
                }
                _ => {
                    this.is_loading.set(false);
                    this.error_message.set(Some(
                        "Gagal memuat URL stream dari penyedia eksternal.".to_string(),
                    ));
                }
            }
        });
    }

    fn stop_playback(&self) {
        self.pause();
        self.youtube_video_id.set(None);
        self.current_track.set(None);
        self.position_ms.set(0);
        self.duration_ms.set(0);
        self.is_loading.set(false);
        self.set_media_playback_state(MediaSessionPlaybackState::None);
    }

    fn update_media_metadata(&self, track: &TrackSummary) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let session = window.navigator().media_session();
        let init = MediaMetadataInit::new();
        init.set_title(&track.title);
        init.set_artist(&track.artist_name);
        if let Some(album) = &track.album_title {
            init.set_album(album);
        }
        if let Ok(meta) = MediaMetadata::new_with_init(&init) {
            session.set_metadata(Some(&meta));
        }
    }

    fn set_media_playback_state(&self, state: MediaSessionPlaybackState) {
        if let Some(window) = web_sys::window() {
            window.navigator().media_session().set_playback_state(state);
        }
    }

    fn sync_media_position(&self) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let dur_s = self.duration_ms.get_untracked() as f64 / 1000.0;
        if dur_s <= 0.0 || !dur_s.is_finite() {
            return;
        }
        let pos_s = (self.position_ms.get_untracked() as f64 / 1000.0).clamp(0.0, dur_s);
        let state = MediaPositionState::new();
        state.set_duration(dur_s);
        state.set_position(pos_s);
        state.set_playback_rate(1.0);
        window
            .navigator()
            .media_session()
            .set_position_state_with_state(&state);
    }

    fn maybe_log_play_history(&self, pos_ms: i64) {
        if pos_ms < 2_000 {
            return;
        }
        let Some(track) = self.current_track.get_untracked() else {
            return;
        };
        if self.last_logged_track_id.get_untracked().as_deref() == Some(&track.id) {
            return;
        }
        self.last_logged_track_id.set(Some(track.id.clone()));
        let track_id = track.id;
        spawn_local(async move {
            let body = RecordPlayRequest { played_ms: pos_ms };
            if let Ok(req) = Request::post(&format!("/api/tracks/{track_id}/play")).json(&body) {
                let _ = req.send().await;
            }
        });
    }
}

impl Default for PlayerState {
    fn default() -> Self {
        Self::new()
    }
}

fn is_interactive_target(ev: &web_sys::KeyboardEvent) -> bool {
    let Some(target) = ev.target() else {
        return false;
    };
    let Ok(el) = target.dyn_into::<web_sys::Element>() else {
        return false;
    };
    let tag = el.tag_name().to_ascii_uppercase();
    matches!(
        tag.as_str(),
        "INPUT" | "TEXTAREA" | "SELECT" | "BUTTON" | "A"
    ) || el.has_attribute("contenteditable")
}
