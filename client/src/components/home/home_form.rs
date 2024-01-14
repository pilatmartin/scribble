use std::{cell::RefCell, rc::Rc};

use leptos::*;

use crate::websocket::ws::WS;

#[component]
pub fn HomeForm() -> impl IntoView {
    let create_new_room = move |_| {
        let ws = Rc::new(RefCell::new(Some(WS::new(None))));
        provide_context(ws);
    };

    let join_room = move |_| {
        // HANDLE JOINING EXISTING ROOM
        logging::log!("Joining Room Kapp.");
    };

    view! {
        <div class="max-w-3xl mx-auto my-0 text-center">
            <div class="flex flex-col items-center gap-2">
                <form action="" class="flex flex-col items-center gap-2">
                    <input
                        type="text"
                        placeholder="Enter your username"
                        class="w-full max-w-xs input input-bordered"
                    />
                    <input
                        type="text"
                        placeholder="Game PIN"
                        class="w-full max-w-xs input input-bordered"
                    />
                    <button
                        type="button"
                        class="text-lg btn btn-primary btn-wide"
                        on:click=join_room
                    >
                        Join Room
                    </button>
                </form>
                <button
                    type="button"
                    class="text-lg btn btn-secondary btn-wide"
                    on:click=create_new_room
                >
                    Create new room
                </button>
            </div>
        </div>
    }
}
