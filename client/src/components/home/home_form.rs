use std::{cell::RefCell, rc::Rc};

use leptos::*;
use leptos_router::{use_navigate, NavigateOptions};

use crate::websocket::web_socket_connection::WebSocketConnection;

#[component]
pub fn HomeForm() -> impl IntoView {
    let navigate = use_navigate();
    let username_input: NodeRef<html::Input> = create_node_ref();
    let gamecode_input: NodeRef<html::Input> = create_node_ref();
    let (username_error, set_username_error) = create_signal("");
    let (gamecode_error, set_gamecode_error) = create_signal("");

    let create_new_game = move |_| {
        let Some(username_input) = username_input() else {
            logging::error!("Unable to access Username input!");
            return;
        };

        let username = username_input.value();

        if username.is_empty() {
            set_username_error("Username is required");
            return;
        };

        let ws = Rc::new(RefCell::new(Some(WebSocketConnection::new(
            None, username, // TODO: Get username from input field
        ))));
        provide_context(ws);
        navigate("game", NavigateOptions::default());
    };

    let join_game = move |_| {
        let Some(username_input) = username_input() else {
            logging::error!("Unable to access Username input!");
            return;
        };

        let username = username_input.value();

        let gamecode = gamecode_input().unwrap().value();

        let ws = Rc::new(RefCell::new(Some(WebSocketConnection::new(
            Some(gamecode),
            username, // TODO: Get username from input field
        ))));
        provide_context(ws);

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
                <form action="" class="flex flex-col items-center gap-1">
                    <div class="relative flex flex-col w-full max-w-xs">
                        <input
                            type="text"
                            placeholder="Enter your username"
                            class="mb-4 input input-bordered"
                            node_ref=username_input
                            on:input=move |event| {
                                if event_target_value(&event).is_empty() {
                                    set_username_error("Username is required");
                                } else {
                                    set_username_error("");
                                }
                            }
                        />

                        <span class="absolute bottom-0 w-full p-0 m-0 text-xs font-semibold text-left text-error">
                            {username_error}
                        </span>
                    </div>
                    <div class="relative flex flex-col w-full max-w-xs">
                        <input
                            type="text"
                            placeholder="Game code"
                            class="mb-4 input input-bordered"
                            node_ref=gamecode_input
                        />
                        <span class="absolute bottom-0 w-full p-0 m-0 text-xs font-semibold text-left text-error">
                            {gamecode_error}
                        </span>
                    </div>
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
