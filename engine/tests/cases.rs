//! Every use case in `cases/` is played as it is written: each spell is sung, costs what it says and leaves what it says,
//! and the log alone leads to the same world. The page shows the same file as the spell book and the list of things to try.

use sevenhelms_engine::log::replay;
use sevenhelms_engine::solo::Solo;
use sevenhelms_engine::space::Deed;
use sevenhelms_engine::world::Id;
use ed25519_dalek::SigningKey;
use serde_json::Value;

/// What is here and fits a phrase, leaving out the singer and the spaces.
fn fits(s: &mut Solo, phrase: &str) -> Vec<Id> {
    let (me, w) = (s.me(), &mut s.space.world);
    let here = w.scope(me)[0];
    let near = w.near(here);
    near.into_iter().filter(|i| *i != me && !w.things[i].place && w.ask(me, *i, phrase) == Ok(true)).collect()
}

#[test]
fn every_use_case_plays_as_it_is_written() {
    let mut files: Vec<_> = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/cases")).unwrap().map(|f| f.unwrap().path()).collect();
    files.sort();
    assert!(!files.is_empty());
    for file in files {
        let case: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        let mut s = Solo::begin(&case["space"], SigningKey::from_bytes(&[7; 32])).unwrap();
        for spell in case["spells"].as_array().unwrap() {
            let at = format!("{}: {}", file.display(), spell["name"]);
            let (me, song) = (s.me(), spell["song"].as_str().unwrap());
            let faced = spell["facing"].as_str().map_or(0, |f| *fits(&mut s, f).first().unwrap_or_else(|| panic!("{at}: there is no {f} to face")));
            let had = s.space.world.things[&me].q[1];
            let (why, _) = s.act(1, Deed::Sing { faced, song: song.into() }).unwrap();
            assert_eq!(why, None, "{at}");
            if let Some(costs) = spell["costs"].as_u64() { assert_eq!(had - s.space.world.things[&me].q[1], costs, "{at}: the cost") }
            if let Some(room) = spell["room"].as_u64() { let w = &s.space.world; assert_eq!(w.things[&w.scope(me)[0]].q[2], room, "{at}: the room for songs") }
            for (phrase, many) in spell["then"].as_object().unwrap() { assert_eq!(fits(&mut s, phrase).len() as u64, many.as_u64().unwrap(), "{at}: how many are {phrase}") }
        }
        let (again, end) = replay(&s.log).unwrap();
        assert_eq!((again.state(), end), (s.space.state(), s.log.len()), "{}: living it again", file.display());
    }
}
