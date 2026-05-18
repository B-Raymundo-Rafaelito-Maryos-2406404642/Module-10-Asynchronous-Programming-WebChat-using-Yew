use yew::functional::*;
use yew::prelude::*;
use yew_router::prelude::*;
use crate::Route;

#[function_component(NotFound)]
pub fn not_found() -> Html {
    html! {
        <div class="flex w-screen h-screen bg-gradient-to-br from-gray-900 to-gray-800">
            <div class="container mx-auto flex flex-col justify-center items-center text-white">
                <div class="text-9xl font-bold text-violet-500 mb-4">{"404"}</div>
                <div class="text-2xl font-semibold mb-2">{"Page Not Found"}</div>
                <div class="text-gray-400 mb-8">{"Oops! The page you're looking for doesn't exist."}</div>
                <Link<Route> to={Route::Welcome}>
                    <button class="px-8 py-3 rounded-lg bg-violet-600 hover:bg-violet-500 text-white font-bold uppercase transition-colors duration-200">
                        {"Go Home"}
                    </button>
                </Link<Route>>
            </div>
        </div>
    }
}
