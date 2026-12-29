//! Shared track list component used across Home, Search, Album, Artist, and Favorites views.
use leptos::prelude::*;
use leptos_router::components::A;
use pita_shared::model::{ProviderId, TrackSummary};
use pita_shared::validation::format_duration_mmss;

use crate::components::icons::{FolderPlusIcon, HeartIcon, PauseIcon, PlayIcon, PlusIcon};
use crate::state::library::LibraryState;
use crate::state::player::PlayerState;

#[component]
pub fn TrackList(
    tracks: Vec<TrackSummary>,
    #[prop(default = true)] show_album_link: bool,
) -> impl IntoView {
    let player = expect_context::<PlayerState>();
    let library = expect_context::<LibraryState>();
    let all_tracks = tracks.clone();

    view! {
        <ol class="track-table">
            {tracks.into_iter().enumerate().map(|(idx, track)| {
                let dur = format_duration_mmss(track.duration_ms);
                let track_id = track.id.clone();
                let fav_track_id = track.id.clone();
                let title_for_play = track.title.clone();
                let title_for_label = track.title.clone();
                let queue_snapshot = all_tracks.clone();
                let queue_snapshot_title = all_tracks.clone();
                let track_for_enqueue = track.clone();
                let track_for_fav = track.clone();
                let track_for_pl = track.clone();
                let artist_href = format!("/artis/{}", track.artist_id);
                let album_link = if show_album_link {
                    track
                        .album_id
                        .as_ref()
                        .zip(track.album_title.as_ref())
                        .map(|(aid, atitle)| (format!("/album/{aid}"), atitle.clone()))
                } else {
                    None
                };

                let queue_label = format!("Tambah {} ke antrean", track.title);
                let fav_title = track.title.clone();
                let pl_label = format!("Simpan {} ke playlist", track.title);
                let is_this_track = Memo::new(move |_| {
                    player
                        .current_track
                        .get()
                        .is_some_and(|t| t.id == track_id)
                });
                let is_fav = Memo::new(move |_| library.is_favorite(&fav_track_id));

                let provider_label = track.provider.display_label();
                let provider_class = format!("source-badge source-badge--{}", track.provider.as_str());
                let is_external = track.provider != ProviderId::Local;
                let extra_sources_count = track.sources.len().saturating_sub(1);
                let origin_link = track
                    .origin_url
                    .clone()
                    .filter(|u| u.starts_with("http://") || u.starts_with("https://"));
                let artist_node = if is_external {
                    view! { <span class="track-sub">{track.artist_name}</span> }.into_any()
                } else {
                    view! { <A href=artist_href attr:class="track-sub track-link">{track.artist_name}</A> }.into_any()
                };

                view! {
                    <li class=move || if is_this_track.get() { "track-row track-row--active" } else { "track-row" }>
                        <button
                            type="button"
                            class="track-play-btn"
                            aria-pressed=move || if is_this_track.get() && player.is_playing.get() { "true" } else { "false" }
                            aria-label=move || {
                                if is_this_track.get() && player.is_playing.get() {
                                    format!("Jeda {title_for_label}")
                                } else {
                                    format!("Putar {title_for_label}")
                                }
                            }
                            on:click=move |_| {
                                if is_this_track.get_untracked() {
                                    player.toggle_play();
                                } else {
                                    player.play_queue(queue_snapshot.clone(), idx);
                                }
                            }
                        >
                            {move || if is_this_track.get() && player.is_playing.get() {
                                view! { <PauseIcon /> }.into_any()
                            } else {
                                view! { <PlayIcon /> }.into_any()
                            }}
                        </button>

                        <div class="track-main">
                            <button
                                type="button"
                                class="track-title-btn"
                                tabindex="-1"
                                on:click=move |_| {
                                    if is_this_track.get_untracked() {
                                        player.toggle_play();
                                    } else {
                                        player.play_queue(queue_snapshot_title.clone(), idx);
                                    }
                                }
                            >
                                {title_for_play}
                            </button>
                            <div class="track-sub-row">
                                {artist_node}
                                {album_link.map(|(href, atitle)| view! {
                                    <A href=href attr:class="track-sub track-link">{atitle}</A>
                                })}
                                <span class=provider_class>{provider_label}</span>
                                <span class="license-pill" title=track.license.attribution_text.clone()>
                                    {track.license.license_name}
                                </span>
                                {(extra_sources_count > 0).then(|| view! {
                                    <span class="license-pill" title="Tersedia dari lebih dari satu sumber">
                                        {format!("+{extra_sources_count} sumber")}
                                    </span>
                                })}
                                {origin_link.map(|href| view! {
                                    <a
                                        href=href
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="track-sub track-link"
                                    >
                                        "Sumber asli"
                                    </a>
                                })}
                            </div>
                        </div>

                        <div class="track-actions">
                            <button
                                type="button"
                                class=move || if is_fav.get() { "btn btn--ghost btn--icon is-active" } else { "btn btn--ghost btn--icon" }
                                aria-pressed=move || if is_fav.get() { "true" } else { "false" }
                                aria-label=move || if is_fav.get() { format!("Hapus {fav_title} dari favorit") } else { format!("Tandai {fav_title} sebagai favorit") }
                                title=move || if is_fav.get() { "Hapus dari favorit" } else { "Favoritkan" }
                                on:click=move |_| library.toggle_favorite(track_for_fav.clone(), player)
                            >
                                {move || if is_fav.get() {
                                    view! { <HeartIcon filled=true /> }.into_any()
                                } else {
                                    view! { <HeartIcon filled=false /> }.into_any()
                                }}
                            </button>
                            <button
                                type="button"
                                class="btn btn--ghost btn--icon"
                                aria-label=pl_label
                                title="Simpan ke playlist"
                                on:click=move |_| library.open_picker(track_for_pl.clone(), player)
                            >
                                <FolderPlusIcon />
                            </button>
                            <button
                                type="button"
                                class="btn btn--ghost btn--icon"
                                aria-label=queue_label
                                title="Tambah ke antrean"
                                on:click=move |_| player.enqueue(track_for_enqueue.clone())
                            >
                                <PlusIcon />
                            </button>
                            <span class="tabular-nums track-sub track-duration">{dur}</span>
                        </div>
                    </li>
                }
            }).collect_view()}
        </ol>
    }
}
