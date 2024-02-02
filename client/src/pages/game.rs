use std::{cell::RefCell, rc::Rc};

use common::models::{
    messages::player_to_server::{StartGameMessage, WordPickedMessage},
    player::PlayerLeaderboardModel,
};
use leptos::*;
use leptos_router::{use_navigate, NavigateOptions};

use crate::{
    components::{
        game::{
            canvas::drawing_board::DrawingBoard, chat::Chat, game_header::GameHeader,
            leaderboard::game_leaderboard::Leaderboard,
        },
        overlay::{
            overlay_buttons::OverlayButtons, overlay_leaderboard::OverlayLeaderboard,
            overlay_wrapper::OverlayWrapper,
        },
    },
    constants::{
        LEADERBOARD_TEXT, PICK_WORD_TEXT, SIGNAL_ACCESS_ERROR, START_GAME_TEXT,
        WAIT_FOR_DRAWER_TEXT, WAIT_FOR_START_TEXT, WAIT_OR_START_TEXT,
    },
    models::{
        button::{ButtonData, ButtonType},
        messages::PlayerToServerMessage,
    },
    types::{
        GameCreatedMessageSignal, GameEndedMessageSignal, GameJoinedMessageSignal,
        PickWordMessageSignal, ShowGameSignal, TurnStartMessageSignal,
    },
    websocket::web_socket_connection::WebSocketConnection,
};

#[component]
pub fn GamePage() -> impl IntoView {
    let (overlay_shown, set_overlay_shown) = create_signal(false);
    let (overlay_header, set_overlay_header) = create_signal(String::new());
    let (overlay_buttons, set_overlay_buttons) = create_signal::<Vec<ButtonData<_>>>(Vec::new());
    let (overlay_leaderboard, set_overlay_leaderboard) =
        create_signal::<Vec<PlayerLeaderboardModel>>(Vec::new());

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
            set_overlay_header.set(WAIT_OR_START_TEXT.to_string());
            set_overlay_buttons.set(vec![ButtonData {
                text: START_GAME_TEXT.to_string(),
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
            set_overlay_header.set(WAIT_FOR_START_TEXT.to_string());
            set_overlay_shown.set(true);
            set_game_code.set(game_joined.game_code);
        }
    });

    let (pick_word_message, _) = use_context::<PickWordMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if let Some(pick_word) = pick_word_message.get() {
            set_overlay_leaderboard.set(Vec::new());

            if let Some(words) = pick_word.words {
                set_overlay_header.set(PICK_WORD_TEXT.to_string());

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
                set_overlay_header.set(WAIT_FOR_DRAWER_TEXT.to_string());
                set_overlay_buttons.set(Vec::new());
            }

            set_overlay_shown.set(true);
        }
    });

    let (turn_start_message, _) =
        use_context::<TurnStartMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if turn_start_message.get().is_some() {
            set_overlay_shown.set(false);
        }
    });

    let (game_ended_message, _) =
        use_context::<GameEndedMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if let Some(game_ended) = game_ended_message.get() {
            set_overlay_header.set(LEADERBOARD_TEXT.to_string());

            if game_ended.can_start {
                set_overlay_buttons.set(vec![ButtonData {
                    text: START_GAME_TEXT.to_string(),
                    on_click: on_overlay_button_click,
                    disabled: false,
                    button_type: ButtonType::StartGame,
                }]);
            } else {
                set_overlay_buttons.set(Vec::new());
            }

            set_overlay_leaderboard.set(game_ended.players);
            set_overlay_shown.set(true);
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
            <div class="flex flex-col gap-3 mx-auto xl:w-4/5 page min-w-fit">
                <div class="absolute top-0 flex justify-between w-full px-5">
                    <h1 class="text-secondary text-[10vh]">Scribble</h1>
                    <h1 class="text-accent before:content-['#'] text-[10vh]">{game_code}</h1>
                </div>
                <div class="flex flex-col justify-center w-[800px] xl:w-full gap-3 xl:flex-row mt-[15vh] xl:mt-[5vh]">
                    <Leaderboard/>

                    <div class="relative order-1 xl:order-2 basis-[600px]">
                        <GameHeader/>
                        <OverlayWrapper shown=overlay_shown header=overlay_header>
                            <Show when=move || { !overlay_leaderboard.get().is_empty() }>
                                <OverlayLeaderboard players=overlay_leaderboard.get()/>
                            </Show>
                            <Show when=move || { !overlay_buttons.get().is_empty() }>
                                <OverlayButtons buttons=overlay_buttons/>
                            </Show>
                        </OverlayWrapper>
                        <DrawingBoard/>
                    </div>
                    <Chat/>
                </div>
            </div>
        </Show>
    }
}
