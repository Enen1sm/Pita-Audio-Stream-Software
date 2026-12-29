//! Audio upload page with file selection, multipart FormData submission, and license attribution.
use gloo_net::http::Request;
use leptos::html;
use leptos::prelude::*;
use leptos_router::components::A;
use pita_shared::model::{
    ApiErrorResponse, LicenseAttribution, SourceType, TrackSummary, UploadTrackResponse,
};
use pita_shared::validation::{
    format_duration_mmss, validate_album_title, validate_artist_name, validate_license_attribution,
    validate_track_title,
};
use wasm_bindgen_futures::spawn_local;

use crate::components::icons::PlayIcon;
use crate::state::auth::AuthState;
use crate::state::library::LibraryState;
use crate::state::player::PlayerState;

fn cc_default_url(license_name: &str) -> &'static str {
    match license_name {
        "CC0 1.0" => "https://creativecommons.org/publicdomain/zero/1.0/",
        "CC BY 4.0" => "https://creativecommons.org/licenses/by/4.0/",
        "CC BY-SA 4.0" => "https://creativecommons.org/licenses/by-sa/4.0/",
        "CC BY-NC 4.0" => "https://creativecommons.org/licenses/by-nc/4.0/",
        "CC BY-ND 4.0" => "https://creativecommons.org/licenses/by-nd/4.0/",
        _ => "",
    }
}

fn stem_title_from_filename(filename: &str) -> String {
    let without_ext = filename
        .rsplit_once('.')
        .map(|(stem, _)| stem)
        .unwrap_or(filename);
    without_ext.replace(['_', '-'], " ").trim().to_string()
}

#[component]
pub fn UploadPage() -> impl IntoView {
    let auth = expect_context::<AuthState>();
    let library = expect_context::<LibraryState>();
    let player = expect_context::<PlayerState>();

    let file_input_ref = NodeRef::<html::Input>::new();
    let selected_file_hint = RwSignal::new(Option::<String>::None);

    let title = RwSignal::new(String::new());
    let artist_name = RwSignal::new(String::new());
    let album_title = RwSignal::new(String::new());
    let release_year = RwSignal::new(String::new());
    let source_type = RwSignal::new(SourceType::UserUpload);
    let license_name = RwSignal::new("Hak Milik Pribadi".to_string());
    let license_url = RwSignal::new(String::new());
    let attribution = RwSignal::new(String::new());

    let error_msg = RwSignal::new(Option::<String>::None);
    let busy = RwSignal::new(false);
    let uploaded_track = RwSignal::new(Option::<TrackSummary>::None);

    let on_file_change = move |_| {
        let Some(input) = file_input_ref.get_untracked() else {
            return;
        };
        let Some(file) = input.files().and_then(|fl| fl.get(0)) else {
            selected_file_hint.set(None);
            return;
        };
        let name = file.name();
        let size_kb = (file.size() / 1024.0).round() as i64;
        selected_file_hint.set(Some(format!("Dipilih: {name} ({size_kb} KB)")));
        if title.get_untracked().trim().is_empty() {
            let inferred = stem_title_from_filename(&name);
            if !inferred.is_empty() {
                title.set(inferred);
            }
        }
    };

    let on_source_change = move |next_source: SourceType| {
        source_type.set(next_source.clone());
        match next_source {
            SourceType::UserUpload => {
                license_name.set("Hak Milik Pribadi".to_string());
                license_url.set(String::new());
            }
            SourceType::CreativeCommons => {
                license_name.set("CC BY 4.0".to_string());
                license_url.set(cc_default_url("CC BY 4.0").to_string());
            }
        }
    };

    let on_license_change = move |ev: web_sys::Event| {
        let val = event_target_value(&ev);
        let default_url = cc_default_url(&val);
        if !default_url.is_empty() {
            license_url.set(default_url.to_string());
        }
        license_name.set(val);
    };

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        if busy.get_untracked() {
            return;
        }
        error_msg.set(None);

        let Some(input) = file_input_ref.get_untracked() else {
            error_msg.set(Some("Input file tidak tersedia.".to_string()));
            return;
        };
        let Some(file) = input.files().and_then(|fl| fl.get(0)) else {
            error_msg.set(Some("Pilih file audio terlebih dahulu.".to_string()));
            return;
        };

        let valid_title = match validate_track_title(&title.get_untracked()) {
            Ok(v) => v,
            Err(err) => {
                error_msg.set(Some(err.to_string()));
                return;
            }
        };
        let valid_artist = match validate_artist_name(&artist_name.get_untracked()) {
            Ok(v) => v,
            Err(err) => {
                error_msg.set(Some(err.to_string()));
                return;
            }
        };
        let raw_album = album_title.get_untracked();
        let valid_album = if raw_album.trim().is_empty() {
            None
        } else {
            match validate_album_title(&raw_album) {
                Ok(v) => Some(v),
                Err(err) => {
                    error_msg.set(Some(err.to_string()));
                    return;
                }
            }
        };

        let raw_year = release_year.get_untracked().trim().to_string();
        if !raw_year.is_empty() {
            let Ok(year_num) = raw_year.parse::<i64>() else {
                error_msg.set(Some("Tahun rilis harus berupa angka.".to_string()));
                return;
            };
            if !(1900..=2100).contains(&year_num) {
                error_msg.set(Some("Tahun rilis harus antara 1900 dan 2100.".to_string()));
                return;
            }
        }

        let current_source = source_type.get_untracked();
        let raw_url = license_url.get_untracked().trim().to_string();
        let valid_attr = match validate_license_attribution(&LicenseAttribution {
            source_type: current_source.clone(),
            license_name: license_name.get_untracked(),
            license_url: if raw_url.is_empty() {
                None
            } else {
                Some(raw_url)
            },
            attribution_text: attribution.get_untracked(),
        }) {
            Ok(v) => v,
            Err(err) => {
                error_msg.set(Some(err.to_string()));
                return;
            }
        };

        let Ok(form_data) = web_sys::FormData::new() else {
            error_msg.set(Some("Gagal membuat paket unggahan.".to_string()));
            return;
        };
        if form_data.append_with_blob("file", &file).is_err()
            || form_data.append_with_str("title", &valid_title).is_err()
            || form_data
                .append_with_str("artist_name", &valid_artist)
                .is_err()
            || form_data
                .append_with_str("source_type", valid_attr.source_type.as_str())
                .is_err()
            || form_data
                .append_with_str("license_name", &valid_attr.license_name)
                .is_err()
            || form_data
                .append_with_str("attribution_text", &valid_attr.attribution_text)
                .is_err()
        {
            error_msg.set(Some("Gagal menyiapkan kolom unggahan.".to_string()));
            return;
        }
        if let Some(alb) = valid_album {
            let _ = form_data.append_with_str("album_title", &alb);
        }
        if !raw_year.is_empty() {
            let _ = form_data.append_with_str("release_year", &raw_year);
        }
        if let Some(url) = valid_attr.license_url {
            let _ = form_data.append_with_str("license_url", &url);
        }

        busy.set(true);
        spawn_local(async move {
            let req = match Request::post("/api/tracks/upload").body(form_data) {
                Ok(r) => r,
                Err(_) => {
                    busy.set(false);
                    error_msg.set(Some("Gagal membangun permintaan unggah.".to_string()));
                    return;
                }
            };

            match req.send().await {
                Ok(resp) if resp.ok() => {
                    if let Ok(res) = resp.json::<UploadTrackResponse>().await {
                        let t_title = res.track.title.clone();
                        uploaded_track.set(Some(res.track));
                        title.set(String::new());
                        artist_name.set(String::new());
                        album_title.set(String::new());
                        release_year.set(String::new());
                        attribution.set(String::new());
                        selected_file_hint.set(None);
                        if let Some(inp) = file_input_ref.get_untracked() {
                            inp.set_value("");
                        }
                        library.version_tick.update(|n| *n += 1);
                        player
                            .status_notice
                            .set(Some(format!("Audio \"{t_title}\" berhasil diunggah.")));
                        busy.set(false);
                    } else {
                        busy.set(false);
                        error_msg.set(Some("Respons unggahan tidak dapat dibaca.".to_string()));
                    }
                }
                Ok(resp) => {
                    let msg = resp
                        .json::<ApiErrorResponse>()
                        .await
                        .map(|e| e.message)
                        .unwrap_or_else(|_| "Gagal mengunggah file audio.".to_string());
                    busy.set(false);
                    error_msg.set(Some(msg));
                }
                Err(_) => {
                    busy.set(false);
                    error_msg.set(Some(
                        "Koneksi ke server terputus saat mengunggah.".to_string(),
                    ));
                }
            }
        });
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

            {move || {
                if !auth.loaded.get() {
                    return view! {
                        <div class="skeleton-stack" aria-busy="true" aria-label="Memeriksa sesi akun">
                            <div class="skeleton-row"></div>
                            <div class="skeleton-row"></div>
                        </div>
                    }.into_any();
                }

                if auth.user.get().is_none() {
                    return view! {
                        <div class="state-panel">
                            <h2 class="state-panel__title">"Masuk diperlukan untuk mengunggah"</h2>
                            <p class="state-panel__desc">
                                "Setiap file audio dikaitkan dengan akun pengunggah dan catatan atribusi lisensi yang sah."
                            </p>
                            <div class="state-panel__actions">
                                <A href="/masuk" attr:class="btn btn--primary">"Masuk atau Daftar Akun"</A>
                                <A href="/" attr:class="btn btn--secondary">"Kembali ke Beranda"</A>
                            </div>
                        </div>
                    }.into_any();
                }

                view! {
                    <div>
                        {move || uploaded_track.get().map(|track| {
                            let play_track = track.clone();
                            let dur = format_duration_mmss(track.duration_ms);
                            view! {
                                <div class="state-panel section-block" role="status">
                                    <h2 class="state-panel__title">"Unggahan tersimpan di katalog"</h2>
                                    <p class="state-panel__desc">
                                        {format!("{} — {} ({dur}, {})", track.title, track.artist_name, track.license.license_name)}
                                    </p>
                                    <div class="state-panel__actions">
                                        <button
                                            type="button"
                                            class="btn btn--primary"
                                            on:click=move |_| player.play_queue(vec![play_track.clone()], 0)
                                        >
                                            <PlayIcon />
                                            <span>"Putar Sekarang"</span>
                                        </button>
                                        <A href="/" attr:class="btn btn--secondary">"Lihat di Beranda"</A>
                                    </div>
                                </div>
                            }
                        })}

                        <form class="form-stack" on:submit=on_submit>
                            <div class="field-group">
                                <label class="field-label" for="upload-audio-file">"File audio"</label>
                                <input
                                    node_ref=file_input_ref
                                    id="upload-audio-file"
                                    class="text-input"
                                    type="file"
                                    accept="audio/*,.mp3,.wav,.ogg,.oga,.opus,.flac,.m4a,.aac"
                                    required
                                    on:change=on_file_change
                                />
                                <span class="field-hint">
                                    {move || selected_file_hint.get().unwrap_or_else(|| {
                                        "Format didukung: MP3, WAV, OGG, Opus, FLAC, M4A, AAC.".to_string()
                                    })}
                                </span>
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
                                    prop:value=move || artist_name.get()
                                    on:input=move |ev| artist_name.set(event_target_value(&ev))
                                />
                            </div>

                            <div class="two-col-fields">
                                <div class="field-group">
                                    <label class="field-label" for="upload-album-title">"Judul album (opsional)"</label>
                                    <input
                                        id="upload-album-title"
                                        class="text-input"
                                        type="text"
                                        maxlength="160"
                                        placeholder="Mis. Rekaman Rumah 2026"
                                        prop:value=move || album_title.get()
                                        on:input=move |ev| album_title.set(event_target_value(&ev))
                                    />
                                </div>
                                <div class="field-group">
                                    <label class="field-label" for="upload-release-year">"Tahun rilis (opsional)"</label>
                                    <input
                                        id="upload-release-year"
                                        class="text-input"
                                        type="number"
                                        min="1900"
                                        max="2100"
                                        placeholder="2026"
                                        prop:value=move || release_year.get()
                                        on:input=move |ev| release_year.set(event_target_value(&ev))
                                    />
                                </div>
                            </div>

                            <fieldset class="field-group fieldset-clean">
                                <legend class="field-label">"Sumber audio"</legend>
                                <div class="radio-row">
                                    <label class="checkbox-row">
                                        <input
                                            type="radio"
                                            name="upload-source-type"
                                            checked=move || source_type.get() == SourceType::UserUpload
                                            on:change=move |_| on_source_change(SourceType::UserUpload)
                                        />
                                        <span>"Karya Milik Pribadi"</span>
                                    </label>
                                    <label class="checkbox-row">
                                        <input
                                            type="radio"
                                            name="upload-source-type"
                                            checked=move || source_type.get() == SourceType::CreativeCommons
                                            on:change=move |_| on_source_change(SourceType::CreativeCommons)
                                        />
                                        <span>"Creative Commons (CC)"</span>
                                    </label>
                                </div>
                            </fieldset>

                            <div class="field-group">
                                <label class="field-label" for="upload-license-name">"Nama lisensi"</label>
                                {move || match source_type.get() {
                                    SourceType::UserUpload => view! {
                                        <input
                                            id="upload-license-name"
                                            class="text-input"
                                            type="text"
                                            required
                                            prop:value=move || license_name.get()
                                            on:input=move |ev| license_name.set(event_target_value(&ev))
                                        />
                                    }.into_any(),
                                    SourceType::CreativeCommons => view! {
                                        <select
                                            id="upload-license-name"
                                            class="text-input"
                                            prop:value=move || license_name.get()
                                            on:change=on_license_change
                                        >
                                            <option value="CC0 1.0">"CC0 1.0 Universal (Domain Publik)"</option>
                                            <option value="CC BY 4.0">"Creative Commons Attribution (CC BY 4.0)"</option>
                                            <option value="CC BY-SA 4.0">"Creative Commons ShareAlike (CC BY-SA 4.0)"</option>
                                            <option value="CC BY-NC 4.0">"Creative Commons NonCommercial (CC BY-NC 4.0)"</option>
                                            <option value="CC BY-ND 4.0">"Creative Commons NoDerivatives (CC BY-ND 4.0)"</option>
                                        </select>
                                    }.into_any(),
                                }}
                            </div>

                            <div class="field-group">
                                <label class="field-label" for="upload-license-url">"URL lisensi atau sumber (opsional)"</label>
                                <input
                                    id="upload-license-url"
                                    class="text-input"
                                    type="url"
                                    placeholder="https://creativecommons.org/licenses/by/4.0/"
                                    prop:value=move || license_url.get()
                                    on:input=move |ev| license_url.set(event_target_value(&ev))
                                />
                            </div>

                            <div class="field-group">
                                <label class="field-label" for="upload-attribution">"Catatan atribusi & sumber"</label>
                                <input
                                    id="upload-attribution"
                                    class="text-input"
                                    type="text"
                                    required
                                    placeholder="Mis. Direkam sendiri di studio rumah / Nama pencipta (CC BY 4.0)"
                                    prop:value=move || attribution.get()
                                    on:input=move |ev| attribution.set(event_target_value(&ev))
                                />
                                <span class="field-hint">"Atribusi lisensi wajib tersimpan bersama setiap lagu."</span>
                            </div>

                            {move || error_msg.get().map(|err| view! {
                                <p class="form-error" role="alert">{err}</p>
                            })}

                            <div class="state-panel__actions">
                                <button type="submit" class="btn btn--primary" disabled=move || busy.get()>
                                    {move || if busy.get() {
                                        "Mengunggah & Memverifikasi Audio…"
                                    } else {
                                        "Simpan & Unggah Audio"
                                    }}
                                </button>
                            </div>
                        </form>
                    </div>
                }.into_any()
            }}
        </section>
    }
}
