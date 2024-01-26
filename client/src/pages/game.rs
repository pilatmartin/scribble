use std::{rc::Rc, cell::RefCell};

use common::models::messages::player_to_server::StartGameMessage;
use leptos::*;
use leptos_router::{use_navigate, NavigateOptions};

use crate::{
    components::{
        game::{
            canvas::drawing_board::DrawingBoard, chat::Chat, game_header::GameHeader,
            leaderboard::game_leaderboard::Leaderboard,
        },
        overlay::Overlay,
    },
    constants::SIGNAL_ACCESS_ERROR,
    types::{GameCreatedMessageSignal, GameJoinedMessageSignal, GameStartedMessageSignal, ShowGameSignal}, websocket::web_socket_connection::WebSocketConnection, models::{button::ButtonData, messages::PlayerToServerMessage},
};

#[component]
pub fn GamePage() -> impl IntoView {
    let (overlay_shown, set_overlay_shown) = create_signal(true);
    let (start_game_disabled, set_start_game_disabled) = create_signal(true);
    let (game_code, set_game_code) = create_signal::<u16>(0);

    let navigate = use_navigate();

    let on_start_game_click = move || {
        set_overlay_shown(false);

        let ws = use_context::<Rc<RefCell<Option<WebSocketConnection>>>>();

        if let Some(ws) = ws {
            spawn_local(async move {
                match Rc::clone(&ws).borrow_mut().as_mut() {
                    Some(ws) => {
                        let _ = ws.send_message(PlayerToServerMessage::StartGame(StartGameMessage {
                        })).await;
                    }
                    None => logging::warn!("Websocket was not initialized"),
                }
            });
        }
    };

    let overlay_buttons = vec![
        ButtonData {
            text: "Start game".to_string(),
            on_click: on_start_game_click,
            disabled: start_game_disabled,
        },
    ];

    let (game_created_message, _) =
        use_context::<GameCreatedMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if let Some(game_created) = game_created_message.get() {
            set_start_game_disabled(false);
            set_game_code(game_created.game_code);
        }
    });

    let (game_joined_message, _) =
        use_context::<GameJoinedMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if let Some(game_joined) = game_joined_message.get() {
            set_game_code(game_joined.game_code);
        }
    });

    let (game_started_message, _) =
        use_context::<GameStartedMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if game_started_message.get().is_some() {
            set_overlay_shown(false);
        }
    });

    let (show_game, _) = use_context::<ShowGameSignal>().expect(SIGNAL_ACCESS_ERROR);
    
    create_effect(move |_| {
        if !show_game(){
            navigate("", NavigateOptions::default());
        }
    });

    view! {
        <div class="flex flex-col w-2/3 gap-1 mx-auto mt-5 min-w-fit">
            <h1 class="mx-auto mb-5 text-4xl">Scribble - {game_code}</h1>
            <GameHeader/>
            <div class="flex flex-col justify-center gap-1 xl:flex-row">
                <Leaderboard/>

                <div class="relative order-1 xl:order-2">
                    <Overlay
                        shown=overlay_shown
                        buttons=overlay_buttons
                        header="Wait for players or start the game!".to_string()
                    />
                    <DrawingBoard/>
                </div>

                <Chat/>
            </div>
        </div>
    }
}
