use std::{cell::RefCell, rc::Rc};

use leptos::*;

use crate::{
    models::messages::PlayerMessage, websocket::web_socket_connection::WebSocketConnection,
};
use common::models::player_to_server_messages::PlayerDebugMessage;

#[component]
pub fn HomeForm() -> impl IntoView {
    let create_new_game = move |_| {
        let ws = Rc::new(RefCell::new(Some(WebSocketConnection::new(
            None,
            String::from("TMP USERNAME"), // TODO: Get username from input field
        ))));
        provide_context(ws);
    };

    let join_game = move |_| {
        logging::log!("Joining Game Kapp.");

        // ! Example: message sending
        // TODO: Remove when not needed
        // let ws = use_context::<Rc<RefCell<Option<WebSocketConnection>>>>();
        // if let Some(ws) = ws {
        //     spawn_local(async move {
        //         match Rc::clone(&ws).borrow_mut().as_mut() {
        //             Some(ws) => {
        //                 let _ = ws.send_message(PlayerMessage::Debug(PlayerDebugMessage {
        //                     text: "Testovaci join message funguj prosim pekne :) :*".to_string(),
        //                 })).await;
        //             }
        //             None => logging::warn!("Websocket was not initialized"),
        //         }
        //     });
        // }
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
