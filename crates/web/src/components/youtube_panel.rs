//! Visible YouTube IFrame Player panel (`>= 200x200px` minimum viewport per YouTube ToS).
//! Shown only when a `YoutubeEmbed` track is active. Never hidden or used for audio-only playback.
use leptos::prelude::*;

use crate::components::icons::CloseIcon;
use crate::state::player::PlayerState;

#[component]
pub fn YoutubePanel() -> impl IntoView {
    let player = expect_context::<PlayerState>();

    view! {
        {move || {
            let video_id = player.youtube_video_id.get()?;
            let track = player.current_track.get();
            let title = track
                .as_ref()
                .map(|t| t.title.clone())
                .unwrap_or_else(|| "Pemutar YouTube".to_string());
            let artist = track
                .as_ref()
                .map(|t| t.artist_name.clone())
                .unwrap_or_default();
            let watch_url = track
                .as_ref()
                .and_then(|t| t.origin_url.clone())
                .unwrap_or_else(|| format!("https://www.youtube.com/watch?v={video_id}"));
            let embed_url = format!("https://www.youtube-nocookie.com/embed/{video_id}?autoplay=1&rel=0");

            Some(view! {
                <aside class="youtube-panel" aria-label="Pemutar resmi YouTube">
                    <div class="youtube-panel__header">
                        <div class="youtube-panel__meta">
                            <span class="source-badge source-badge--youtube">"YouTube"</span>
                            <span class="youtube-panel__title">{title}</span>
                        </div>
                        <button
                            type="button"
                            class="btn btn--ghost btn--icon"
                            aria-label="Tutup pemutar YouTube"
                            on:click=move |_| player.close_youtube()
                        >
                            <CloseIcon />
                        </button>
                    </div>
                    <div class="youtube-panel__frame-wrap">
                        <iframe
                            class="youtube-panel__iframe"
                            src=embed_url
                            title="Pemutar video YouTube resmi"
                            width="320"
                            height="200"
                            allow="autoplay; encrypted-media; picture-in-picture; fullscreen"
                            allowfullscreen=true
                            referrerpolicy="strict-origin-when-cross-origin"
                        ></iframe>
                    </div>
                    <div class="youtube-panel__footer">
                        <span class="youtube-panel__artist">{artist}</span>
                        <a
                            href=watch_url
                            target="_blank"
                            rel="noopener noreferrer"
                            class="track-link youtube-panel__ext"
                        >
                            "Buka di YouTube"
                        </a>
                    </div>
                </aside>
            })
        }}
    }
}
