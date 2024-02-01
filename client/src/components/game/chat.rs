use std::{cell::RefCell, rc::Rc};

use common::models::messages::player_to_server::IngressChatMessage;
use common::models::messages::server_to_player::GuessResult;
use leptos::*;
use web_sys::SubmitEvent;

use crate::components::icons::send::SendIcon;
use crate::models::player::MessageColor;
use crate::types::GameEndedMessageSignal;
use crate::{
    constants::{CHAT_INPUT_ACCESS_ERROR, PLAYER_MESSAGE_MAX_LENGTH, SIGNAL_ACCESS_ERROR},
    models::{messages::PlayerToServerMessage, player::PlayerChatMessageModel},
    types::{
        EgressChatMessageSignal, PickWordMessageSignal, PlayerJoinedMessageSignal,
        PlayerLeftMessageSignal,
    },
    websocket::web_socket_connection::WebSocketConnection,
};

#[component]
pub fn Chat() -> impl IntoView {
    let chat_input: NodeRef<html::Input> = create_node_ref();

    let (messages, set_messages) = create_signal(Vec::new());

    let on_chat_submit = move |e: SubmitEvent| {
        e.prevent_default();

        let chat_input_element = chat_input().expect(CHAT_INPUT_ACCESS_ERROR);
        let text = chat_input_element.value();

        if text.is_empty() {
            return;
        }

        let ws = use_context::<Rc<RefCell<Option<WebSocketConnection>>>>();

        if let Some(ws) = ws {
            spawn_local(async move {
                match Rc::clone(&ws).borrow_mut().as_mut() {
                    Some(ws) => {
                        let _ = ws
                            .send_message(PlayerToServerMessage::IngressChat(IngressChatMessage {
                                text,
                            }))
                            .await;

                        chat_input_element.set_value("");
                    }
                    None => logging::warn!("Websocket was not initialized"),
                }
            });
        }
    };

    let (player_joined_message, _) =
        use_context::<PlayerJoinedMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if let Some(player_joined_message) = player_joined_message.get() {
            set_messages.update(|messages| {
                messages.push(PlayerChatMessageModel {
                    id: player_joined_message.id,
                    name: "Server".to_string(),
                    message: format!("Player '{}' just joined!", player_joined_message.username),
                    color: MessageColor::Green,
                })
            });
        }
    });

    let (player_left_message, _) =
        use_context::<PlayerLeftMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if let Some(player_left_message) = player_left_message.get() {
            set_messages.update(|messages| {
                messages.push(PlayerChatMessageModel {
                    id: player_left_message.id,
                    message: format!("Player '{}' just left!", player_left_message.username),
                    name: "Server".to_string(),
                    color: MessageColor::Red,
                })
            });
        }
    });

    let (egress_chat_message, _) =
        use_context::<EgressChatMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if let Some(egress_chat_message) = egress_chat_message.get() {
            set_messages.update(|messages| {
                messages.push(PlayerChatMessageModel {
                    id: egress_chat_message.id,
                    name: egress_chat_message.from,
                    message: egress_chat_message.text,
                    color: match egress_chat_message.guess_result {
                        GuessResult::Correct => MessageColor::Green,
                        GuessResult::AlmostCorrect => MessageColor::Blue,
                        GuessResult::Incorrect => MessageColor::Black,
                    },
                })
            });
        }
    });

    let (pick_word_message, _) = use_context::<PickWordMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if let Some(pick_word) = pick_word_message.get() {
            let chat_input_element = chat_input().expect(CHAT_INPUT_ACCESS_ERROR);
            chat_input_element.set_disabled(pick_word.words.is_some());
        }
    });

    let (game_ended_message, _) =
        use_context::<GameEndedMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if game_ended_message.get().is_some() {
            let chat_input_element = chat_input().expect(CHAT_INPUT_ACCESS_ERROR);
            chat_input_element.set_disabled(false);
        }
    });

    create_effect(move |_| {
        messages.get();
        let element_id = "message-list";
        let message_list = document()
            .get_element_by_id(element_id)
            .expect("No element with id={element_id} found");
        message_list.set_scroll_top(message_list.scroll_height());
    });

    view! {
        <div class="flex-1 order-2 w-full min-w-0 bg-white rounded-lg xl:max-w-xs xl:order-3 shadow-tile xl:h-[664px]">
            <h2 class="text-4xl text-center text-primary">Chat</h2>
            <ul id="message-list" class="overflow-y-auto h-52 xl:h-[560px]">
                <For
                    each=move || messages.get().clone()
                    key=|message| message.id.clone()
                    children=move |message| {
                        let color = message.color.to_string();
                        view! {
                            <li class="p-2 text-2xl" style=format!("color:{color}")>
                                {message.name}
                                :
                                {message.message}
                            </li>
                        }
                    }
                />

            </ul>
            <form class="flex gap-2 p-2 justify-evenly" on:submit=on_chat_submit>
                <input
                    class="box-border min-w-0 text-2xl border-2 shadow-lg grow focus-visible:shadow-xl input input-bordered focus-visible:outline-transparent border-accent focus-within:border-accent"
                    type="text"
                    node_ref=chat_input
                    placeholder="Guess or Chat"
                    maxlength=PLAYER_MESSAGE_MAX_LENGTH
                />
                <button class="text-lg btn btn-accent" type="submit">
                    <SendIcon color="white".to_string()/>
                </button>
            </form>
        </div>
    }
}
