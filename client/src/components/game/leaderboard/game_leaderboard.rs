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
        <div class="order-3 bg-white rounded-lg xl:w-1/4 xl:order-1">
            <h2 class="p-4 text-lg font-semibold text-center">Leaderboard</h2>
            <ul class="h-52 xl:h-[540px] overflow-y-auto">
                <For
                    each=players
                    key=|player| format!("{}_{}_{}", &player.position, &player.id, &player.score)
                    children=move |player| {
                        view! { <PlayerCard player=player my_id=my_id/> }
                    }
                />

            </ul>
        </div>
    }
}
