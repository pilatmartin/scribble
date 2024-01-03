# PV281 - Scribble

## Description
Create a web game inspired by scribble.io. In the game, players compete by guessing and drawing given words. Players take turns in the given role. The guesser sees the drawing of the drawing player on the screen in real time and tries to guess the word it represents as quickly as possible before the time limit expires. Points are also awarded to the drawer based on how many people guess the word. The person with the most points accumulated in a given number of rounds wins.

| Team Member       | Uco    |
| ----------------- | ------ |
| Martin Pilát      | 514067 |
| Tomáš Štucka      | 514484 |
| Dominik Borbuliak | 514127 |
| Adam Krídl        | 492892 |

## Project Setup

### Rust Toolchain
`rustup toolchain install nightly`

`rustup default nightly`

`rustup target add wasm32-unknown-unknown`

`cargo install trunk`


### Tailwind
`npm install -D tailwindcss`

### Run
To run the app and build the CSS simultaneously, you have to edit the **Trunk.toml** command based on your CLI.
If met with **Access is denied error** on Windows, add exclusion to windows defender as mentioned in [this link](https://github.com/rust-lang/cargo/issues/11544#issuecomment-1491691403).

`trunk serve --open`
