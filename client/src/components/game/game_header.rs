use leptos::*;

#[component]
pub fn GameHeader() -> impl IntoView {
    //TODO with real data
    view! {
        <div class="flex justify-between bg-white rounded-lg p-2 font-semibold">
            <p>Round 1</p>
            <p>Guess: _ _ _</p>
            <p>Time: 64</p>
        </div>
    }
}
