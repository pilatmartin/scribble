use common::models::player::PlayerLeaderboardModel;
use leptos::*;

#[component]
pub fn PlayerCard(
    player: PlayerLeaderboardModel,
    my_id: Option<ReadSignal<String>>,
) -> impl IntoView {
    let player_clone = player.clone();

    let style = match player.position {
        1 => "border-gold text-gold",
        2 => "border-silver text-silver",
        3 => "border-bronze text-bronze",
        _ => "border-primary text-primary",
    };

    create_effect(move |_| logging::log!("{}", player.position));

    view! {
        <li
            class=format!("flex gap-2 p-2 mb-2 border-2 rounded-lg last:mb-0 {}", style)
            class=(
                "bg-highlight",
                move || my_id.is_some_and(|my_id| my_id.get() == player_clone.id),
            )
        >

            <span class=format!("text-4xl before:content-['#'] {}", style)>{player.position}</span>
            <p class="w-auto mr-auto text-3xl text-black truncate leading-2">{player.name}</p>
            <p class="text-3xl leading-2 after:content-['pts'] text-black">{player.score}</p>
        </li>
    }
}
