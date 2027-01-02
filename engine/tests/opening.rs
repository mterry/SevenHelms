//! A new space costs its price once, holds the laws it has room for, and its room grows with time.

use sevenhelms_engine::world::{Id, Ways, Why, World};

const BREATH: usize = 1;
const ROOM: usize = 2;
const PRICE: u64 = 128;
const REST: &str = "pi me ti mu mu pi me pe ta mu mu la mu mo pe pa pa mu me pe pa pa mu pu mu mu mi mu";

/// A world with one space in it, and someone in there.
fn world(breath: u64) -> (World, Id, Id) {
    let mut w = World::new(Ways { opening: PRICE, grows: 10, ..Ways::default() });
    let r = w.place(0, 0);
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
fn laws_take_up_room_and_time_makes_more() {
    let (mut w, r, me) = world(10_000);
    w.sing(me, me, "ma la mom pu . lo mom pu").unwrap();
    let here = w.scope(me)[0];
    assert_ne!(here, r);
    // what a new space needs fits, and then some
    for law in [REST, "pi le peal mu mu peal le le pa pa mu lu mu mi mu", "pi peal ti mu mu peal pe pa pa mu mo pe pa pa mu pu mu mi mu", "pi ma la mom pu mu me la mu mi mu"] {
        w.sing(me, me, law).unwrap();
    }
    let filled = w.filled(here);
    assert!(filled > 70 && filled <= PRICE, "{filled}");
    // sooner or later one doesn't
    let more = (1..20).map(|_| w.sing(me, me, "pi leal ti mu mu leal leip pu mu mi mu")).find(|r| r.is_err());
    assert_eq!(more, Some(Err(Why::NoRoom)));
    let (full, had) = (w.filled(here), w.things[&here].q[ROOM]);
    assert!(full <= had);
    for _ in 0..200 { w.turn() }
    assert_eq!(w.things[&here].q[ROOM], had + 20);
    w.sing(me, me, "pi leal ti mu mu leal leip pu mu mi mu").unwrap();
}

#[test]
fn more_room_is_bought_one_breath_for_one() {
    let (mut w, r, me) = world(200);
    let all = w.breath();
    w.sing(me, r, "mo te pa pa pa ma mu").unwrap();      // nineteen
    assert_eq!(w.things[&r].q[ROOM], 19);
    assert!(200 - w.things[&me].q[BREATH] >= 19);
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
