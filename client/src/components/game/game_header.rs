use std::{ops::Add, time::Duration};

use crate::{
    constants::{SIGNAL_ACCESS_ERROR, TURN_DURATION},
    models::game::TurnData,
    types::TurnStartMessageSignal,
};
use leptos::*;
use rand::seq::IteratorRandom;

#[component]
pub fn GameHeader() -> impl IntoView {
    let (turn_data, set_turn_data) = create_signal(TurnData::default());
    let (hint, set_hint) = create_signal("".to_string());
    let (hint_interval, set_hint_interval) = create_signal(None);
    let (turn_timer, set_turn_timer) = create_signal(TURN_DURATION.as_secs());
    let (turn_interval, set_turn_interval) = create_signal(None);

    let (turn_start_message, _) =
        use_context::<TurnStartMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    let reveal_hint = move || {
        let position = hint
            .get()
            .char_indices()
            .filter(|(_, c)| *c == '_')
            .map(|(i, _)| i)
            .choose(&mut rand::thread_rng())
            .unwrap_or(0);

        let mut new_hint = hint.get();
        new_hint.replace_range(
            position..position + 1,
            turn_data
                .get()
                .word
                .chars()
                .nth(position)
                .expect("Position should be from interval of 0 to length of word.")
                .to_string()
                .as_str(),
        );

        set_hint.set(new_hint);
    };

    let subtract_turn_timer = move || {
        if turn_timer.get() > 0 {
            set_turn_timer.set(turn_timer.get() - 1);
        }
    };

    create_effect(move |_| {
        if let Some(turn_start_data) = turn_start_message.get() {
            set_turn_data.set(TurnData::new(
                turn_start_data.clone().word,
                turn_start_data.drawing,
                turn_start_data.round,
            ));

            set_hint.set(
                turn_start_data
                    .clone()
                    .word
                    .chars()
                    .map(|c| if c.is_whitespace() { c } else { '_' })
                    .collect(),
            );

            set_hint_interval.set(Some(set_interval_with_handle(
                reveal_hint,
                // Turn duration / word length + 3
                TURN_DURATION
                    .div_f32(hint.get_untracked().len() as f32)
                    .add(Duration::from_secs(3)),
            )));

            set_turn_interval.set(Some(set_interval_with_handle(
                subtract_turn_timer,
                Duration::from_secs(1),
            )))
        }
    });

    // TODO: clear intervals on turn end

    view! {
        <div class="flex justify-between bg-white rounded-lg p-2 font-semibold">
            <p>Round {turn_data.get_untracked().round}</p>
            <Show
                when=move || turn_data.get().drawing
                fallback=move || {
                    view! {
                        <p>Guess: {hint.get()}</p>
                        <p>Time: {turn_timer()}</p>
                    }
                }
            >

                <p>Draw: {turn_data.get().word}</p>
                <p>Time: {turn_timer()}</p>
            </Show>
        </div>
    }
}
