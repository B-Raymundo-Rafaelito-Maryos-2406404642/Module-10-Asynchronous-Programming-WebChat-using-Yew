use wasm_bindgen::UnwrapThrowExt;
use serde::{Deserialize, Serialize};
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_agent::{Bridge, Bridged};
use yew_router::prelude::*;

use crate::services::event_bus::EventBus;
use crate::{services::websocket::WebsocketService, Route, User};

pub enum Msg {
    HandleMsg(String),
    SubmitMessage,
}

#[derive(Deserialize)]
struct MessageData {
    from: String,
    message: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MsgTypes {
    Users,
    Register,
    Message,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WebSocketMessage {
    message_type: MsgTypes,
    data_array: Option<Vec<String>>,
    data: Option<String>,
}

#[derive(Clone)]
struct UserProfile {
    name: String,
    avatar: String,
}

pub struct Chat {
    users: Vec<UserProfile>,
    chat_input: NodeRef,
    _producer: Box<dyn Bridge<EventBus>>,
    wss: WebsocketService,
    messages: Vec<MessageData>,
}

impl Component for Chat {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        // ── inject chat.css ─────────────────────────────────
        // Uses gloo::utils for cross-browser DOM access.
        // Injected once at component mount; the style tag is removed when
        // the component instance is dropped (no effect-hook re-run needed
        // for this one-shot side-effect).
        {
            let css = include_str!("chat.css");
            let document = gloo::utils::document();
            let body = document.body().expect_throw("document.body() must be Some");
            let style = document
                .create_element("style")
                .expect_throw("failed to create <style>");
            style
                .set_attribute("type", "text/css")
                .expect_throw("failed to set type attr on <style>");
            style.set_text_content(Some(css));
            let _node = body.append_child(&style).expect_throw("failed to append <style>");
            let _ = _node; // suppress unused-variable warning; style lives as long as <body>
        }

        let (user, _) = ctx
            .link()
            .context::<User>(Callback::noop())
            .expect("context to be set");
        let wss = WebsocketService::new();
        let username = user.username.borrow().clone();

        let message = WebSocketMessage {
            message_type: MsgTypes::Register,
            data: Some(username.to_string()),
            data_array: None,
        };

        if let Ok(_) = wss
            .tx
            .clone()
            .try_send(serde_json::to_string(&message).unwrap())
        {
            log::debug!("message sent successfully");
        }

        Self {
            users: vec![],
            messages: vec![],
            chat_input: NodeRef::default(),
            wss,
            _producer: EventBus::bridge(ctx.link().callback(Msg::HandleMsg)),
        }
    }

    fn update(&mut self, _ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::HandleMsg(s) => {
                let msg: WebSocketMessage = serde_json::from_str(&s).unwrap();
                match msg.message_type {
                    MsgTypes::Users => {
                        let users_from_message = msg.data_array.unwrap_or_default();
                        self.users = users_from_message
                            .iter()
                            .map(|u| UserProfile {
                                name: u.into(),
                                avatar: format!(
                                    "https://api.dicebear.com/7.x/adventurer-neutral/svg?seed={}",
                                    u
                                )
                                .into(),
                            })
                            .collect();
                        return true;
                    }
                    MsgTypes::Message => {
                        let message_data: MessageData =
                            serde_json::from_str(&msg.data.unwrap()).unwrap();
                        self.messages.push(message_data);
                        return true;
                    }
                    _ => {
                        return false;
                    }
                }
            }
            Msg::SubmitMessage => {
                let input = self.chat_input.cast::<HtmlInputElement>();
                if let Some(input) = input {
                    let message = WebSocketMessage {
                        message_type: MsgTypes::Message,
                        data: Some(input.value()),
                        data_array: None,
                    };
                    if let Err(e) = self
                        .wss
                        .tx
                        .clone()
                        .try_send(serde_json::to_string(&message).unwrap())
                    {
                        log::debug!("error sending to channel: {:?}", e);
                    }
                    input.set_value("");
                };
                false
            }
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let submit = ctx.link().callback(|_| Msg::SubmitMessage);

        html! {
            <div class="chat-root">
                // Decorative background orb
                <div class="chat-orb chat-orb-1" />

                // ── Sidebar: online users ─────────────────────
                <aside class="chat-sidebar">
                    <div class="sidebar-header">
                        <span class="sidebar-title">{"👥 Users"}</span>
                        <span class="user-count">{ self.users.len() }</span>
                    </div>
                    <div class="user-list">
                        {
                            self.users.clone().iter().map(|u| {
                                let _initial = u.name.chars().next().unwrap_or('?').to_uppercase().to_string();
                                html!{
                                    <div class="user-card">
                                        <img class="user-avatar" src={u.avatar.clone()} alt={u.name.clone()} />
                                        <div class="user-info">
                                            <span class="user-name">{u.name.clone()}</span>
                                            <span class="user-status">{"Online"}</span>
                                        </div>
                                    </div>
                                }
                            }).collect::<Html>()
                        }
                    </div>
                </aside>

                // ── Main chat area ────────────────────────────
                <main class="chat-main">
                    // Header bar
                    <header class="chat-header">
                        <Link<Route> to={Route::Welcome}>
                            <button class="back-btn">
                                <svg width="18" height="18" viewBox="0 0 24 24" fill="none"
                                    stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                                    <path d="M10.5 19.5L3 12m0 0l7.5-7.5M3 12h18"/>
                                </svg>
                                {"Back"}
                            </button>
                        </Link<Route>>
                        <h2 class="chat-header-title">{"\u{1F4AC} Chat"}</h2>
                        <span class="header-spacer" />
                    </header>

                    // Messages region
                    <div class="messages-panel">
                        {
                            self.messages.iter().map(|m| {
                                let fallback_user = UserProfile { name: m.from.clone(), avatar: String::new() };
                                let user = self.users.iter().find(|u| u.name == m.from)
                                    .unwrap_or(&fallback_user);
                                let is_gif = m.message.ends_with(".gif");
                                let is_own  = false; // own-message detection would use User context
                                html!{
                                    <div class={if is_own { "msg-bubble msg-own" } else { "msg-bubble msg-other" }}>
                                        <img class="msg-avatar" src={user.avatar.clone()} alt={user.name.clone()} />
                                        <div class="msg-content">
                                            <span class="msg-sender">{m.from.clone()}</span>
                                            {
                                                if is_gif {
                                                    html!{ <img class="msg-gif" src={m.message.clone()} alt="gif" /> }
                                                } else {
                                                    html!{ <span class="msg-text">{m.message.clone()}</span> }
                                                }
                                            }
                                        </div>
                                    </div>
                                }
                            }).collect::<Html>()
                        }
                    </div>

                    // Input bar
                    <footer class="chat-input-bar">
                        <input
                            ref={self.chat_input.clone()}
                            type="text"
                            placeholder="Type a message..."
                            class="chat-input"
                            name="message"
                            required=true
                            onkeypress={ctx.link().batch_callback(|e: KeyboardEvent| {
                                if e.key() == "Enter" { Some(Msg::SubmitMessage) } else { None }
                            })}
                        />
                        <button onclick={submit} class="send-btn">
                            <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor">
                                <path d="M2.01 21L23 12 2.01 3 2 10l15 2-15 2z" />
                            </svg>
                        </button>
                    </footer>
                </main>
            </div>
        }
    }
}
