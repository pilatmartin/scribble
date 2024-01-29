use leptos::*;

#[component]
pub fn OverlayWrapper(
    shown: ReadSignal<bool>,
    header: ReadSignal<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div
            class="absolute z-50 flex flex-col items-center justify-around w-full h-full rounded-lg bg-gray-500/50"
            style:display=move || if shown() { "flex" } else { "none" }
        >
            <div class="flex flex-col basis-1/4 justify-center">
                <h1 class="text-3xl font-black">{header}</h1>
            </div>

            <div class="flex flex-col basis-3/4">{children()}</div>
        </div>
    }
}
