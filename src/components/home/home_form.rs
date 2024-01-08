use cfg_if::cfg_if;
use leptos::*;

#[component]
pub fn HomeForm() -> impl IntoView {
    let (room_code, set_room_code) = create_signal::<String>(String::new());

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
                <button class="btn btn-primary btn-wide text-lg" on:click=move |_| {
                    spawn_local(async move {
                        let response = reqwest::get("http://127.0.0.1:3000/api/code").await.unwrap().text().await.unwrap();
                        dbg!(&response);
                        set_room_code(response);
                    });
                }>
                Test Request
                </button>
            </div>
            <div>
                Response: <span>{room_code}</span>
            </div>
        </div>
    }
}
