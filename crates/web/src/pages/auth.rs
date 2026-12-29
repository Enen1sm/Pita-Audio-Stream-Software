//! Authentication page supporting Sign In, Account Registration, and Session Sign-Out.
use gloo_net::http::Request;
use leptos::html;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;
use pita_shared::model::{ApiErrorResponse, AuthResponse, LoginRequest, RegisterRequest};
use pita_shared::validation::{
    validate_display_name, validate_email, validate_password, validate_username,
};
use wasm_bindgen_futures::spawn_local;

use crate::state::auth::AuthState;
use crate::state::library::LibraryState;
use crate::state::player::PlayerState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AuthMode {
    Masuk,
    Daftar,
}

impl AuthMode {
    const ALL: [Self; 2] = [Self::Masuk, Self::Daftar];

    fn id(self) -> &'static str {
        match self {
            Self::Masuk => "auth-tab-masuk",
            Self::Daftar => "auth-tab-daftar",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Masuk => "Masuk",
            Self::Daftar => "Daftar Akun",
        }
    }
}

#[component]
pub fn AuthPage() -> impl IntoView {
    let auth = expect_context::<AuthState>();
    let library = expect_context::<LibraryState>();
    let player = expect_context::<PlayerState>();
    let navigate = use_navigate();

    let mode = RwSignal::new(AuthMode::Masuk);
    let identifier = RwSignal::new(String::new());
    let username = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let display_name = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let error_msg = RwSignal::new(Option::<String>::None);
    let busy = RwSignal::new(false);

    let tab_refs: [NodeRef<html::Button>; 2] = [NodeRef::new(), NodeRef::new()];

    let on_tab_keydown = move |ev: web_sys::KeyboardEvent| {
        let key = ev.key();
        let current = mode.get_untracked();
        let idx = AuthMode::ALL
            .iter()
            .position(|t| *t == current)
            .unwrap_or(0);
        let next = match key.as_str() {
            "ArrowRight" => Some((idx + 1) % AuthMode::ALL.len()),
            "ArrowLeft" => Some((idx + AuthMode::ALL.len() - 1) % AuthMode::ALL.len()),
            "Home" => Some(0),
            "End" => Some(AuthMode::ALL.len() - 1),
            _ => None,
        };
        if let Some(target_idx) = next {
            ev.prevent_default();
            mode.set(AuthMode::ALL[target_idx]);
            error_msg.set(None);
            if let Some(btn) = tab_refs[target_idx].get_untracked() {
                let _ = btn.focus();
            }
        }
    };

    let nav_on_submit = navigate.clone();
    let on_submit = Callback::new(move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        if busy.get_untracked() {
            return;
        }
        error_msg.set(None);

        let current_mode = mode.get_untracked();
        let nav = nav_on_submit.clone();

        match current_mode {
            AuthMode::Masuk => {
                let id_val = identifier.get_untracked().trim().to_string();
                let pw_val = password.get_untracked();
                if id_val.is_empty() || pw_val.is_empty() {
                    error_msg.set(Some(
                        "Username/email dan kata sandi wajib diisi.".to_string(),
                    ));
                    return;
                }

                busy.set(true);
                spawn_local(async move {
                    let payload = LoginRequest {
                        identifier: id_val,
                        password: pw_val,
                    };
                    let req = match Request::post("/api/auth/login").json(&payload) {
                        Ok(r) => r,
                        Err(_) => {
                            busy.set(false);
                            error_msg.set(Some("Gagal menyiapkan permintaan masuk.".to_string()));
                            return;
                        }
                    };
                    match req.send().await {
                        Ok(resp) if resp.ok() => {
                            if let Ok(auth_res) = resp.json::<AuthResponse>().await {
                                let name = auth_res.user.display_name.clone();
                                password.set(String::new());
                                auth.set_authenticated_user(auth_res.user, library);
                                player
                                    .status_notice
                                    .set(Some(format!("Selamat datang kembali, {name}.")));
                                busy.set(false);
                                nav("/koleksi", Default::default());
                            } else {
                                busy.set(false);
                                error_msg
                                    .set(Some("Respons login tidak dapat dibaca.".to_string()));
                            }
                        }
                        Ok(resp) => {
                            let msg = resp
                                .json::<ApiErrorResponse>()
                                .await
                                .map(|e| e.message)
                                .unwrap_or_else(|_| {
                                    "Username/email atau kata sandi salah.".to_string()
                                });
                            busy.set(false);
                            error_msg.set(Some(msg));
                        }
                        Err(_) => {
                            busy.set(false);
                            error_msg.set(Some("Gagal terhubung ke server Pita.".to_string()));
                        }
                    }
                });
            }
            AuthMode::Daftar => {
                let raw_username = username.get_untracked();
                let raw_email = email.get_untracked();
                let raw_display = display_name.get_untracked();
                let raw_password = password.get_untracked();

                let valid_username = match validate_username(&raw_username) {
                    Ok(v) => v,
                    Err(err) => {
                        error_msg.set(Some(err.to_string()));
                        return;
                    }
                };
                let valid_email = match validate_email(&raw_email) {
                    Ok(v) => v,
                    Err(err) => {
                        error_msg.set(Some(err.to_string()));
                        return;
                    }
                };
                let valid_display = match validate_display_name(&raw_display) {
                    Ok(v) => v,
                    Err(err) => {
                        error_msg.set(Some(err.to_string()));
                        return;
                    }
                };
                if let Err(err) = validate_password(&raw_password) {
                    error_msg.set(Some(err.to_string()));
                    return;
                }

                busy.set(true);
                spawn_local(async move {
                    let payload = RegisterRequest {
                        username: valid_username,
                        email: valid_email,
                        display_name: valid_display,
                        password: raw_password,
                    };
                    let req = match Request::post("/api/auth/register").json(&payload) {
                        Ok(r) => r,
                        Err(_) => {
                            busy.set(false);
                            error_msg
                                .set(Some("Gagal menyiapkan permintaan pendaftaran.".to_string()));
                            return;
                        }
                    };
                    match req.send().await {
                        Ok(resp) if resp.ok() => {
                            if let Ok(auth_res) = resp.json::<AuthResponse>().await {
                                let name = auth_res.user.display_name.clone();
                                password.set(String::new());
                                auth.set_authenticated_user(auth_res.user, library);
                                player
                                    .status_notice
                                    .set(Some(format!("Akun {name} siap digunakan.")));
                                busy.set(false);
                                nav("/koleksi", Default::default());
                            } else {
                                busy.set(false);
                                error_msg.set(Some(
                                    "Respons pendaftaran tidak dapat dibaca.".to_string(),
                                ));
                            }
                        }
                        Ok(resp) => {
                            let msg = resp
                                .json::<ApiErrorResponse>()
                                .await
                                .map(|e| e.message)
                                .unwrap_or_else(|_| "Gagal mendaftarkan akun baru.".to_string());
                            busy.set(false);
                            error_msg.set(Some(msg));
                        }
                        Err(_) => {
                            busy.set(false);
                            error_msg.set(Some("Gagal terhubung ke server Pita.".to_string()));
                        }
                    }
                });
            }
        }
    });

    view! {
        <section aria-labelledby="auth-title">
            {move || {
                if !auth.loaded.get() {
                    return view! {
                        <div class="skeleton-stack" aria-busy="true" aria-label="Memeriksa sesi akun">
                            <div class="skeleton-row"></div>
                            <div class="skeleton-row"></div>
                        </div>
                    }.into_any();
                }

                if let Some(user) = auth.user.get() {
                    return view! {
                        <div>
                            <div class="page-header">
                                <div>
                                    <h1 id="auth-title" class="page-title">{user.display_name}</h1>
                                    <p class="page-subtitle">{format!("Masuk sebagai @{}", user.username)}</p>
                                </div>
                            </div>

                            <div class="state-panel">
                                <h2 class="state-panel__title">"Sesi Aktif"</h2>
                                <p class="state-panel__desc">
                                    "Playlist pribadi, lagu favorit, riwayat putar, dan unggahan audio tersimpan khusus untuk akun Anda."
                                </p>
                                <div class="state-panel__actions">
                                    <A href="/unggah" attr:class="btn btn--primary">"Unggah Audio"</A>
                                    <A href="/koleksi" attr:class="btn btn--secondary">"Buka Koleksi"</A>
                                    <button
                                        type="button"
                                        class="btn btn--secondary"
                                        on:click=move |_| auth.logout(library, player)
                                    >
                                        "Keluar dari Akun"
                                    </button>
                                </div>
                            </div>
                        </div>
                    }.into_any();
                }

                view! {
                    <div>
                        <div class="page-header">
                            <div>
                                <h1 id="auth-title" class="page-title">
                                    {move || match mode.get() {
                                        AuthMode::Masuk => "Masuk ke Akun Pita",
                                        AuthMode::Daftar => "Buat Akun Pita Baru",
                                    }}
                                </h1>
                                <p class="page-subtitle">
                                    "Akun diperlukan untuk mengunggah audio pribadi, menyimpan playlist, dan mencatat riwayat putar."
                                </p>
                            </div>
                        </div>

                        <div
                            class="tab-rail"
                            role="tablist"
                            aria-label="Pilih tindakan akun"
                            on:keydown=on_tab_keydown
                        >
                            {AuthMode::ALL.into_iter().enumerate().map(|(tab_idx, tab)| {
                                let is_selected = move || mode.get() == tab;
                                let node_ref = tab_refs[tab_idx];
                                view! {
                                    <button
                                        node_ref=node_ref
                                        id=tab.id()
                                        type="button"
                                        role="tab"
                                        class="tab-btn"
                                        aria-controls="auth-tabpanel"
                                        aria-selected=move || if is_selected() { "true" } else { "false" }
                                        tabindex=move || if is_selected() { "0" } else { "-1" }
                                        on:click=move |_| {
                                            mode.set(tab);
                                            error_msg.set(None);
                                        }
                                    >
                                        {tab.label()}
                                    </button>
                                }
                            }).collect_view()}
                        </div>

                        <div
                            id="auth-tabpanel"
                            role="tabpanel"
                            aria-labelledby=move || mode.get().id()
                        >
                            <form class="form-stack" on:submit=move |ev| on_submit.run(ev)>
                                {move || match mode.get() {
                                    AuthMode::Masuk => view! {
                                        <div class="field-group">
                                            <label class="field-label" for="auth-identifier">"Username atau email"</label>
                                            <input
                                                id="auth-identifier"
                                                class="text-input"
                                                type="text"
                                                required
                                                autocomplete="username"
                                                placeholder="Mis. arsip_senja atau nama@contoh.id"
                                                prop:value=move || identifier.get()
                                                on:input=move |ev| identifier.set(event_target_value(&ev))
                                            />
                                        </div>
                                    }.into_any(),
                                    AuthMode::Daftar => view! {
                                        <>
                                            <div class="field-group">
                                                <label class="field-label" for="auth-username">"Username"</label>
                                                <input
                                                    id="auth-username"
                                                    class="text-input"
                                                    type="text"
                                                    required
                                                    minlength="3"
                                                    maxlength="32"
                                                    autocomplete="username"
                                                    placeholder="Mis. arsip_senja"
                                                    prop:value=move || username.get()
                                                    on:input=move |ev| username.set(event_target_value(&ev))
                                                />
                                                <span class="field-hint">"3–32 karakter huruf kecil, angka, '-' atau '_'."</span>
                                            </div>

                                            <div class="field-group">
                                                <label class="field-label" for="auth-email">"Alamat email"</label>
                                                <input
                                                    id="auth-email"
                                                    class="text-input"
                                                    type="email"
                                                    required
                                                    maxlength="120"
                                                    autocomplete="email"
                                                    placeholder="nama@contoh.id"
                                                    prop:value=move || email.get()
                                                    on:input=move |ev| email.set(event_target_value(&ev))
                                                />
                                            </div>

                                            <div class="field-group">
                                                <label class="field-label" for="auth-display-name">"Nama tampilan"</label>
                                                <input
                                                    id="auth-display-name"
                                                    class="text-input"
                                                    type="text"
                                                    required
                                                    maxlength="80"
                                                    autocomplete="name"
                                                    placeholder="Mis. Pendengar Senja"
                                                    prop:value=move || display_name.get()
                                                    on:input=move |ev| display_name.set(event_target_value(&ev))
                                                />
                                            </div>
                                        </>
                                    }.into_any(),
                                }}

                                <div class="field-group">
                                    <label class="field-label" for="auth-password">"Kata sandi"</label>
                                    <input
                                        id="auth-password"
                                        class="text-input"
                                        type="password"
                                        required
                                        minlength="8"
                                        maxlength="128"
                                        autocomplete=move || if mode.get() == AuthMode::Masuk { "current-password" } else { "new-password" }
                                        prop:value=move || password.get()
                                        on:input=move |ev| password.set(event_target_value(&ev))
                                    />
                                    <span class="field-hint">"Minimal 8 karakter; disimpan aman dengan hash Argon2id."</span>
                                </div>

                                {move || error_msg.get().map(|err| view! {
                                    <p class="form-error" role="alert">{err}</p>
                                })}

                                <div class="state-panel__actions">
                                    <button type="submit" class="btn btn--primary" disabled=move || busy.get()>
                                        {move || match (busy.get(), mode.get()) {
                                            (true, AuthMode::Masuk) => "Memeriksa Akun…",
                                            (true, AuthMode::Daftar) => "Membuat Akun…",
                                            (false, AuthMode::Masuk) => "Masuk",
                                            (false, AuthMode::Daftar) => "Daftar Akun",
                                        }}
                                    </button>
                                </div>
                            </form>
                        </div>
                    </div>
                }.into_any()
            }}
        </section>
    }
}
