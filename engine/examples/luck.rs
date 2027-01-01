//! Random singers in the throne room, to see which single songs open a way out by luck. Run with: cargo run --release --example luck
use sevenhelms_engine::{solo::founding, space::{Space, Founding}};
fn main() {
    let room = serde_json::from_str(include_str!("../rooms/throne.json")).unwrap();
    let f: Founding = founding(&room, &ed25519_dalek::SigningKey::from_bytes(&[1; 32])).unwrap();
    let start = Space::found(&Space::plan(&f)).unwrap().world;
    let words = ["lo", "le lom mu", "leal", "peal", "leip", "lial", "lem", "mom", "mo", "me", "le", "pe", "pi", "ma la", "to", "po"];
    let acts = ["mu", "pu", "lu", "tu"];
    let mut seed = 88172645463325252u64;
    let mut dice = |n: usize| { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; (seed % n as u64) as usize };
    let mut open = 0;
    let mut ways: std::collections::BTreeMap<String, u32> = Default::default();
    for _ in 0..3000 {
        let mut w = start.clone();
        let song = format!("{} {} {}", words[dice(words.len())], words[dice(words.len())], acts[dice(4)]);
        let faced = 1 + dice(5) as u64;
        let _ = w.sing(6, faced, &song);
        if !w.things[&1].joined.is_empty() { open += 1; *ways.entry(format!("{song} facing {faced}")).or_default() += 1 }
    }
    println!("of 3000 single songs, {open} opened a way");
    for (s, n) in ways { println!("  {n} {s}") }
}
