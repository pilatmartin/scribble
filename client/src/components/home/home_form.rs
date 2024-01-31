use std::{cell::RefCell, rc::Rc};

use leptos::*;
use leptos_router::{use_navigate, NavigateOptions};

use crate::{
    components::notifications::notification_list::NotificationList,
    constants::{GAME_CODE_INPUT_ACCESS_ERROR, SIGNAL_ACCESS_ERROR, USERNAME_INPUT_ACCESS_ERROR},
    types::{GameCreatedMessageSignal, GameJoinedMessageSignal, ShowGameSignal},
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
    let navigate = Rc::new(RefCell::new(use_navigate()));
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
        let username = username_input().expect(USERNAME_INPUT_ACCESS_ERROR).value();

        if !validate_inputs(FormValidation::Create) {
            return;
        };

        let ws = Rc::new(RefCell::new(Some(WebSocketConnection::new(None, username))));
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
    };

    let (game_joined_message, _) =
        use_context::<GameJoinedMessageSignal>().expect(SIGNAL_ACCESS_ERROR);
    let nav_clone = navigate.clone();

    let (_, set_show_game) = use_context::<ShowGameSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if game_joined_message.get().is_some() {
            set_show_game.set(true);
            nav_clone.borrow()("game", NavigateOptions::default());
        }
    });

    let (game_created_message, _) =
        use_context::<GameCreatedMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if game_created_message.get().is_some() {
            set_show_game.set(true);
            navigate.clone().borrow()("game", NavigateOptions::default());
        }
    });

    view! {
        <NotificationList/>
        <div class="max-w-3xl p-5 mx-auto my-0 text-center bg-white rounded-md shadow-tile">
            <div class="flex flex-col items-center gap-2">
                <h1 class="mb-5 leading-[0.6] text-9xl text-primary">Scribble</h1>
                <form class="flex flex-col items-center w-full">
                    <div class="flex flex-col w-4/5">
                        <input
                            type="text"
                            placeholder="Username"
                            class="box-border text-2xl border-2 shadow-lg focus-visible:shadow-xl input input-bordered focus-visible:outline-transparent border-secondary focus-within:border-secondary"
                            node_ref=username_input
                            on:input=move |_| {
                                validate_inputs(FormValidation::Create);
                            }
                        />

                        <span class="w-full h-6 p-0 m-0 font-semibold text-left text-md text-error">
                            {username_error}
                        </span>
                        <button
                            type="button"
                            class="w-1/2 mx-auto text-2xl text-white shadow-lg btn btn-secondary"
                            on:click=on_new_game
                        >
                            Create
                        </button>
                    </div>
                    <div class="w-20 mx-auto divider"></div>
                    <div class="flex flex-col w-4/5">
                        <input
                            type="text"
                            placeholder="Game code (1000-9999)"
                            class="box-border text-2xl border-2 shadow-lg focus-visible:shadow-xl input input-bordered focus-visible:outline-transparent border-accent focus-within:border-accent"
                            node_ref=gamecode_input
                        />
                        <span class="w-full h-6 p-0 m-0 font-semibold text-left text-md text-error">
                            {gamecode_error}
                        </span>
                        <button
                            type="button"
                            class="w-1/2 mx-auto text-2xl shadow-lg btn btn-accent"
                            on:click=on_join_game
                        >
                            Join
                        </button>
                    </div>
                </form>
            </div>
        </div>
    }
}
