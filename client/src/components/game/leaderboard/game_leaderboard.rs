use super::player_card::PlayerCard;
use crate::models::player::PlayerLeaderboardModel;
use leptos::*;

#[component]
pub fn Leaderboard() -> impl IntoView {
    // TODO with real data
    let initial_players: Vec<PlayerLeaderboardModel> = (0..9)
        .map(|i| PlayerLeaderboardModel {
            name: format!("Player{}", i),
            score: 0,
            position: i + 1,
        })
        .collect();

    let (players, set_players) = create_signal(initial_players);

    view! {
        <div class="xl:w-1/4 bg-white rounded-lg order-3 xl:order-1">
            <h2 class="text-lg font-semibold text-center p-4">
                Leaderboard
            </h2>
            <ul class="h-52 xl:h-[540px] overflow-y-auto">
                <For
                    each=players
                    key=|player| player.clone().name
                    children=move |player| {
                        view! {
                            <PlayerCard player=player/>
                        }
                    }
                />
            </ul>
        </div>

    }
}
