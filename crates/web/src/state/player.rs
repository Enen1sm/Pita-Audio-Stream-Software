//! Global reactive player state boundary (expanded with HTMLAudioElement + Media Session in Phase 2).
use leptos::prelude::*;
use pita_shared::model::TrackSummary;

/// Repeat modes supported by the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(dead_code, reason = "Varian All dan One diaktifkan di Fase 2")]
pub enum RepeatMode {
    Off,
    All,
    One,
}

/// Global player state shared across all routes so playback persists during navigation.
#[derive(Debug, Clone, Copy)]
#[expect(
    dead_code,
    reason = "Sinyal shuffle, repeat, dan queue diaktifkan di Fase 2"
)]
pub struct PlayerState {
    pub current_track: RwSignal<Option<TrackSummary>>,
    pub is_playing: RwSignal<bool>,
    pub shuffle: RwSignal<bool>,
    pub repeat: RwSignal<RepeatMode>,
    pub position_ms: RwSignal<i64>,
    pub duration_ms: RwSignal<i64>,
    pub queue: RwSignal<Vec<TrackSummary>>,
}

impl PlayerState {
    pub fn new() -> Self {
        Self {
            current_track: RwSignal::new(None),
            is_playing: RwSignal::new(false),
            shuffle: RwSignal::new(false),
            repeat: RwSignal::new(RepeatMode::Off),
            position_ms: RwSignal::new(0),
            duration_ms: RwSignal::new(0),
            queue: RwSignal::new(Vec::new()),
        }
    }
}

impl Default for PlayerState {
    fn default() -> Self {
        Self::new()
    }
}
