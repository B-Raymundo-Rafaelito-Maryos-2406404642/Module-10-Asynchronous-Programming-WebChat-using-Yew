use web_sys::HtmlInputElement;
use yew::functional::*;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::Route;
use crate::User;

#[function_component(Login)]
pub fn login() -> Html {
    let username = use_state(|| String::new());
    let user = use_context::<User>().expect("No context found.");

    let oninput = {
        let current_username = username.clone();

        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            current_username.set(input.value());
        })
    };

    let onclick = {
        let username = username.clone();
        let user = user.clone();
        Callback::from(move |_| *user.username.borrow_mut() = (*username).clone())
    };

    html! {
        <div class="bg-gradient-to-br from-violet-900 via-purple-800 to-indigo-900 flex w-screen h-screen">
            <div class="container mx-auto flex flex-col justify-center items-center px-4">
                // Back link
                <div class="self-start mb-8">
                    <Link<Route> to={Route::Welcome}>
                        <button class="flex items-center gap-2 text-violet-200 hover:text-white transition-colors duration-200 text-sm font-medium cursor-pointer bg-transparent border-none">
                            <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24"
                                stroke-width="2" stroke="currentColor" class="w-5 h-5">
                                <path stroke-linecap="round" stroke-linejoin="round" d="M10.5 19.5L3 12m0 0l7.5-7.5M3 12h18" />
                            </svg>
                            {"Back"}
                        </button>
                    </Link<Route>>
                </div>

                // Card
                <div class="bg-white/10 backdrop-blur-xl border border-white/20 rounded-3xl shadow-2xl p-10 w-full max-w-md">
                    <div class="text-center mb-8">
                        <div class="text-5xl mb-3">{"\u{1F44B}"}</div>
                        <h1 class="text-3xl font-bold text-white mb-1">{"Welcome!"}</h1>
                        <p class="text-violet-200 text-sm">{"Pick a username and hop into the chat room."}</p>
                    </div>
                    <form class="m-4 flex flex-col gap-4">
                        <input
                            {oninput}
                            class="rounded-xl p-4 border border-white/20 bg-white/90 text-gray-800 placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-violet-400 transition-all text-center text-lg"
                            placeholder="Enter your nickname"
                        />
                        <Link<Route> to={Route::Chat}>
                            <button {onclick} disabled={username.len() < 1}
                                class="w-full px-8 py-4 rounded-xl bg-violet-600 hover:bg-violet-500 disabled:bg-gray-500 disabled:cursor-not-allowed text-white font-bold uppercase tracking-wide transition-all duration-200 shadow-lg shadow-violet-900/40 hover:shadow-xl hover:shadow-violet-900/60">
                                {"Start Chatting \u{2192}"}
                            </button>
                        </Link<Route>>
                    </form>
                </div>
            </div>
        </div>
    }
}
