//! How long turns take and how much they write. Run with: cargo run --release --example measure
use sevenhelms_engine::{log, solo::Solo, space::Deed};
fn main() {
    let room = serde_json::from_str(include_str!("../rooms/throne.json")).unwrap();
    let mut s = Solo::begin(&room, ed25519_dalek::SigningKey::from_bytes(&[1; 32])).unwrap();
    for (f, song) in [(2, "le lom mu leal pu"), (3, "le lom mu peal mu"), (5, "le lom mu peal mu"), (5, "le lom mu me la pu"), (6, "lo peal tu"), (0, "ma la mom pu")] { println!("{song} facing {f}: {:?} breath", s.space.world.price(6, f, song)) }
    let songs = ["lo peal tu", "ma la leip pu", "le lom mu peal mu", "leal"];
    let (t, n) = (std::time::Instant::now(), 300);
    for i in 0..n { s.act(0, if i % 3 > 0 { Deed::Rest } else { Deed::Sing { faced: 3, song: songs[i / 3 % 4].into() } }).unwrap(); }
    println!("{n} turns in {:?}, {} bytes of log, {} things, {} trees", t.elapsed(), s.log.len(), s.space.world.things.len(), s.space.world.trees.len());
    let t = std::time::Instant::now();
    let same = log::replay(&s.log).unwrap().0.state() == s.space.state();
    println!("lived again in {:?}, the same: {same}", t.elapsed());
}
