use leptos::*;

use crate::components::icons::remove::RemoveIcon;

#[component]
pub fn ColorPicker<F>(
    color_getter: ReadSignal<String>,
    color_setter: WriteSignal<String>,
    brush_size_getter: ReadSignal<(String, f64)>,
    brush_size_setter: WriteSignal<(String, f64)>,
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

    let brush_sizes = [
        ("40px".to_string(), 40.0),
        ("32px".to_string(), 32.0),
        ("24px".to_string(), 24.0),
        ("16px".to_string(), 16.0),
        ("8px".to_string(), 8.0),
    ];

    view! {
        <div class="flex justify-between mt-1">
            <div
                class="w-20 h-10 rounded-sm cursor-pointer hover:opacity-75"
                style:background-color=move || color_getter.get()
            ></div>
            <div class="flex gap-1">
                <For
                    each=move || colors.clone()
                    key=|color| color.clone()
                    children=move |color| {
                        let color_clone = color.clone();
                        view! {
                            <button
                                class="w-10 h-10 rounded-sm cursor-pointer hover:opacity-75 active:animate-ping"
                                style:background-color=&color
                                on:click=move |_| color_setter.set(color_clone.clone())
                            ></button>
                        }
                    }
                />

            </div>
            <div class="flex gap-1">
                <For
                    each=move || brush_sizes.clone()
                    key=|brush_size| brush_size.clone().0
                    children=move |brush_size| {
                        let brush_element_px = brush_size.0.clone();
                        let brush_size_f64 = brush_size.1;
                        view! {
                            <button
                                class="flex items-center justify-center w-10 h-10 cursor-pointer hover:opacity-75 active:animate-ping"
                                on:click=move |_| { brush_size_setter.set(brush_size.clone()) }
                            >

                                <div
                                    style:height=&brush_element_px
                                    style:width=&brush_element_px
                                    class="bg-black rounded-full"
                                    class=(
                                        "bg-primary",
                                        move || { brush_size_f64 == brush_size_getter.get().1 },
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
