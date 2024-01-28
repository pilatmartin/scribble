use std::{cell::RefCell, rc::Rc};

use common::models::messages::player_to_server::{StartGameMessage, WordPickedMessage};
use leptos::*;
use leptos_router::{use_navigate, NavigateOptions, State};

use crate::{
    components::{
        game::{
            canvas::drawing_board::DrawingBoard, chat::Chat, game_header::GameHeader,
            leaderboard::game_leaderboard::Leaderboard,
        },
        overlay::Overlay,
    },
    constants::SIGNAL_ACCESS_ERROR,
    models::{
        button::{ButtonData, ButtonType},
        messages::PlayerToServerMessage,
    },
    types::{
        GameCreatedMessageSignal, GameJoinedMessageSignal, PickWordMessageSignal, ShowGameSignal,
        TurnStartMessageSignal,
    },
    websocket::web_socket_connection::WebSocketConnection,
};

#[component]
pub fn GamePage() -> impl IntoView {
    let (overlay_shown, set_overlay_shown) = create_signal(false);
    let (overlay_header, set_overlay_header) = create_signal(String::new());
    let (overlay_buttons, set_overlay_buttons) = create_signal::<Vec<ButtonData<_>>>(Vec::new());

    let (game_code, set_game_code) = create_signal::<u16>(0);

    let navigate = use_navigate();

    let on_start_game_click = move || {
        let ws = use_context::<Rc<RefCell<Option<WebSocketConnection>>>>();

        if let Some(ws) = ws {
            spawn_local(async move {
                match Rc::clone(&ws).borrow_mut().as_mut() {
                    Some(ws) => {
                        let _ = ws
                            .send_message(PlayerToServerMessage::StartGame(StartGameMessage {}))
                            .await;
                    }
                    None => logging::warn!("Websocket was not initialized"),
                }
            });
        }
    };

    let on_word_pick = move |word: String| {
        let ws = use_context::<Rc<RefCell<Option<WebSocketConnection>>>>();

        if let Some(ws) = ws {
            spawn_local(async move {
                match Rc::clone(&ws).borrow_mut().as_mut() {
                    Some(ws) => {
                        let _ = ws
                            .send_message(PlayerToServerMessage::WordPicked(WordPickedMessage {
                                word,
                            }))
                            .await;
                    }
                    None => logging::warn!("Websocket was not initialized"),
                }
            });
        }
    };

    let on_overlay_button_click = move |button_type: ButtonType| match button_type {
        ButtonType::StartGame => {
            on_start_game_click();
        }
        ButtonType::WordPick(word) => {
            on_word_pick(word);
        }
    };

    let (game_created_message, _) =
        use_context::<GameCreatedMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if let Some(game_created) = game_created_message.get() {
            set_overlay_header.set("Wait for players or start game".to_string());
            set_overlay_buttons.set(vec![ButtonData {
                text: "Start game".to_string(),
                on_click: on_overlay_button_click,
                disabled: false,
                button_type: ButtonType::StartGame,
            }]);
            set_overlay_shown.set(true);
            set_game_code.set(game_created.game_code);
        }
    });

    let (game_joined_message, _) =
        use_context::<GameJoinedMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if let Some(game_joined) = game_joined_message.get() {
            set_overlay_header.set("Wait for creator to start game".to_string());
            set_overlay_shown.set(true);
            set_game_code.set(game_joined.game_code);
        }
    });

    let (pick_word_message, _) = use_context::<PickWordMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if let Some(pick_word) = pick_word_message.get() {
            if let Some(words) = pick_word.words {
                set_overlay_header.set("Pick word to draw!".to_string());

                let new_buttons: Vec<ButtonData<_>> = words
                    .into_iter()
                    .map(|word| ButtonData {
                        text: word.clone(),
                        on_click: on_overlay_button_click,
                        disabled: false,
                        button_type: ButtonType::WordPick(word.clone()),
                    })
                    .collect();

                set_overlay_buttons.set(new_buttons);
            } else {
                set_overlay_header.set("Wait the drawer to pick word!".to_string());
                set_overlay_buttons.set(Vec::new());
            }
        }
    });

    let (turn_start_message, _) =
        use_context::<TurnStartMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if turn_start_message.get().is_some() {
            set_overlay_shown.set(false);
        }
    });

    let (show_game, _) = use_context::<ShowGameSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if !show_game() {
            navigate("", NavigateOptions::default());
        }
    });

    view! {
        <Show when=show_game>
            <div class="flex flex-col w-2/3 gap-1 mx-auto mt-5 min-w-fit">
                <h1 class="mx-auto mb-5 text-4xl">Scribble - {game_code}</h1>
                <GameHeader/>
                <div class="flex flex-col justify-center gap-1 xl:flex-row">
                    <Leaderboard/>

                    <div class="relative order-1 xl:order-2">
                        <Overlay shown=overlay_shown buttons=overlay_buttons header=overlay_header/>
                        <DrawingBoard/>
                    </div>

                    <Chat/>
                </div>
            </div>
        </Show>
    }
}
