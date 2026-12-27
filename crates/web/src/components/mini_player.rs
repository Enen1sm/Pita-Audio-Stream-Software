//! Persistent mini player dock with accessible seek bar, mode indicators, volume, and queue toggle.
use leptos::prelude::*;
use pita_shared::queue::RepeatMode;
use pita_shared::validation::format_duration_mmss;

use crate::components::icons::{
    CloseIcon, NextIcon, PauseIcon, PlayIcon, PrevIcon, QueueIcon, RepeatIcon, RepeatOneIcon,
    ShuffleIcon, TapeSpoolIcon, VolumeIcon, VolumeMuteIcon,
};
use crate::state::player::PlayerState;

#[component]
pub fn MiniPlayerDock() -> impl IntoView {
    let player = expect_context::<PlayerState>();

    let has_track = move || player.current_track.get().is_some();
    let seek_disabled = move || !has_track() || player.duration_ms.get() <= 0;
    let seek_step = move || {
        if player.duration_ms.get() > 0 {
            "250"
        } else {
            "1"
        }
    };
    let queue_len = move || player.queue_state.get().items.len();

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

    let on_seek_input = move |ev: web_sys::Event| {
        if let Ok(val) = event_target_value(&ev).parse::<i64>() {
            player.is_seeking.set(true);
            player.position_ms.set(val);
        }
    };

    let on_seek_change = move |ev: web_sys::Event| {
        player.is_seeking.set(false);
        if let Ok(val) = event_target_value(&ev).parse::<i64>() {
            player.seek_to_ms(val);
        }
    };

    let on_seek_keyup = move |ev: web_sys::KeyboardEvent| {
        if matches!(
            ev.key().as_str(),
            "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" | "Home" | "End"
        ) {
            player.is_seeking.set(false);
            player.seek_to_ms(player.position_ms.get_untracked());
        }
    };

    let on_volume_input = move |ev: web_sys::Event| {
        if let Ok(val) = event_target_value(&ev).parse::<f64>() {
            player.set_volume(val);
        }
    };

    view! {
        <aside class="player-dock" aria-label="Pemutar audio">
            {move || player.error_message.get().map(|err| view! {
                <div class="player-notice-bar player-notice-bar--error" role="alert">
                    <span class="player-notice-bar__text">{err}</span>
                    <div class="player-notice-bar__actions">
                        <button
                            type="button"
                            class="btn btn--secondary btn--xs"
                            on:click=move |_| player.retry_current()
                        >
                            "Coba lagi"
                        </button>
                        <button
                            type="button"
                            class="btn btn--ghost btn--icon-sm"
                            aria-label="Tutup pesan error pemutar"
                            on:click=move |_| player.error_message.set(None)
                        >
                            <CloseIcon />
                        </button>
                    </div>
                </div>
            })}

            {move || player.status_notice.get().map(|msg| view! {
                <div class="player-notice-bar" role="status" aria-live="polite">
                    <span class="player-notice-bar__text">{msg}</span>
                    <div class="player-notice-bar__actions">
                        {move || player.undo_queue_snapshot.get().is_some().then(|| view! {
                            <button
                                type="button"
                                class="btn btn--secondary btn--xs"
                                on:click=move |_| player.undo_clear_upcoming()
                            >
                                "Urungkan"
                            </button>
                        })}
                        <button
                            type="button"
                            class="btn btn--ghost btn--icon-sm"
                            aria-label="Tutup pemberitahuan"
                            on:click=move |_| {
                                player.status_notice.set(None);
                                player.undo_queue_snapshot.set(None);
                            }
                        >
                            <CloseIcon />
                        </button>
                    </div>
                </div>
            })}

            <div class="player-seek-row">
                <label class="sr-only" for="player-seek-slider">"Posisi pemutaran lagu"</label>
                <input
                    id="player-seek-slider"
                    class="seek-slider"
                    type="range"
                    min="0"
                    max=move || player.duration_ms.get().max(1).to_string()
                    step=seek_step
                    disabled=seek_disabled
                    prop:value=move || player.position_ms.get().to_string()
                    style:--seek-pct=progress_pct
                    aria-valuetext=move || format!(
                        "{} dari {}",
                        format_duration_mmss(player.position_ms.get()),
                        format_duration_mmss(player.duration_ms.get())
                    )
                    on:input=on_seek_input
                    on:change=on_seek_change
                    on:keyup=on_seek_keyup
                    on:blur=move |_| player.is_seeking.set(false)
                />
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
                                    .map(|t| format!("{} — {}", t.artist_name, t.license.license_name))
                                    .unwrap_or_else(|| "Pilih rekaman untuk memutar".to_string())
                            }}
                        </p>
                        <p class="player-time-mobile tabular-nums">
                            {move || {
                                let pos = format_duration_mmss(player.position_ms.get());
                                let dur = format_duration_mmss(player.duration_ms.get());
                                format!("{pos} / {dur}")
                            }}
                        </p>
                    </div>
                </div>

                <div class="player-controls" role="group" aria-label="Kontrol pemutaran">
                    <button
                        type="button"
                        class=move || if player.shuffle.get() { "btn btn--ghost btn--icon player-mode-btn is-active" } else { "btn btn--ghost btn--icon player-mode-btn" }
                        aria-pressed=move || if player.shuffle.get() { "true" } else { "false" }
                        aria-label="Acak antrean"
                        title="Acak antrean"
                        on:click=move |_| player.toggle_shuffle()
                    >
                        <ShuffleIcon />
                    </button>
                    <button
                        type="button"
                        class="btn btn--ghost btn--icon"
                        disabled=move || !has_track()
                        aria-label="Lagu sebelumnya"
                        title="Lagu sebelumnya"
                        on:click=move |_| player.prev()
                    >
                        <PrevIcon />
                    </button>
                    <button
                        type="button"
                        class="btn btn--primary btn--icon"
                        disabled=move || !has_track()
                        aria-busy=move || if player.is_loading.get() { "true" } else { "false" }
                        on:click=move |_| player.toggle_play()
                        aria-label=move || {
                            if player.is_loading.get() {
                                "Memuat audio"
                            } else if player.is_playing.get() {
                                "Jeda pemutaran"
                            } else {
                                "Putar lagu"
                            }
                        }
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
                        on:click=move |_| player.next()
                    >
                        <NextIcon />
                    </button>
                    <button
                        type="button"
                        class=move || if player.repeat.get() != RepeatMode::Off { "btn btn--ghost btn--icon player-mode-btn is-active" } else { "btn btn--ghost btn--icon player-mode-btn" }
                        aria-label=move || player.repeat.get().label_id()
                        title=move || player.repeat.get().label_id()
                        on:click=move |_| player.cycle_repeat()
                    >
                        {move || if player.repeat.get() == RepeatMode::One {
                            view! { <RepeatOneIcon /> }.into_any()
                        } else {
                            view! { <RepeatIcon /> }.into_any()
                        }}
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
                    <div class="volume-control">
                        <button
                            type="button"
                            class="btn btn--ghost btn--icon"
                            aria-pressed=move || if player.is_muted.get() { "true" } else { "false" }
                            aria-label=move || if player.is_muted.get() { "Aktifkan suara" } else { "Bisukan suara" }
                            title=move || if player.is_muted.get() { "Aktifkan suara" } else { "Bisukan" }
                            on:click=move |_| player.toggle_mute()
                        >
                            {move || if player.is_muted.get() || player.volume.get() == 0.0 {
                                view! { <VolumeMuteIcon /> }.into_any()
                            } else {
                                view! { <VolumeIcon /> }.into_any()
                            }}
                        </button>
                        <label class="sr-only" for="player-volume-slider">"Volume suara"</label>
                        <input
                            id="player-volume-slider"
                            class="volume-slider"
                            type="range"
                            min="0"
                            max="1"
                            step="0.02"
                            prop:value=move || if player.is_muted.get() { "0".to_string() } else { format!("{:.2}", player.volume.get()) }
                            aria-valuetext=move || {
                                if player.is_muted.get() {
                                    "Dibisukan".to_string()
                                } else {
                                    format!("{}%", (player.volume.get() * 100.0).round() as u32)
                                }
                            }
                            on:input=on_volume_input
                        />
                    </div>
                    <button
                        node_ref=player.queue_toggle_ref
                        type="button"
                        class=move || if player.queue_open.get() { "btn btn--ghost btn--icon queue-toggle-btn is-active" } else { "btn btn--ghost btn--icon queue-toggle-btn" }
                        aria-expanded=move || if player.queue_open.get() { "true" } else { "false" }
                        aria-controls="queue-drawer"
                        aria-label=move || {
                            if player.queue_open.get() {
                                "Tutup antrean putar".to_string()
                            } else {
                                format!("Buka antrean putar ({} lagu)", queue_len())
                            }
                        }
                        title="Antrean putar"
                        on:click=move |_| {
                            if player.queue_open.get_untracked() {
                                player.close_queue();
                            } else {
                                player.queue_open.set(true);
                            }
                        }
                    >
                        <QueueIcon />
                        {move || {
                            let count = queue_len();
                            (count > 0).then(|| view! {
                                <span class="queue-badge tabular-nums" aria-hidden="true">{count}</span>
                            })
                        }}
                    </button>
                </div>
            </div>
        </aside>
    }
}
