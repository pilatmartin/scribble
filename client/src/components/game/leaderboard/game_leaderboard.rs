use crate::{
    constants::{DEFAULT_ID, SIGNAL_ACCESS_ERROR},
    types::{LeaderboardUpdateMessageSignal, PlayerJoinedMessageSignal},
};

use super::player_card::PlayerCard;
use common::models::player::PlayerLeaderboardModel;
use leptos::*;

#[component]
pub fn Leaderboard() -> impl IntoView {
    let (players, set_players) = create_signal::<Vec<PlayerLeaderboardModel>>(Vec::new());
    let (my_id, set_my_id) = create_signal(DEFAULT_ID.to_string());

    let (leaderboard_update_message, _) =
        use_context::<LeaderboardUpdateMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if let Some(leaderboard_update_message) = leaderboard_update_message.get() {
            let mut players = leaderboard_update_message.players;
            players.sort_by(|a, b| b.score.cmp(&a.score));

            set_players.set(players);
        }
    });

    let (player_joined_message, _) =
        use_context::<PlayerJoinedMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if let Some(player_joined_message) = player_joined_message.get() {
            if my_id.get() == DEFAULT_ID {
                set_my_id.set(player_joined_message.player_id);
            }
        }
    });

    view! {
        <div class="flex-1 order-3 bg-white rounded-lg xl:max-w-xs xl:w-1/2 xl:order-1 xl:h-[664px] shadow-tile">
            <h2 class="text-4xl text-center text-primary">Leaderboard</h2>
            <ul class="p-2 overflow-y-auto xl:h-[620px]">
                <For
                    each=players
                    key=|player| format!("{}_{}_{}", &player.position, &player.id, &player.score)
                    children=move |player| {
                        view! { <PlayerCard player=player my_id=Some(my_id)/> }
                    }
                />

            </ul>
        </div>
    }
}
