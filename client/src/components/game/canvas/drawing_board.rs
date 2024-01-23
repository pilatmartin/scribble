use leptos::*;

#[component]
pub fn DrawingBoard() -> impl IntoView {
    view! {
        <div class="mx-auto">
            <canvas id="drawingBoard" width="800" height="600" class="bg-white rounded-lg"></canvas>
        </div>
    }
}
