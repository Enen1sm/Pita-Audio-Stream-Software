//! Audio upload form scaffold emphasizing mandatory ownership / Creative Commons attribution.
use leptos::prelude::*;

#[component]
pub fn UploadPage() -> impl IntoView {
    let title = RwSignal::new(String::new());
    let artist = RwSignal::new(String::new());
    let license_name = RwSignal::new("Milik Pribadi".to_string());
    let attribution = RwSignal::new(String::new());

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
    };

    view! {
        <section aria-labelledby="upload-title">
            <div class="page-header">
                <div>
                    <h1 id="upload-title" class="page-title">"Unggah Rekaman Audio"</h1>
                    <p class="page-subtitle">
                        "Hanya unggah file audio milik Anda sendiri atau karya berlisensi Creative Commons yang sah."
                    </p>
                </div>
            </div>

            <form class="form-stack" on:submit=on_submit>
                <div class="field-group">
                    <label class="field-label" for="upload-audio-file">"File audio"</label>
                    <input
                        id="upload-audio-file"
                        class="text-input"
                        type="file"
                        accept="audio/*"
                        required
                    />
                    <span class="field-hint">"Format yang didukung: MP3, FLAC, OGG, WAV, atau M4A."</span>
                </div>

                <div class="field-group">
                    <label class="field-label" for="upload-track-title">"Judul lagu"</label>
                    <input
                        id="upload-track-title"
                        class="text-input"
                        type="text"
                        required
                        maxlength="200"
                        placeholder="Mis. Demo Akustik Pagi"
                        prop:value=move || title.get()
                        on:input=move |ev| title.set(event_target_value(&ev))
                    />
                    <span class="field-hint">"Maksimal 200 karakter."</span>
                </div>

                <div class="field-group">
                    <label class="field-label" for="upload-artist-name">"Nama artis / pencipta"</label>
                    <input
                        id="upload-artist-name"
                        class="text-input"
                        type="text"
                        required
                        maxlength="120"
                        placeholder="Mis. Nama Anda atau pencipta asli"
                        prop:value=move || artist.get()
                        on:input=move |ev| artist.set(event_target_value(&ev))
                    />
                    <span class="field-hint">"Ditampilkan pada daftar lagu dan mini player."</span>
                </div>

                <div class="field-group">
                    <label class="field-label" for="upload-license-name">"Jenis kepemilikan atau lisensi"</label>
                    <select
                        id="upload-license-name"
                        class="text-input"
                        prop:value=move || license_name.get()
                        on:change=move |ev| license_name.set(event_target_value(&ev))
                    >
                        <option value="Milik Pribadi">"Karya / Rekaman Milik Pribadi"</option>
                        <option value="CC0 1.0">"CC0 1.0 Universal (Domain Publik)"</option>
                        <option value="CC BY 4.0">"Creative Commons Attribution (CC BY 4.0)"</option>
                        <option value="CC BY-SA 4.0">"Creative Commons ShareAlike (CC BY-SA 4.0)"</option>
                    </select>
                    <span class="field-hint">"Atribusi lisensi wajib tersimpan bersama file audio."</span>
                </div>

                <div class="field-group">
                    <label class="field-label" for="upload-attribution">"Catatan atribusi & sumber"</label>
                    <input
                        id="upload-attribution"
                        class="text-input"
                        type="text"
                        required
                        placeholder="Mis. Direkam langsung oleh pemilik akun / tautan rilis CC"
                        prop:value=move || attribution.get()
                        on:input=move |ev| attribution.set(event_target_value(&ev))
                    />
                    <span class="field-hint">"Ditampilkan pada detail lagu dan antrean pemutar."</span>
                </div>

                <div class="state-panel__actions">
                    <button type="submit" class="btn btn--primary" disabled=true>
                        "Simpan & Unggah Audio (Segera Hadir)"
                    </button>
                </div>
            </form>
        </section>
    }
}
