use leptos::*;

use crate::models::button::{ButtonData, ButtonType};

#[component]
pub fn Overlay<F, G, H, I>(shown: F, header: G, buttons: H) -> impl IntoView
where
    F: Fn() -> bool + 'static,
    G: Fn() -> String + 'static,
    H: Fn() -> Vec<ButtonData<I>> + 'static,
    I: Fn(ButtonType) + 'static,
{
    view! {
        <div
            class="absolute z-50 flex flex-col items-center justify-around w-full h-full rounded-lg bg-gray-500/50"
            style:display=move || if shown() { "flex" } else { "none" }
        >
            <div class="flex flex-col basis-1/4 justify-center">
                <h1 class="text-3xl font-black">{header}</h1>
            </div>

            <div class="flex flex-col basis-3/4">
                <For
                    each=buttons
                    key=move |button| button.text.clone()
                    children=|button| {
                        view! {
                            <button
                                class="text-lg btn btn-primary btn-wide mt-3"
                                on:click=move |_| (button.on_click)(button.button_type.clone())
                                disabled=button.disabled
                            >
                                {button.text}
                            </button>
                        }
                    }
                />

            </div>
        </div>
    }
}
