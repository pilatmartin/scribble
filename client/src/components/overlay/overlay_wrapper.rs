use leptos::*;

#[component]
pub fn OverlayWrapper(
    shown: ReadSignal<bool>,
    header: ReadSignal<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div
            class="absolute inset-0 z-50 flex flex-col items-center content-center justify-around rounded-md bg-gray-500/50"
            style:display=move || if shown() { "flex" } else { "none" }
        >
            <div class="flex flex-col justify-center mt-10 basis-1/4">
                <h1 class="text-6xl font-black text-center">{header}</h1>
            </div>

            <div class="flex flex-col basis-3/4">{children()}</div>
        </div>
    }
}
