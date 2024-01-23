use leptos::*;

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
        "black".to_string(),
        "white".to_string(),
        "lightgray".to_string(),
        "red".to_string(),
        "green".to_string(),
        "blue".to_string(),
        "yellow".to_string(),
        "orange".to_string(),
        "purple".to_string(),
        "pink".to_string(),
    ];

    let brush_sizes = [
        ("40px".to_string(), 40f64),
        ("32px".to_string(), 32f64),
        ("24px".to_string(), 24f64),
        ("16px".to_string(), 16f64),
        ("8px".to_string(), 8f64),
    ];

    view! {
        <div class="flex gap-1 mt-1">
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
                            <div
                                class="w-10 h-10 rounded-sm cursor-pointer hover:opacity-75"
                                style:background-color=&color
                                on:click=move |_| color_setter.set(color_clone.clone())
                            ></div>
                        }
                    }
                />

            </div>
            <div class="flex gap-1">
                <For
                    each=move || brush_sizes.clone()
                    key=|brush_size| brush_size.clone().0
                    children=move |brush_size| {
                        let brush_size_clone = brush_size.clone();
                        view! {
                            <div class="grid content-center w-10 h-10">
                                <div
                                    class="bg-black rounded-full cursor-pointer hover:opacity-75"
                                    style:height=&brush_size.0
                                    style:width=&brush_size.0
                                    on:click=move |_| {
                                        brush_size_setter.set(brush_size_clone.clone())
                                    }
                                >
                                </div>
                            </div>
                        }
                    }
                />

            </div>
            <div class="w-10 h-10 cursor-pointer" on:click=move |_| on_clear()>
                <svg
                    xmlns="http://www.w3.org/2000/svg"
                    fill="none"
                    viewBox="0 0 24 24"
                    strokeWidth=3
                    stroke="currentColor"
                    className="w-6 h-6"
                >
                    <path
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        d="m14.74 9-.346 9m-4.788 0L9.26 9m9.968-3.21c.342.052.682.107 1.022.166m-1.022-.165L18.16 19.673a2.25 2.25 0 0 1-2.244 2.077H8.084a2.25 2.25 0 0 1-2.244-2.077L4.772 5.79m14.456 0a48.108 48.108 0 0 0-3.478-.397m-12 .562c.34-.059.68-.114 1.022-.165m0 0a48.11 48.11 0 0 1 3.478-.397m7.5 0v-.916c0-1.18-.91-2.164-2.09-2.201a51.964 51.964 0 0 0-3.32 0c-1.18.037-2.09 1.022-2.09 2.201v.916m7.5 0a48.667 48.667 0 0 0-7.5 0"
                    ></path>
                </svg>
            </div>
        </div>
    }
}
