use leptos::*;

#[component]
pub fn HomeForm() -> impl IntoView {
    // THIS IS ONLY A PREVIEW, HOMEPAGE IS PART OF ANOTHER TASK
    view! {
        <div class="my-0 mx-auto max-w-3xl text-center">
            <div class="flex flex-col items-center gap-2">
                <form action="" class="flex flex-col items-center gap-2">
                    <input type="text" placeholder="Enter your username" class="input input-bordered w-full max-w-xs" />
                    <input type="text" placeholder="Game PIN" class="input input-bordered w-full max-w-xs" />
                    <button type="submit" class="btn btn-primary btn-wide text-lg">
                        Join lobby
                    </button>
                </form>
                <button class="btn btn-secondary btn-wide text-lg">
                    Create new lobby
                </button>
            </div>
        </div>
    }
}
