//! A new space costs its price once, and its room is for songs. Every law pays for the room that holds it, and room grows with time.

use sevenhelms_engine::world::{Id, Ways, Why, World};

const BREATH: usize = 1;
const ROOM: usize = 2;
const PRICE: u64 = 128;
const HOLD: u64 = 100;
const UNIT: u64 = 1024;
const WATER: &str = "ma la leal pu";
const HARD: &str = "pi leal ti mu mu leal leip pu mu mi mu";
const REST: &str = "pi me ti mu mu pi me pe ta mu mu la mu mo pe pa pa mu me pe pa pa mu pu mu mu mi mu";

/// A world with one space in it, and someone in there.
fn world(breath: u64) -> (World, Id, Id) {
    let mut w = World::new(Ways { opening: PRICE, grows: 10, ..Ways::default() });
    let r = w.place(0, 0);
    w.things.get_mut(&r).unwrap().q[ROOM] = HOLD;
    let me = w.add(r, true, [3, breath, 200, 0]);
    (w, r, me)
}

#[test]
fn a_new_space_costs_its_price_and_keeps_it() {
    let (mut w, r, me) = world(200);
    let all = w.breath();
    assert_eq!(w.price(me, me, "ma la mom pu"), Some(PRICE));
    w.sing(me, me, "ma la mom pu").unwrap();
    let new = w.things[&r].joined[0];
    assert_eq!((w.things[&new].q[BREATH], w.things[&new].q[ROOM], w.things[&me].q[BREATH]), (PRICE, PRICE, 200 - PRICE));
    assert_eq!(w.breath(), all, "breath was made or lost");
    // and who can't pay it opens nothing, and keeps the price
    assert_eq!(w.sing(me, me, "ma la mom pu"), Err(Why::NotEnoughBreath));
    assert_eq!((w.things[&r].joined.len(), w.things[&me].q[BREATH]), (1, 200 - PRICE));
}

#[test]
fn a_thing_that_is_a_space_costs_the_same() {
    for song in ["ma la leip mo mu pu", "ma la mo pu"] {
        let (mut w, _, me) = world(200);
        w.sing(me, me, song).unwrap();
        let new = w.things.values().filter(|t| t.place).last().unwrap();
        assert_eq!(new.q[ROOM], PRICE, "{song}");
        assert!(200 - w.things[&me].q[BREATH] >= PRICE, "{song}");
    }
}

#[test]
fn every_law_pays_for_its_own_room() {
    let (mut w, _, me) = world(10_000);
    w.sing(me, me, "ma la mom pu . lo mom pu").unwrap();
    let here = w.scope(me)[0];
    for law in [REST, "pi le peal mu mu peal le le pa pa mu lu mu mi mu", "pi ma la mom pu mu me la mu mi mu", HARD, HARD] {
        let (all, full, air, room, mine) = (w.breath(), w.filled(here), w.things[&here].q[BREATH], w.things[&here].q[ROOM], w.things[&me].q[BREATH]);
        w.sing(me, me, law).unwrap();
        let (size, gone) = (w.filled(here) - full, mine - w.things[&me].q[BREATH]);
        assert!(size > 5 && gone >= size && gone < size + 40, "{law}: {gone} breath for {size} runes");
        assert_eq!((w.breath(), w.things[&here].q[BREATH], w.things[&here].q[ROOM]), (all, air + gone, room + size), "{law}");
    }
    assert_eq!(w.things[&here].q[ROOM], PRICE + w.filled(here));
}

#[test]
fn who_cannot_pay_for_a_law_adds_none() {
    let (mut w, r, me) = world(20);
    let all = w.breath();
    assert_eq!(w.sing(me, me, REST), Err(Why::NotEnoughBreath));
    assert_eq!((w.things[&r].rules.len(), w.things[&r].q[ROOM], w.breath()), (0, HOLD, all));
    // a founder pays nothing, and a law that is refused makes no room
    w.things.get_mut(&me).unwrap().q[BREATH] = 200;
    w.found(r, r, "pi mo mi pu mu me la mu mi mu").unwrap();
    assert_eq!(w.things[&r].q[ROOM], HOLD + w.filled(r));
    assert_eq!(w.sing(me, me, REST), Err(Why::Held));
    assert_eq!(w.things[&r].q[ROOM], HOLD + w.filled(r));
    assert!(200 - w.things[&me].q[BREATH] < 10);
}

#[test]
fn a_song_too_great_for_a_space_stretches_it() {
    let (mut w, r, me) = world(200);
    w.things.get_mut(&r).unwrap().q[ROOM] = 3;
    assert_eq!(w.hold(me), 3 * UNIT);
    let all = w.breath();
    // the first songs fit, and each leaves less room for the next
    let (mut fit, mut left, mut room) = (0, w.hold(me), 3);
    while w.things[&r].q[ROOM] == 3 {
        let mine = w.things[&me].q[BREATH];
        w.sing(me, me, WATER).unwrap();
        let wide = w.things[&r].q[ROOM] - 3;
        if wide == 0 { fit += 1; assert!(w.hold(me) < left); left = w.hold(me) }
        // the song that doesn't fit is paid as ever, and its singer pays the room on top
        else { assert!(mine - w.things[&me].q[BREATH] > wide); room += wide }
        assert_eq!(w.breath(), all);
    }
    assert!(fit == 1 && room > 3, "{fit} fit, then {room}");
    // the space stays as wide as it was sung
    w.turn();
    assert_eq!((w.hold(me), w.things[&r].q[ROOM]), (room * UNIT, room));
    // the same song costs less once it fits
    let (mut small, mut wide) = (w.clone(), w.clone());
    small.things.get_mut(&r).unwrap().q[ROOM] = 0;
    wide.things.get_mut(&r).unwrap().q[ROOM] = 50;
    let paid = [&mut small, &mut wide].map(|w| { let had = w.things[&me].q[BREATH]; w.sing(me, me, WATER).unwrap(); (had - w.things[&me].q[BREATH], w.things[&r].q[ROOM]) });
    assert_eq!((paid[0].0 - paid[1].0, paid[1].1), (paid[0].1, 50));
}

#[test]
fn who_cannot_pay_to_stretch_a_space_sings_nothing() {
    for breath in 1..12 {
        let (mut w, r, me) = world(breath);
        w.things.get_mut(&r).unwrap().q[ROOM] = 1;
        let (count, sung) = (w.things.len(), w.sing(me, me, WATER));
        assert_eq!(w.breath(), breath);
        match sung {
            Ok(()) => assert!(w.things.len() > count && w.things[&r].q[ROOM] > 1 && w.hold(me) < UNIT),
            Err(ref why) => assert_eq!((why, w.things.len(), w.things[&r].q[ROOM], w.things[&me].q[BREATH]), (&Why::OutOfBreath, count, 1, 0), "with {breath} breath"),
        }
        assert_eq!(sung.is_ok(), breath > 3, "with {breath} breath");
    }
}

#[test]
fn laws_and_whole_breaths_take_no_song_from_a_space() {
    let (mut w, r, me) = world(1_000);
    let fresh = w.hold(me);
    // a space costs 128 breath, but singing it is short
    w.sing(me, me, "ma la mom pu").unwrap();
    assert!(fresh - w.hold(me) < UNIT);
    // a law brings its own room, so the next turn has as much room for songs as before
    w.sing(me, me, HARD).unwrap();
    w.turn();
    assert_eq!((w.hold(me), w.things[&r].rules.len()), (fresh, 1));
}

#[test]
fn room_grows_with_time_alone() {
    let (mut w, r, me) = world(200);
    w.sing(me, me, "ma la mom pu").unwrap();
    let new = w.things[&r].joined[0];
    let all = w.breath();
    for _ in 0..200 { w.turn() }
    assert_eq!((w.things[&new].q[ROOM], w.things[&r].q[ROOM], w.things[&me].q[ROOM], w.breath()), (PRICE + 20, HOLD + 20, 200, all));
}

#[test]
fn more_room_is_bought_one_breath_for_one() {
    let (mut w, r, me) = world(200);
    w.things.get_mut(&r).unwrap().q[ROOM] = 9;
    let all = w.breath();
    w.sing(me, r, "mo te pa pa pa ma mu").unwrap();      // nineteen
    assert_eq!(w.things[&r].q[ROOM], 19);
    assert!(200 - w.things[&me].q[BREATH] >= 10);
    assert_eq!(w.breath(), all);
}

#[test]
fn the_price_can_be_rested_back() {
    let (mut w, r, me) = world(200);
    w.sing(me, me, "ma la mom pu . lo mom pu").unwrap();
    w.sing(me, me, REST).unwrap();
    let (new, had, all) = (w.scope(me)[0], w.things[&me].q[BREATH], w.breath());
    assert!(new != r && had < 200 - PRICE);
    for _ in 0..51 { w.turn() }
    // the first turn isn't rest, because of the song just sung
    assert_eq!(w.things[&me].q[BREATH], had + 50);
    assert_eq!(w.breath(), all);
}
