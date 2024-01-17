use std::{cell::RefCell, rc::Rc};

use leptos::*;

use crate::websocket::web_socket_connection::WebSocketConnection;

#[component]
pub fn HomeForm() -> impl IntoView {
    let create_new_game = move |_| {
        let ws = Rc::new(RefCell::new(Some(WebSocketConnection::new(None))));
        provide_context(ws);
    };

    let join_game = move |_| {
        // HANDLE JOINING EXISTING ROOM
        logging::log!("Joining Game Kapp.");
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
                        placeholder="Game code"
                        class="w-full max-w-xs input input-bordered"
                    />
                    <button
                        type="button"
                        class="text-lg btn btn-primary btn-wide"
                        on:click=join_game
                    >
                        Join game
                    </button>
                </form>
                <button
                    type="button"
                    class="text-lg btn btn-secondary btn-wide"
                    on:click=create_new_game
                >
                    Create new game
                </button>
            </div>
        </div>
    }
}
