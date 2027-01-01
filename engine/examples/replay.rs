//! Sings a list of songs in the throne room with a known key, and prints the world it leads to. tests/browser.cjs compares it with the page.
//! Each argument is what is faced, a colon and the song, or just "rest".
use sevenhelms_engine::{solo::{Solo, hex}, space::Deed};
fn main() {
    let room = serde_json::from_str(include_str!("../rooms/throne.json")).unwrap();
    let mut s = Solo::begin(&room, ed25519_dalek::SigningKey::from_bytes(&[7; 32])).unwrap();
    for a in std::env::args().skip(1) {
        let deed = a.split_once(':').map_or(Deed::Rest, |(f, song)| Deed::Sing { faced: f.parse().unwrap(), song: song.into() });
        s.act(0, deed).unwrap();
    }
    println!("{}", hex(&s.space.state()));
}
