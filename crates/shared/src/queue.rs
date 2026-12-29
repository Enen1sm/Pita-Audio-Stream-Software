//! Pure queue and playback-order state machine shared across client and unit tests.

use serde::{Deserialize, Serialize};

use crate::model::TrackSummary;

/// Repeat mode supported by Pita's player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RepeatMode {
    #[default]
    Off,
    All,
    One,
}

impl RepeatMode {
    /// Cycles through Off -> All -> One -> Off.
    pub fn next_mode(self) -> Self {
        match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        }
    }

    /// Human-readable Indonesian label for tooltips and screen readers.
    pub fn label_id(self) -> &'static str {
        match self {
            Self::Off => "Ulang mati",
            Self::All => "Ulang semua",
            Self::One => "Ulang satu lagu",
        }
    }
}

/// Outcome of requesting the previous track.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrevStep {
    RestartCurrent,
    SwitchTo(usize),
    NoChange,
}

/// Pure, deterministic queue engine managing track list, current index, shuffle, and repeat.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QueueState {
    pub items: Vec<TrackSummary>,
    pub current_index: Option<usize>,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    shuffle_step: usize,
}

impl QueueState {
    /// Replaces the active queue and starts at `start_index` if valid.
    pub fn set_tracks(
        &mut self,
        tracks: Vec<TrackSummary>,
        start_index: usize,
    ) -> Option<&TrackSummary> {
        self.items = tracks;
        if self.items.is_empty() {
            self.current_index = None;
            return None;
        }
        let bounded = start_index.min(self.items.len() - 1);
        self.current_index = Some(bounded);
        self.items.get(bounded)
    }

    /// Appends a track to the end of the queue. If nothing is active, selects it.
    pub fn enqueue(&mut self, track: TrackSummary) -> bool {
        self.items.push(track);
        if self.current_index.is_none() {
            self.current_index = Some(0);
            true
        } else {
            false
        }
    }

    /// Inserts a track right after the currently playing track (or at index 0 if empty).
    pub fn insert_next(&mut self, track: TrackSummary) -> bool {
        match self.current_index {
            Some(idx) if idx < self.items.len() => {
                self.items.insert(idx + 1, track);
                false
            }
            _ => self.enqueue(track),
        }
    }

    /// Jumps directly to a queue index.
    pub fn jump_to(&mut self, index: usize) -> Option<&TrackSummary> {
        if index < self.items.len() {
            self.current_index = Some(index);
            self.items.get(index)
        } else {
            None
        }
    }

    /// Removes the item at `index` while keeping `current_index` consistent.
    /// Returns `true` if the active track itself changed and playback must update.
    pub fn remove_at(&mut self, index: usize) -> bool {
        if index >= self.items.len() {
            return false;
        }
        self.items.remove(index);
        if self.items.is_empty() {
            self.current_index = None;
            return true;
        }
        match self.current_index {
            Some(cur) if index < cur => {
                self.current_index = Some(cur - 1);
                false
            }
            Some(cur) if index == cur => {
                let next_idx = if cur < self.items.len() {
                    cur
                } else {
                    self.items.len() - 1
                };
                self.current_index = Some(next_idx);
                true
            }
            _ => false,
        }
    }

    /// Clears every queued item except the currently playing track (if any).
    pub fn clear_upcoming(&mut self) {
        if let Some(cur) = self.current_index
            && let Some(active) = self.items.get(cur).cloned()
        {
            self.items = vec![active];
            self.current_index = Some(0);
            return;
        }
        self.items.clear();
        self.current_index = None;
    }

    /// Returns the currently selected track.
    pub fn current(&self) -> Option<&TrackSummary> {
        self.current_index.and_then(|idx| self.items.get(idx))
    }

    /// Advances to the next track.
    /// `automatic` is true when triggered by track `ended`, false when clicked by the user.
    pub fn advance_next(&mut self, automatic: bool) -> Option<&TrackSummary> {
        if self.items.is_empty() {
            self.current_index = None;
            return None;
        }

        let current = self.current_index.unwrap_or(0);
        if automatic && self.repeat == RepeatMode::One {
            self.current_index = Some(current);
            return self.items.get(current);
        }

        if self.shuffle && self.items.len() > 1 {
            self.shuffle_step = self.shuffle_step.wrapping_add(1);
            // Deterministic coprime step avoids repeating the current track immediately.
            let len = self.items.len();
            let offset = (self.shuffle_step * 7 + 1) % (len - 1) + 1;
            let next_idx = (current + offset) % len;
            self.current_index = Some(next_idx);
            return self.items.get(next_idx);
        }

        if current + 1 < self.items.len() {
            self.current_index = Some(current + 1);
            self.items.get(current + 1)
        } else if self.repeat == RepeatMode::All || (!automatic && self.repeat == RepeatMode::One) {
            self.current_index = Some(0);
            self.items.first()
        } else {
            None
        }
    }

    /// Handles previous-track navigation: restarts if > 3s into the track, else moves backward.
    pub fn step_prev(&mut self, position_ms: i64) -> PrevStep {
        if self.items.is_empty() {
            return PrevStep::NoChange;
        }
        if position_ms > 3_000 {
            return PrevStep::RestartCurrent;
        }
        let current = self.current_index.unwrap_or(0);
        if current > 0 {
            self.current_index = Some(current - 1);
            PrevStep::SwitchTo(current - 1)
        } else if self.repeat == RepeatMode::All {
            let last = self.items.len() - 1;
            self.current_index = Some(last);
            PrevStep::SwitchTo(last)
        } else {
            PrevStep::RestartCurrent
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{LicenseAttribution, SourceType};

    fn sample_track(id: &str) -> TrackSummary {
        TrackSummary {
            id: id.to_string(),
            title: format!("Lagu {id}"),
            artist_id: "art-1".to_string(),
            artist_name: "Artis Uji".to_string(),
            album_id: None,
            album_title: None,
            duration_ms: 8_000,
            license: LicenseAttribution {
                source_type: SourceType::CreativeCommons,
                license_name: "CC0 1.0".to_string(),
                license_url: Some("https://creativecommons.org/publicdomain/zero/1.0/".to_string()),
                attribution_text: "Uji CC0".to_string(),
            },
            provider: crate::model::ProviderId::Local,
            external_id: None,
            origin_url: None,
            artwork_url: None,
            playback_kind: crate::model::PlaybackKind::AudioStream,
            stream_url: Some(format!("/api/tracks/{id}/stream")),
            sources: Vec::new(),
        }
    }

    #[test]
    fn cycles_repeat_modes_and_advances() {
        assert_eq!(RepeatMode::Off.next_mode(), RepeatMode::All);
        assert_eq!(RepeatMode::All.next_mode(), RepeatMode::One);
        assert_eq!(RepeatMode::One.next_mode(), RepeatMode::Off);

        let mut q = QueueState::default();
        q.set_tracks(vec![sample_track("1"), sample_track("2")], 0);
        assert_eq!(q.advance_next(true).map(|t| t.id.as_str()), Some("2"));
        assert!(q.advance_next(true).is_none());

        q.repeat = RepeatMode::All;
        assert_eq!(q.advance_next(true).map(|t| t.id.as_str()), Some("1"));

        q.repeat = RepeatMode::One;
        assert_eq!(q.advance_next(true).map(|t| t.id.as_str()), Some("1"));
        assert_eq!(q.advance_next(false).map(|t| t.id.as_str()), Some("2"));
    }

    #[test]
    fn shuffle_never_picks_same_track_when_multiple_exist() {
        let mut q = QueueState {
            shuffle: true,
            ..Default::default()
        };
        q.set_tracks(
            vec![sample_track("1"), sample_track("2"), sample_track("3")],
            0,
        );
        for _ in 0..6 {
            let prev = q.current_index.unwrap();
            let _ = q.advance_next(true);
            assert_ne!(q.current_index.unwrap(), prev);
        }
    }

    #[test]
    fn prev_restarts_after_three_seconds_and_removes_safely() {
        let mut q = QueueState::default();
        q.set_tracks(
            vec![sample_track("1"), sample_track("2"), sample_track("3")],
            1,
        );
        assert_eq!(q.step_prev(4_500), PrevStep::RestartCurrent);
        assert_eq!(q.step_prev(1_200), PrevStep::SwitchTo(0));
        assert!(!q.remove_at(2));
        assert_eq!(q.current_index, Some(0));
        assert!(q.remove_at(0));
        assert_eq!(q.current().map(|t| t.id.as_str()), Some("2"));
    }
}
