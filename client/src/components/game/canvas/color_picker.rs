use leptos::*;

use crate::components::icons::remove::RemoveIcon;

#[component]
pub fn ColorPicker<F>(
    brush_color_getter: ReadSignal<String>,
    brush_color_setter: WriteSignal<String>,
    brush_size_getter: ReadSignal<f64>,
    brush_size_setter: WriteSignal<f64>,
    on_clear: F,
) -> impl IntoView
where
    F: Fn() + 'static,
{
    let colors = [
        "white".to_string(),
        "lightgray".to_string(),
        "black".to_string(),
        "red".to_string(),
        "green".to_string(),
        "blue".to_string(),
        "yellow".to_string(),
        "orange".to_string(),
        "saddlebrown".to_string(),
        "pink".to_string(),
    ];

    let brush_sizes = [40, 32, 24, 16, 8];

    view! {
        <div class="flex items-center justify-between p-2 mt-3 rounded-md shadow-tile bg-base-100">
            <div
                class="w-16 h-8 rounded-sm cursor-pointer hover:opacity-75"
                style:background-color=move || brush_color_getter.get()
            ></div>
            <div class="flex gap-1">
                <For
                    each=move || colors.clone()
                    key=|color| color.clone()
                    children=move |color| {
                        let color_clone = color.clone();
                        view! {
                            <button
                                class="w-8 h-8 rounded-sm cursor-pointer hover:opacity-75 active:animate-ping"
                                style:background-color=color.clone()
                                on:click=move |_| brush_color_setter.set(color_clone.clone())
                            ></button>
                        }
                    }
                />

            </div>
            <div class="flex gap-3">
                <For
                    each=move || brush_sizes
                    key=|brush_size| brush_size.to_string()
                    children=move |brush_size| {
                        view! {
                            <button
                                class="flex items-center justify-center w-10 h-10 cursor-pointer hover:opacity-75 active:animate-ping"
                                on:click=move |_| { brush_size_setter.set(brush_size.into()) }
                            >
                                <div
                                    style:height=format!("{}px", &brush_size)
                                    style:width=format!("{}px", &brush_size)
                                    class="bg-black rounded-full"
                                    class=(
                                        "bg-primary",
                                        move || { brush_size == (brush_size_getter.get() as i32) },
                                    )
                                >
                                </div>
                            </button>
                        }
                    }
                />

            </div>
            <button class="w-10 h-10 active:animate-ping" on:click=move |_| on_clear()>
                <RemoveIcon color="red".to_string()/>

            </button>
        </div>
    }
}
