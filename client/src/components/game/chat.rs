use leptos::*;

use crate::{
    constants::SIGNAL_ACCESS_ERROR,
    models::player::PlayerChatMessageModel,
    types::{PlayerJoinedMessageSignal, PlayerLeftMessageSignal},
};

#[component]
pub fn Chat() -> impl IntoView {
    // TODO with real data
    let initial_messages: Vec<PlayerChatMessageModel> = (0..3)
        .map(|i| PlayerChatMessageModel {
            id: i.to_string(),
            name: format!("Player{}", i + 1),
            message: format! {"cat {}", i},
        })
        .collect();

    let (messages, set_messages) = create_signal(initial_messages);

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
            <input
                class="w-full p-2 border-t rounded-b-lg rounded-bl-lg"
                type="text"
                placeholder="Type your message"
                maxlength=100
            />
        </div>
    }
}
