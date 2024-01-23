use leptos::*;

#[component]
pub fn Overlay<F, G>(
    button_text: String,
    shown: F,
    disabled: F,
    on_button_click: G,
) -> impl IntoView
where
    F: Fn() -> bool + 'static,
    G: Fn() + 'static,
{
    view! {
        <div
            class="absolute w-full h-full bg-gray-500/50 z-50 items-center justify-center flex-col rounded-lg"
            style:display=move || if shown() { "flex" } else { "none" }
        >
            <button
                class="text-lg btn btn-primary btn-wide"
                on:click=move |_| on_button_click()
                disabled=disabled
            >
                {button_text}
            </button>
        </div>
    }
}
