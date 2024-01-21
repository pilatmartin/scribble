use leptos::*;

use crate::{
    constants::SIGNAL_ACCESS_ERROR, models::player::PlayerChatMessageModel,
    types::PlayerJoinedMessageSignal,
};

#[component]
pub fn Chat() -> impl IntoView {
    // TODO with real data
    let initial_messages: Vec<PlayerChatMessageModel> = (0..3)
        .map(|i| PlayerChatMessageModel {
            name: format!("Player{}", i + 1),
            message: format! {"cat {}", i},
        })
        .collect();

    let (messages, set_messages) = create_signal(initial_messages);

    let (player_joined_message, set_player_joined_message) =
        use_context::<PlayerJoinedMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if let Some(player_joined_message) = player_joined_message.get() {
            set_messages.update(|messages| {
                messages.push(PlayerChatMessageModel {
                    message: format!("Player '{}' just joined!", player_joined_message.username),
                    name: "Server".to_string(),
                })
            });
        }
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
