# The Seven Helms engine, step 1

A shared world made of songs. This step is one space, one person and no network: the log, the state, the place where songs run, and tests for all of it. The throne room runs on it.

Nothing in the engine knows what fire, a wall or a death is. Those are songs, kept in `rooms/` and `cases/` as data, and read by programs that are data too (`core/core.cbor`).

Materials are the same. Mud is water that holds a stone (`leal leip mu`), a plant is mud that holds a life, steam is fire that holds water. A room's `kinds` only give such things a name, a look and a line of prose; the first one that fits is used.

## How it works

1. **A founding** says what a space is made of: its things, its laws in runes, who sings there and who keeps the log. Its fingerprint is the space's name.
2. **A turn** is a list of signed songs in order, then a moment of time. Keepers sign it, and it names the turn before it, the fingerprint of the world it starts from, and the time. Time never goes back, and songs never see it.
3. **The state** is only what the turns lead to. Everyone who lives through the same log gets the same world, bit for bit, or finds out at the next turn.
4. **A song** runs as a program on a tree machine with a step limit. It is shown what is near, and asks for changes. The engine applies all of them or none. 1,024 steps cost one breath.

| File | What it does |
| --- | --- |
| `src/tree.rs` | The machine: runs trees, counts steps, can stop half way and be written down |
| `src/song.rs` | Turns a sung line into a tree |
| `src/core.rs` | Loads the programs that say what songs mean |
| `src/world.rs` | The things in a space, what a song sees, and applying what it asks for |
| `src/space.rs` | Foundings and turns, and checking them |
| `src/log.rs` | The log as bytes and as a file, and living it again |
| `src/sign.rs` | Signatures |
| `src/watch.rs` | What someone looking inside a song is shown: how it was read, each step, each law asked, what changed |
| `src/solo.rs`, `src/web.rs` | One person playing alone, and the door a browser uses |
| `core/` | The model of the language in Python, and the script that records what it does |

## What a space costs

Opening a space takes one price, `opening` in the room's file: 128 breath here, out of a new singer's 200. All of it goes into the new space, as its breath and as its room. That room is for songs: a space holds that many breaths of song between one turn and the next. A song too great for what is left still works, and stretches the space for good. Its singer gives the space one breath more for each breath of room that was missing. Whole breaths a song gives away, such as the price of a space or of a law, take no room, and neither do laws that answer to time.

Every law costs a breath for each of its runes, in any space. The space keeps that breath, and its room grows by as much, so laws bring their own room, take none from songs, and always fit. Founders pay nothing. Room can also be bought, one breath for one, and every `grows` turns each space gains one by itself. When a space's own law opens a way or adds a law, that space pays. `used` on a space is the steps of song it has held this turn.

Where `opening` is 0, spaces are free and hold any number of laws.

## Use cases

Each file in `cases/` is one thing a person should be able to do: the space it happens in, and the spells that do it, with what each costs and leaves behind. `tests/cases.rs` plays it, and the page shows the same file as a list of things to try. A song that works is written in the player's spell book. A new use case is a new file, and the old ones keep being played, so the world grows without starting again.

## Inside a song

"See inside the song" on the page takes any song apart: the runes as they are read, every step of the machine, what the song asked for, each law that was asked and what it said, and what changed. While you write, the song runs in a copy of the world, and after you sing, it shows what was noted while the real one ran. The engine only notes things down when asked to. `tests/watch.rs` checks that noting changes no world and no cost, and that every step paid for is one that is shown. The lines of the story are written beforehand in the room's file, and are picked by what changed.

## Standards

CBOR in its deterministic form (RFC 8949), COSE signatures (RFC 9052) with Ed25519 (RFC 8032, RFC 9864), BLAKE3 fingerprints, WebAssembly.

## Try it

    cargo test                                  # everything
    cargo run --release --example measure       # how long turns take
    cargo run --release --example luck          # what random singers stumble on
    cargo run --release --example crowd         # how many people with habits a space can hold
    web/build.sh && python3 -m http.server -d web/dist

The browser build needs `rustup target add wasm32-unknown-unknown`.

## How it is checked

- `tests/matches_the_model.rs` replays programs, songs and turns recorded from the language's own model, including random ones. Answers, step counts and the whole state have to match.
- `tests/log.rs` cuts the log short, changes bytes, drops and moves turns, forges and repeats songs, and plays the throne room to its way out.
- `tests/cases.rs` plays every use case as it is written, and then lives its log again.
- `tests/browser.cjs` plays the page in a real browser and compares its world with the one the native engine makes from the same songs.
- After a change to the model, run `python3 core/export.py` and commit what it writes. The automatic checks fail if that was forgotten.

## Not here yet

- **Other people.** Turns can already need several keepers and hold several people's songs, but nothing sends them anywhere.
- **Chance**, which the language can't ask for yet.
- **Arriving.** Everyone who sings in a space is named in its founding.
- **A database.** The log is one file, or the browser's own storage, and a space is rebuilt from it each time it opens.
- **A settled language.** The programs in `core/` are a proposal. A space writes down which ones it was founded on, so changing them makes new spaces and never changes old ones, and an old space needs the engine it was founded on.
