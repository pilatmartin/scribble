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

`npm install` in client folder

### Run server

`cargo run` in server folder

See [usage of modified server](#with-existing-deployed-server).

### Run client

`trunk serve --open` in client folder

## How to use

### With modified server
Use the approach described above.

### With existing (deployed) server
Copy `.env.default` file, e.g. `cp .env.default .env` and run:

`trunk serve --open` in client folder.
