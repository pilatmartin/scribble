use common::models::server_to_player_messages::ServerDebugMessage;
use leptos::*;

use crate::models::player::PlayerChatMessageModel;

#[component]
pub fn Chat() -> impl IntoView {
    // TODO with real data
    let initial_messages: Vec<PlayerChatMessageModel> = (0..25)
        .map(|i| PlayerChatMessageModel {
            name: format!("Player{}", i + 1),
            message: format! {"cat {}", i},
        })
        .collect();

    let (messages, set_messages) = create_signal(initial_messages);

    let dbg_message = use_context::<ReadSignal<Option<ServerDebugMessage>>>();

    create_effect(move |_| {
        let Some(dbg_message) = dbg_message else {
            logging::log!("dbg_msg_signal is none");
            return;
        };

        let Some(dbg_message) = dbg_message.get() else {
            logging::log!("dbg_msg is none");
            return;
        };

        logging::log!("{}", dbg_message.text);
    });

    view! {
        <div class="order-2 bg-white rounded-lg xl:w-1/4 xl:order-3">
            <ul class="h-52 xl:h-[560px] overflow-y-auto">
                <For
                    each=messages
                    key=|message| message.clone().name
                    children=move |message| {
                        view! { <li class="p-2">{message.name} : {message.message}</li> }
                    }
                />

            </ul>
            <input
                class="w-full p-2 border-t rounded-b-lg rounded-bl-lg"
                type="text"
                placeholder="Type your message"
                maxlength=100
            />
        </div>
    }
}
