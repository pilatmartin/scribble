use crate::models::button::{ButtonData, ButtonType};
use leptos::*;

#[component]
pub fn OverlayButtons<F>(buttons: ReadSignal<Vec<ButtonData<F>>>) -> impl IntoView
where
    F: Fn(ButtonType) + 'static + Clone,
{
    view! {
        <For
            each=move || buttons.get()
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
    }
}
