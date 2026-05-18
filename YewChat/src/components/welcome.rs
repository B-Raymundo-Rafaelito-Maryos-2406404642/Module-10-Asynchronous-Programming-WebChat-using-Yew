use wasm_bindgen::UnwrapThrowExt;
use yew::function_component;
use yew::prelude::*;
use yew_router::prelude::*;
use crate::Route;

const CSS_INLINE: &str = include_str!("welcome.css");

#[function_component(Welcome)]
pub fn welcome() -> Html {
    let css = CSS_INLINE.to_owned();
    use_effect(move || {
        // Inject a <style> tag into <body> — entirely safe on landing page
        // since <body> is guaranteed to exist and the style is component-scoped.
        let document = gloo::utils::document();
        let body = document.body().expect_throw("document.body() must be Some in a browser");
        let style = document
            .create_element("style")
            .expect_throw("failed to create <style> element");
        style
            .set_attribute("type", "text/css")
            .expect_throw("failed to set type attr on <style>");
        // set_text_content replaces the child text nodes of <style> in one step.
        style.set_text_content(Some(&css));
        body.append_child(&style).expect_throw("failed to append <style> to <body>");

        || drop(style)
    });

    html! {
        <div class="app-root">
            // ── floating orbs ──────────────────────────────
            <div class="orb orb-1" />
            <div class="orb orb-2" />
            <div class="orb orb-3" />
            <div class="orb orb-4" />

            // ── centre content ─────────────────────────────
            <div class="center-stack">
                // Status pill
                <div class="fade-in-badge">
                    <span class="badge-chip">
                        <span class="dot dot-green" />
                        {" Live Chat · Rust + WebAssembly · Yew 0.19 "}
                    </span>
                </div>

                // H1 headline
                <div class="fade-in-up fade-in-up-1">
                    <h1 class="title">{"YewChat \u{1F4AC}"}</h1>
                </div>

                // Tagline
                <div class="fade-in-up fade-in-up-2">
                    <p class="subtitle">{"Real-time conversations, reimagined."}</p>
                </div>

                // Description
                <div class="fade-in-up fade-in-up-3">
                    <p class="description">
                        {"A blazing-fast, open-source chat experience built with "}
                        <strong>{"Rust"}</strong>
                        {" and "}
                        <strong>{"Yew"}</strong>
                        {" — all running in your browser via WebAssembly."}
                    </p>
                </div>

                // Primary CTA
                <div class="fade-in-up fade-in-up-4">
                    <Link<Route> to={Route::Login}>
                        <button class="cta-button">
                            <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor">
                                <path d="M2.01 21L23 12 2.01 3 2 10l15 2-15 2z" />
                            </svg>
                            {"Join the Chat"}
                        </button>
                    </Link<Route>>
                </div>

                // Stats grid
                <div class="fade-in-slide stats-row">
                    <div class="stat-card">
                        <span class="stat-icon">{"🚀"}</span>
                        <span class="stat-label">{"WASM"}</span>
                        <span class="stat-desc">{"WebAssembly power"}</span>
                    </div>
                    <div class="stat-card">
                        <span class="stat-icon">{"🔐"}</span>
                        <span class="stat-label">{"Rust"}</span>
                        <span class="stat-desc">{"Memory-safe core"}</span>
                    </div>
                    <div class="stat-card">
                        <span class="stat-icon">{"⚡"}</span>
                        <span class="stat-label">{"WS"}</span>
                        <span class="stat-desc">{"Real-time messages"}</span>
                    </div>
                    <div class="stat-card">
                        <span class="stat-icon">{"🌐"}</span>
                        <span class="stat-label">{"Open"}</span>
                        <span class="stat-desc">{"Fully open source"}</span>
                    </div>
                </div>

                // Footer hint
                <div class="footer-hint">
                    {"Tip: /login to enter the chat  ·  /chat to join the chat"}
                </div>
            </div>
        </div>
    }
}
