use crate::models::button::{ButtonData, ButtonType};
use leptos::*;

#[component]
pub fn OverlayButtons<F>(buttons: ReadSignal<Vec<ButtonData<F>>>) -> impl IntoView
where
    F: Fn(ButtonType) + 'static + Clone,
{
    view! {
        <div class="flex items-center justify-between gap-3">
            <For
                each=move || buttons.get()
                key=move |button| button.text.clone()
                children=|button| {
                    view! {
                        <button
                            class="mx-auto mt-3 text-3xl btn btn-accent btn-lg"
                            on:click=move |_| (button.on_click)(button.button_type.clone())
                            disabled=button.disabled
                        >
                            {button.text}
                        </button>
                    }
                }
            />

        </div>
    }
}
