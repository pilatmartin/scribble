use leptos::*;

#[component]
pub fn DrawingBoard() -> impl IntoView {
    view! {
        <div class="order-1 xl:order-2 mx-auto">
            <canvas id="drawingBoard" width="800" height="600" class="bg-white rounded-lg"></canvas>
        </div>
    }
}
