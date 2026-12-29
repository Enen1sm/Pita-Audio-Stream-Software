//! Drawer to save any track into an existing or newly created playlist with Escape & focus handling.
use leptos::html;
use leptos::prelude::*;
use leptos_router::components::A;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::components::icons::{CloseIcon, PlusIcon};
use crate::state::auth::AuthState;
use crate::state::library::LibraryState;
use crate::state::player::PlayerState;

#[component]
pub fn PlaylistPickerDrawer() -> impl IntoView {
    let auth = expect_context::<AuthState>();
    let library = expect_context::<LibraryState>();
    let player = expect_context::<PlayerState>();
    let new_title = RwSignal::new(String::new());
    let close_btn_ref: NodeRef<html::Button> = NodeRef::new();

    Effect::new(move || {
        if library.picker_track.get().is_some()
            && let Some(btn) = close_btn_ref.get()
        {
            let _ = btn.focus();
        }
    });

    if let Some(window) = web_sys::window() {
        let cb = Closure::wrap(Box::new(move |ev: web_sys::KeyboardEvent| {
            if ev.key() == "Escape" && library.picker_track.get_untracked().is_some() {
                ev.prevent_default();
                library.close_picker();
            }
        }) as Box<dyn FnMut(web_sys::KeyboardEvent)>);
        let target: &web_sys::EventTarget = window.as_ref();
        let _ = target.add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    let clear_input = Callback::new(move |_: ()| {
        new_title.set(String::new());
    });

    view! {
        {move || library.picker_track.get().map(|track| {
            let playlists = library.playlists.get();
            let track_for_new = track.clone();

            let on_create = move |ev: web_sys::SubmitEvent| {
                ev.prevent_default();
                let title = new_title.get_untracked();
                library.create_playlist_and_add_track(
                    title,
                    track_for_new.clone(),
                    player,
                    clear_input,
                );
            };

            view! {
                <div class="drawer-backdrop" on:click=move |_| library.close_picker()></div>
                <aside
                    class="queue-drawer"
                    role="dialog"
                    aria-modal="true"
                    aria-labelledby="playlist-picker-title"
                >
                    <div class="queue-drawer__header">
                        <div>
                            <h2 id="playlist-picker-title" class="queue-drawer__title">"Simpan ke Playlist"</h2>
                            <p class="queue-drawer__count">{format!("{} — {}", track.title, track.artist_name)}</p>
                        </div>
                        <button
                            node_ref=close_btn_ref
                            type="button"
                            class="btn btn--ghost btn--icon"
                            aria-label="Tutup pemilih playlist"
                            on:click=move |_| library.close_picker()
                        >
                            <CloseIcon />
                        </button>
                    </div>

                    {if auth.user.get().is_none() {
                        view! {
                            <div class="state-panel">
                                <h3 class="state-panel__title">"Masuk untuk menyimpan playlist"</h3>
                                <p class="state-panel__desc">
                                    "Playlist tersimpan khusus pada akun Pita Anda."
                                </p>
                                <div class="state-panel__actions">
                                    <A
                                        href="/masuk"
                                        attr:class="btn btn--primary"
                                        on:click=move |_| library.close_picker()
                                    >
                                        "Masuk atau Daftar Akun"
                                    </A>
                                </div>
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <>
                                <form class="form-stack" on:submit=on_create>
                                    <div class="field-group">
                                        <label class="field-label" for="quick-new-playlist">"Buat playlist baru"</label>
                                        <div class="inline-action-row">
                                            <input
                                                id="quick-new-playlist"
                                                class="text-input"
                                                type="text"
                                                maxlength="120"
                                                required
                                                disabled=move || library.picker_busy.get()
                                                placeholder="Nama playlist baru…"
                                                prop:value=move || new_title.get()
                                                on:input=move |ev| new_title.set(event_target_value(&ev))
                                            />
                                            <button
                                                type="submit"
                                                class="btn btn--primary"
                                                disabled=move || library.picker_busy.get()
                                            >
                                                <PlusIcon />
                                                <span>{move || if library.picker_busy.get() { "Menyimpan…" } else { "Buat" }}</span>
                                            </button>
                                        </div>
                                    </div>
                                    {move || library.picker_error.get().map(|err| view! {
                                        <p class="form-error" role="alert">{err}</p>
                                    })}
                                </form>

                                <div class="queue-drawer__toolbar">
                                    <span class="queue-section-label">"Pilih playlist yang ada"</span>
                                </div>

                                {if playlists.is_empty() {
                                    view! {
                                        <div class="state-panel">
                                            <p class="state-panel__desc">
                                                "Belum ada playlist. Gunakan formulir di atas untuk membuat playlist pertama Anda."
                                            </p>
                                        </div>
                                    }.into_any()
                                } else {
                                    view! {
                                        <ul class="queue-list">
                                            {playlists.into_iter().map(|pl| {
                                                let pid = pl.id.clone();
                                                let ptitle = pl.title.clone();
                                                let ptitle_label = pl.title.clone();
                                                let t = track.clone();
                                                view! {
                                                    <li class="queue-row">
                                                        <button
                                                            type="button"
                                                            class="queue-row__select queue-row__select--two"
                                                            disabled=move || library.picker_busy.get()
                                                            on:click=move |_| library.add_track_to_playlist(pid.clone(), ptitle.clone(), t.clone(), player)
                                                        >
                                                            <span class="queue-row__text">
                                                                <span class="queue-row__title">{ptitle_label}</span>
                                                                <span class="queue-row__sub tabular-nums">{format!("{} lagu", pl.track_count)}</span>
                                                            </span>
                                                            <span class="btn btn--secondary btn--xs">"Tambah"</span>
                                                        </button>
                                                    </li>
                                                }
                                            }).collect_view()}
                                        </ul>
                                    }.into_any()
                                }}
                            </>
                        }.into_any()
                    }}
                </aside>
            }
        })}
    }
}
