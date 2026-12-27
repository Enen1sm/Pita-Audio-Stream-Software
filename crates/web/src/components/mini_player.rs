//! Persistent mini player dock anchored above mobile bottom nav and at bottom on desktop.
use leptos::prelude::*;
use pita_shared::validation::format_duration_mmss;

use crate::components::icons::{NextIcon, PauseIcon, PlayIcon, PrevIcon, QueueIcon, TapeSpoolIcon};
use crate::state::player::PlayerState;

#[component]
pub fn MiniPlayerDock() -> impl IntoView {
    let player = expect_context::<PlayerState>();

    let has_track = move || player.current_track.get().is_some();
    let progress_pct = move || {
        let dur = player.duration_ms.get();
        if dur <= 0 {
            "0%".to_string()
        } else {
            let pct =
                ((player.position_ms.get().max(0) as f64 / dur as f64) * 100.0).clamp(0.0, 100.0);
            format!("{pct:.2}%")
        }
    };
    let toggle_play = move |_| {
        if player.current_track.get_untracked().is_some() {
            player.is_playing.update(|p| *p = !*p);
        }
    };

    view! {
        <aside class="player-dock" aria-label="Pemutar audio mini">
            <div class="player-progress-track" aria-hidden="true">
                <div class="player-progress-fill" style:width=progress_pct></div>
            </div>
            <div class="player-inner">
                <div class="player-track-info">
                    <div class="player-cover">
                        <TapeSpoolIcon />
                    </div>
                    <div class="player-meta">
                        <p class="player-title">
                            {move || {
                                player
                                    .current_track
                                    .get()
                                    .map(|t| t.title)
                                    .unwrap_or_else(|| "Belum ada pita diputar".to_string())
                            }}
                        </p>
                        <p class="player-artist">
                            {move || {
                                player
                                    .current_track
                                    .get()
                                    .map(|t| format!("{} ({})", t.artist_name, t.license.license_name))
                                    .unwrap_or_else(|| "Pilih rekaman untuk memutar".to_string())
                            }}
                        </p>
                    </div>
                </div>

                <div class="player-controls" role="group" aria-label="Kontrol pemutaran">
                    <button
                        type="button"
                        class="btn btn--ghost btn--icon"
                        disabled=move || !has_track()
                        aria-label="Lagu sebelumnya"
                        title="Lagu sebelumnya"
                    >
                        <PrevIcon />
                    </button>
                    <button
                        type="button"
                        class="btn btn--primary btn--icon"
                        disabled=move || !has_track()
                        on:click=toggle_play
                        aria-label=move || if player.is_playing.get() { "Jeda pemutaran" } else { "Putar lagu" }
                        title=move || if player.is_playing.get() { "Jeda" } else { "Putar" }
                    >
                        {move || if player.is_playing.get() { view! { <PauseIcon /> }.into_any() } else { view! { <PlayIcon /> }.into_any() }}
                    </button>
                    <button
                        type="button"
                        class="btn btn--ghost btn--icon"
                        disabled=move || !has_track()
                        aria-label="Lagu berikutnya"
                        title="Lagu berikutnya"
                    >
                        <NextIcon />
                    </button>
                </div>

                <div class="player-secondary-controls">
                    <span class="tabular-nums track-sub player-time-desktop">
                        {move || {
                            let pos = format_duration_mmss(player.position_ms.get());
                            let dur = format_duration_mmss(player.duration_ms.get());
                            format!("{pos} / {dur}")
                        }}
                    </span>
                    <button
                        type="button"
                        class="btn btn--ghost btn--icon"
                        disabled=move || !has_track()
                        aria-label="Buka antrean putar"
                        title="Antrean putar"
                    >
                        <QueueIcon />
                    </button>
                </div>
            </div>
        </aside>
    }
}
