//! How many people a space can hold: each has a habit in runes that wakes as time passes. Run with: cargo run --release --example crowd
use sevenhelms_engine::world::{Ways, World};
use std::time::Instant;

const HABIT: &str = "lo pi to pi mu mu to pe pa pa mu mo pe pa pa mu pu mu mu";     // when time passes over me, I give a breath to the place
const WARY: &str = "lo pi to ma mu mu to pe pa pa mu mo pe pa pa mu pu mu mu";       // the same, but only when something touches me

fn town(people: u64, per_room: u64, habit: &str) -> (World, u64) {
    let mut w = World::new(Ways::default());
    let town = w.place(0, 4000);
    w.found(town, town, "pi me ti mu mu pi me pe ta mu mu la mu mo pe pa pa mu me pe pa pa mu pu mu mu mi mu").unwrap();     // a song that is still and short of breath gets one back
    let mut one = 0;
    for i in 0..people {
        let room = if i % per_room == 0 { one = w.place(town, 400); one } else { one };
        let who = w.add(room, true, [3, 200, 200, 0]);
        w.sing(who, who, habit).unwrap();
    }
    (w, people)
}
fn main() {
    println!("people  in a room  a turn, waking with time  a turn, waking when touched  one song");
    for (people, per_room) in [(10, 10), (100, 10), (1000, 10), (100, 100), (1000, 5)] {
        let time = |habit| {
            let (mut w, _) = town(people, per_room, habit);
            w.turn();
            let t = Instant::now();
            for _ in 0..3 { w.turn() }
            let turn = t.elapsed() / 3;
            let who = *w.things.iter().find(|t| t.1.song).unwrap().0;
            let t = Instant::now();
            w.sing(who, who, "lo peal tu").unwrap();
            (turn, t.elapsed())
        };
        let ((a, song), (b, _)) = (time(HABIT), time(WARY));
        println!("{people:6}  {per_room:9}  {a:>24.1?}  {b:>27.1?}  {song:>8.1?}");
    }
}
