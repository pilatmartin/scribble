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
            class="absolute z-50 flex-col items-center justify-center w-full h-full rounded-lg bg-gray-500/50"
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
