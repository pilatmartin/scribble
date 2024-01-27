use std::{cell::RefCell, rc::Rc};

use common::models::messages::player_to_server::IngressChatMessage;
use leptos::*;
use web_sys::SubmitEvent;

use crate::{
    constants::{PLAYER_MESSAGE_MAX_LENGTH, SIGNAL_ACCESS_ERROR, USERNAME_INPUT_ACCESS_ERROR},
    models::{messages::PlayerToServerMessage, player::PlayerChatMessageModel},
    types::{EgressChatMessageSignal, PlayerJoinedMessageSignal, PlayerLeftMessageSignal},
    websocket::web_socket_connection::WebSocketConnection,
};

#[component]
pub fn Chat() -> impl IntoView {
    let chat_input: NodeRef<html::Input> = create_node_ref();

    let (messages, set_messages) = create_signal(Vec::new());

    let on_chat_submit = move |e: SubmitEvent| {
        e.prevent_default();

        let chat_input_element = chat_input().expect(USERNAME_INPUT_ACCESS_ERROR);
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
                    message: format!("Player '{}' just joined!", player_joined_message.username),
                    name: "Server".to_string(),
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
                    message: egress_chat_message.text,
                    name: egress_chat_message.from,
                })
            });
        }
    });

    view! {
        <div class="order-2 bg-white rounded-lg xl:w-1/4 xl:order-3">
            <ul class="h-52 xl:h-[560px] overflow-y-auto">
                <For
                    each=move || messages.get().clone()
                    key=|message| message.id.clone()
                    children=move |message| {
                        view! { <li class="p-2">{message.name} : {message.message}</li> }
                    }
                />

            </ul>
            <form class="flex flex-col gap-2" on:submit=on_chat_submit>
                <input
                    class="w-full p-2 border-t rounded-b-lg rounded-bl-lg"
                    type="text"
                    node_ref=chat_input
                    placeholder="Type your message"
                    maxlength=PLAYER_MESSAGE_MAX_LENGTH
                />
                <button class="btn btn-primary mr-2 mb-2 ml-2 text-lg" type="submit">
                    Send
                </button>
            </form>
        </div>
    }
}
