//! Authentication page scaffold supporting Sign In and Registration modes.
use leptos::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AuthMode {
    Masuk,
    Daftar,
}

#[component]
pub fn AuthPage() -> impl IntoView {
    let mode = RwSignal::new(AuthMode::Masuk);
    let username = RwSignal::new(String::new());
    let display_name = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
    };

    view! {
        <section aria-labelledby="auth-title">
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

            <div class="tab-rail" role="tablist" aria-label="Pilih tindakan akun">
                <button
                    type="button"
                    role="tab"
                    class="tab-btn"
                    aria-selected=move || if mode.get() == AuthMode::Masuk { "true" } else { "false" }
                    on:click=move |_| mode.set(AuthMode::Masuk)
                >
                    "Masuk"
                </button>
                <button
                    type="button"
                    role="tab"
                    class="tab-btn"
                    aria-selected=move || if mode.get() == AuthMode::Daftar { "true" } else { "false" }
                    on:click=move |_| mode.set(AuthMode::Daftar)
                >
                    "Daftar Akun"
                </button>
            </div>

            <form class="form-stack" on:submit=on_submit>
                <div class="field-group">
                    <label class="field-label" for="auth-username">"Nama pengguna atau email"</label>
                    <input
                        id="auth-username"
                        class="text-input"
                        type="text"
                        required
                        autocomplete="username"
                        prop:value=move || username.get()
                        on:input=move |ev| username.set(event_target_value(&ev))
                    />
                </div>

                {move || (mode.get() == AuthMode::Daftar).then(|| view! {
                    <div class="field-group">
                        <label class="field-label" for="auth-display-name">"Nama tampilan"</label>
                        <input
                            id="auth-display-name"
                            class="text-input"
                            type="text"
                            required
                            autocomplete="name"
                            prop:value=move || display_name.get()
                            on:input=move |ev| display_name.set(event_target_value(&ev))
                        />
                    </div>
                })}

                <div class="field-group">
                    <label class="field-label" for="auth-password">"Kata sandi"</label>
                    <input
                        id="auth-password"
                        class="text-input"
                        type="password"
                        required
                        autocomplete=move || if mode.get() == AuthMode::Masuk { "current-password" } else { "new-password" }
                        prop:value=move || password.get()
                        on:input=move |ev| password.set(event_target_value(&ev))
                    />
                    <span class="field-hint">"Layanan akun penuh sedang disiapkan dan belum menerima kiriman formulir."</span>
                </div>

                <div class="state-panel__actions">
                    <button type="submit" class="btn btn--primary" disabled=true>
                        {move || match mode.get() {
                            AuthMode::Masuk => "Masuk (Segera Hadir)",
                            AuthMode::Daftar => "Daftar Akun (Segera Hadir)",
                        }}
                    </button>
                </div>
            </form>
        </section>
    }
}
