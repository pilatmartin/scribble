use std::{cell::RefCell, rc::Rc};

use leptos::*;
use leptos_router::{use_navigate, NavigateOptions};

use crate::{
    constants::{GAME_CODE_INPUT_ACCESS_ERROR, SIGNAL_ACCESS_ERROR, USERNAME_INPUT_ACCESS_ERROR},
    types::{ConnectionErrorSignal, GameCreatedMessageSignal, GameJoinedMessageSignal},
    utils::validators::{validate_game_code, validate_username},
    websocket::web_socket_connection::WebSocketConnection,
};

#[derive(PartialEq)]
enum FormValidation {
    Create,
    Join,
}

#[component]
pub fn HomeForm() -> impl IntoView {
    let navigate = use_navigate();
    let username_input: NodeRef<html::Input> = create_node_ref();
    let gamecode_input: NodeRef<html::Input> = create_node_ref();
    let (username_error, set_username_error) = create_signal("".to_string());
    let (gamecode_error, set_gamecode_error) = create_signal("".to_string());

    let validate_inputs = move |validation: FormValidation| -> bool {
        set_username_error("".to_string());
        set_gamecode_error("".to_string());

        let username_input = username_input().expect(USERNAME_INPUT_ACCESS_ERROR);
        let gamecode_input = gamecode_input().expect(GAME_CODE_INPUT_ACCESS_ERROR);
        let username = username_input.value();
        let gamecode = gamecode_input.value();

        if let Some(error) = validate_username(username.clone()) {
            set_username_error(error);
        };

        if validation == FormValidation::Join {
            if let Some(error_msg) = validate_game_code(gamecode) {
                set_gamecode_error(error_msg.clone());
            }
        }

        if !username_error.get().is_empty() || !gamecode_error.get().is_empty() {
            return false;
        }

        true
    };

    let on_new_game = move |_| {
        let username = username_input()
            .expect("Unable to access username input.")
            .value();

        if !validate_inputs(FormValidation::Create) {
            return;
        };

        let ws = Rc::new(RefCell::new(Some(WebSocketConnection::new(
            None, username, // TODO: Get username from input field
        ))));
        provide_context(ws);
    };

    let on_join_game = move |_| {
        if !validate_inputs(FormValidation::Join) {
            return;
        }

        let username = username_input().expect(USERNAME_INPUT_ACCESS_ERROR).value();
        let gamecode = gamecode_input()
            .expect(GAME_CODE_INPUT_ACCESS_ERROR)
            .value();

        let ws = Rc::new(RefCell::new(Some(WebSocketConnection::new(
            Some(gamecode),
            username,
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

    let (game_created_message, game_created_message_setter) =
        use_context::<GameCreatedMessageSignal>().expect(SIGNAL_ACCESS_ERROR);
    let (game_joined_message, game_joined_message_setter) =
        use_context::<GameJoinedMessageSignal>().expect(SIGNAL_ACCESS_ERROR);
    let (connection_error, connection_error_setter) =
        use_context::<ConnectionErrorSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if game_joined_message.get().is_some() {
            logging::log!("Game joined.");
            game_created_message_setter(None);
            navigate("game", NavigateOptions::default());
        }

        if let Some(game_created) = game_created_message.get() {
            logging::log!("Your game code is {}", game_created.game_code);
            game_joined_message_setter(None);
            navigate("game", NavigateOptions::default());
        }

        if let Some(error) = connection_error.get() {
            logging::error!("Error: {}", error);
            connection_error_setter(None);
        }
    });

    view! {
        <div class="max-w-3xl mx-auto my-0 text-center">
            <div class="flex flex-col items-center gap-2">
                <form class="flex flex-col items-center">
                    <div class="flex flex-col w-full max-w-xs">
                        <input
                            type="text"
                            placeholder="Username"
                            class=" input input-bordered"
                            node_ref=username_input
                            on:input=move |_| {
                                validate_inputs(FormValidation::Create);
                            }
                        />

                        <span class="w-full h-4 p-0 m-0 text-xs font-semibold text-left text-error">
                            {username_error}
                        </span>
                        <button
                            type="button"
                            class="text-lg btn btn-secondary btn-wide"
                            on:click=on_new_game
                        >
                            Create new game
                        </button>
                    </div>
                    <div class="divider"></div>
                    <div class="flex flex-col w-full max-w-xs">
                        <input
                            type="text"
                            placeholder="Game code (1000-9999)"
                            class="input input-bordered"
                            node_ref=gamecode_input
                        />
                        <span class="w-full h-4 p-0 m-0 text-xs font-semibold text-left text-error">
                            {gamecode_error}
                        </span>
                        <button
                            type="button"
                            class="text-lg btn btn-primary btn-wide"
                            on:click=on_join_game
                        >
                            Join game
                        </button>
                    </div>
                </form>
            </div>
        </div>
    }
}
