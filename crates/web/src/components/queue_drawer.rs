//! Accessible queue drawer displaying now-playing license attribution, mode controls, and upcoming tracks.
use leptos::html;
use leptos::prelude::*;
use pita_shared::queue::RepeatMode;
use pita_shared::validation::format_duration_mmss;

use crate::components::icons::{
    CloseIcon, PauseIcon, PlayIcon, RepeatIcon, RepeatOneIcon, ShuffleIcon, TrashIcon, VolumeIcon,
    VolumeMuteIcon,
};
use crate::state::player::PlayerState;

#[component]
pub fn QueueDrawer() -> impl IntoView {
    let player = expect_context::<PlayerState>();
    let close_btn_ref: NodeRef<html::Button> = NodeRef::new();

    Effect::new(move || {
        if player.queue_open.get()
            && let Some(btn) = close_btn_ref.get()
        {
            let _ = btn.focus();
        }
    });

    view! {
        {move || player.queue_open.get().then(|| {
            let active_track = player.current_track.get();
            let q_state = player.queue_state.get();
            let active_idx = q_state.current_index;
            let items = q_state.items.clone();

            view! {
                <div class="drawer-backdrop" on:click=move |_| player.close_queue()></div>
                <aside
                    id="queue-drawer"
                    class="queue-drawer"
                    role="dialog"
                    aria-modal="false"
                    aria-labelledby="queue-drawer-title"
                >
                    <div class="queue-drawer__header">
                        <div>
                            <h2 id="queue-drawer-title" class="queue-drawer__title">"Antrean Putar"</h2>
                            <p class="queue-drawer__count tabular-nums">
                                {format!("{} lagu dalam antrean", items.len())}
                            </p>
                        </div>
                        <button
                            node_ref=close_btn_ref
                            type="button"
                            class="btn btn--ghost btn--icon"
                            aria-label="Tutup antrean putar"
                            on:click=move |_| player.close_queue()
                        >
                            <CloseIcon />
                        </button>
                    </div>

                    {active_track.map(|track| {
                        let license_url = track.license.license_url.clone();
                        view! {
                            <div class="queue-now-playing">
                                <p class="queue-section-label">"Sedang diputar"</p>
                                <p class="queue-active-title">{track.title}</p>
                                <p class="queue-active-artist">{track.artist_name}</p>
                                <div class="queue-license-box">
                                    <span class="license-pill">{track.license.license_name}</span>
                                    <p class="queue-license-text">{track.license.attribution_text}</p>
                                    {license_url.map(|url| view! {
                                        <a
                                            class="queue-license-link"
                                            href=url
                                            target="_blank"
                                            rel="noopener noreferrer"
                                        >
                                            "Lihat lisensi"
                                        </a>
                                    })}
                                </div>
                            </div>
                        }
                    })}

                    <div class="queue-drawer__toolbar">
                        <div class="queue-drawer__modes">
                            <button
                                type="button"
                                class=move || if player.shuffle.get() { "btn btn--secondary btn--sm is-active" } else { "btn btn--secondary btn--sm" }
                                aria-pressed=move || if player.shuffle.get() { "true" } else { "false" }
                                on:click=move |_| player.toggle_shuffle()
                            >
                                <ShuffleIcon />
                                <span>"Acak"</span>
                            </button>
                            <button
                                type="button"
                                class=move || if player.repeat.get() != RepeatMode::Off { "btn btn--secondary btn--sm is-active" } else { "btn btn--secondary btn--sm" }
                                on:click=move |_| player.cycle_repeat()
                            >
                                {move || if player.repeat.get() == RepeatMode::One {
                                    view! { <RepeatOneIcon /> }.into_any()
                                } else {
                                    view! { <RepeatIcon /> }.into_any()
                                }}
                                <span>{move || player.repeat.get().label_id()}</span>
                            </button>
                            <button
                                type="button"
                                class=move || if player.is_muted.get() { "btn btn--secondary btn--sm queue-mute-mobile is-active" } else { "btn btn--secondary btn--sm queue-mute-mobile" }
                                aria-pressed=move || if player.is_muted.get() { "true" } else { "false" }
                                on:click=move |_| player.toggle_mute()
                            >
                                {move || if player.is_muted.get() {
                                    view! { <VolumeMuteIcon /> }.into_any()
                                } else {
                                    view! { <VolumeIcon /> }.into_any()
                                }}
                                <span>{move || if player.is_muted.get() { "Bisukan: Ya" } else { "Suara" }}</span>
                            </button>
                        </div>
                        <button
                            type="button"
                            class="btn btn--secondary btn--sm"
                            disabled=items.len() <= 1
                            on:click=move |_| player.clear_upcoming()
                        >
                            "Kosongkan berikutnya"
                        </button>
                    </div>

                    {if items.is_empty() {
                        view! {
                            <div class="state-panel">
                                <p class="state-panel__desc">
                                    "Antrean putar masih kosong. Pilih lagu dari arsip untuk mulai mendengarkan."
                                </p>
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <ol class="queue-list">
                                {items.into_iter().enumerate().map(|(idx, item)| {
                                    let is_current = active_idx == Some(idx);
                                    let dur = format_duration_mmss(item.duration_ms);
                                    let jump_label = format!("Putar {} dari antrean", item.title);
                                    let remove_label = format!("Hapus {} dari antrean", item.title);
                                    view! {
                                        <li class=if is_current { "queue-row queue-row--active" } else { "queue-row" }>
                                            <button
                                                type="button"
                                                class="queue-row__select"
                                                aria-label=jump_label
                                                aria-current=if is_current { Some("true") } else { None }
                                                on:click=move |_| player.play_queue_index(idx)
                                            >
                                                <span class="queue-row__icon">
                                                    {if is_current {
                                                        if player.is_playing.get() {
                                                            view! { <PauseIcon /> }.into_any()
                                                        } else {
                                                            view! { <PlayIcon /> }.into_any()
                                                        }
                                                    } else {
                                                        view! {
                                                            <span class="tabular-nums queue-row__num">{format!("{:02}", idx + 1)}</span>
                                                        }.into_any()
                                                    }}
                                                </span>
                                                <span class="queue-row__text">
                                                    <span class="queue-row__title">{item.title}</span>
                                                    <span class="queue-row__sub">{item.artist_name}</span>
                                                </span>
                                                <span class="tabular-nums queue-row__dur">{dur}</span>
                                            </button>
                                            <button
                                                type="button"
                                                class="btn btn--ghost btn--icon"
                                                aria-label=remove_label
                                                on:click=move |_| player.remove_from_queue(idx)
                                            >
                                                <TrashIcon />
                                            </button>
                                        </li>
                                    }
                                }).collect_view()}
                            </ol>
                        }.into_any()
                    }}

                    <dl class="queue-shortcuts">
                        <div class="queue-shortcuts__row">
                            <dt><kbd>"Spasi"</kbd></dt>
                            <dd>"Putar / jeda"</dd>
                        </div>
                        <div class="queue-shortcuts__row">
                            <dt><kbd>"←"</kbd><span>" / "</span><kbd>"→"</kbd></dt>
                            <dd>"Mundur / maju 5 detik"</dd>
                        </div>
                        <div class="queue-shortcuts__row">
                            <dt><kbd>"M"</kbd></dt>
                            <dd>"Bisukan suara"</dd>
                        </div>
                        <div class="queue-shortcuts__row">
                            <dt><kbd>"Esc"</kbd></dt>
                            <dd>"Tutup antrean"</dd>
                        </div>
                    </dl>
                </aside>
            }
        })}
    }
}
