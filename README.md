# Tutorial 3: WebChat Using Yew

## Experiment 3.1: Original Code

This codebase features the initial YewChat web frontend alongside the JavaScript-based websocket server, both from https://blog.devgenius.io/lets-build-a-websockets-project-with-rust-and-yew-0-19-60720367399f. Built using Rust, Yew, WebAssembly, and webpack, the client interacts with a backend server monitoring port `8080`, while the frontend itself operates on port `8000` via the browser. For proper functionality, both applications need to execute simultaneously since the frontend links directly to `ws://127.0.0.1:8080`. Big thanks to Ega Sudjali for updating the local development configurations to ensure the legacy code builds successfully on modern Rust, Node, and Windows environments without altering the core application features. Once both processes are active, individuals can access the website, set a nickname, enter the chat room, and transmit messages across the websocket architecture.

## How to Run

Launch the websocket backend application:
```bash
cd SimpleWebsocketServer
npm install
npm start
```

Launch the Yew frontend application in a separate command line window:
```bash
cd YewChat
npm install
npm start
```

Access the web interface by navigating to:
```text
http://localhost:8000
```

## Screenshots

### Websocket Server and Yew Client

The backend websocket component operates via port `8080` to accept incoming browser sessions. While the Yew client frontend application is hosted using webpack dev server on port `8000`.

![Yew client terminal running webpack dev server and Websocket server running on port 8080](assets/3.1_start_client_and_server.png)

### Login Page

![YewChat login page](assets/3.1_login_page.png)

### Chat Page: Send a Message

When in the chat page, user can input text and dispatch it via the active websocket link. Then, the user interface renders the delivered text on screen following a successful websocket transmission.

![Chat page: Send a message from the YewChat Client to the Websocket server](assets/3.1_chat_page.png)

### Server After Message

The backend logs network events and maintains the communication flow alive as data is transmitted.

![Websocket server after a message from chat page is delivered](assets/3.1_server_after_send_message.png)

## Experiment 3.2: Add some creativities to the webclient

### 3.2.1 Animations & UX Enhancements to the Web Client

A series of visual, routing, and copy improvements have been added to the client side of YewChat under the `YewChat/` directory. Three new pages and one companion stylesheet have been introduced, and two existing pages have been refined. Every change ships as compiled Rust/WASM + webpack assets.

---

### 3.2.2 Chat Page Visual Overhaul

The `/chat` page — the most feature-rich page in the app — received the same visual treatment applied to the Welcome and Login pages. Because it is a struct-based `impl Component for Chat` (the architectural style used in the tutorial), it does not support Yew function-component hooks like `use_effect`, so stylesheet injection is performed directly inside `fn create()` and guarded by a one-time scope block. The overhaul covers the sidebar, message panel, header bar, and input bar, bringing every surface onto the same violet/indigo/glass palette.

# Screenshots
![New home page](assets/3.2_new_home_page.png)
![Enhanced login page](assets/3.2_enhanced_login_page.png)
![Enhanced chat page](assets/3.2_enhanced_chat_page.png)

### 3.2.3 Technical Notes

- **`welcome.css` and DOM injection**: Yew 0.19 has no `VNode::from_html_unchecked()` helper found in later versions. The correct cross-platform idiom is `use_effect` + `gloo::utils::document().body().append_child(style_tag)`. The teardown closure `|| drop(style)` removes the node on unmount so there are no style leakages when navigating away.
- **`expect_throw` vs `expect`**: `UnwrapThrowExt` from `wasm-bindgen 0.2.121` supplies `expect_throw()` which propagates JS exceptions as Rust panics. All three `.expect_throw()` calls in the effect hook cover operations that cannot fail in a properly-formed HTML document served by webpack-dev-server.
- **Tailwind CDN**: The full Tailwind toolkit is loaded via CDN in `index.html` so all custom CSS classes (`app-root`, `orb`, `fade-in-up`, `cta-button`, `stat-card`, etc.) can be authored freely as flat class names without needing a Tailwind build step.
- **`gloo` vs `gloo-utils`**: `gloo_utils 0.1.1` was already present in the lock-file as a transitive dependency of `yew`. Adding `gloo = "0.4"` to `Cargo.toml` makes the `gloo::utils::document()` path resolve without creating a second copy — Cargo deduplicates to the existing `0.4.2` entry.

---

### 3.2.4 Combined "All Enhancements" file summary

```
YewChat/Cargo.toml                                  (+gloo dep)
YewChat/src/lib.rs                                  (routing table)
YewChat/src/components/mod.rs                       (+welcome, +not_found)
YewChat/src/components/welcome.rs                   (new)
YewChat/src/components/welcome.css                  (new)
YewChat/src/components/not_found.rs                 (new)
YewChat/src/components/login.rs                     (rewritten)
YewChat/src/components/chat.rs                      (rewritten + ⌄)
YewChat/src/components/chat.css                     (new + ⌄)
YewChat/static/index.html                           (meta + title)
```
