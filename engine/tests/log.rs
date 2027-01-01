//! The log is the world: whoever has it has everything, and nobody can change it unseen.

use ed25519_dalek::SigningKey;
use serde_json::{Value, json};
use sevenhelms_engine::log::{Book, Broken, record, records, replay};
use sevenhelms_engine::sign;
use sevenhelms_engine::solo::{Solo, answer, facts, founding, hex};
use sevenhelms_engine::space::{Deed, Founding, No, Space};
use sevenhelms_engine::world::{Ways, World};

fn key(n: u8) -> SigningKey { SigningKey::from_bytes(&[n; 32]) }
fn public(k: &SigningKey) -> [u8; 32] { *k.verifying_key().as_bytes() }
fn room() -> Value { serde_json::from_str(include_str!("../rooms/throne.json")).unwrap() }
fn sing(faced: u64, song: &str) -> Deed { Deed::Sing { faced, song: song.into() } }
fn played() -> Solo {
    let mut s = Solo::begin(&room(), key(1)).unwrap();
    for d in [sing(3, "le lom mu peal mu"), Deed::Rest, sing(5, "lo peal tu"), sing(2, "le lom mu leal pu"), sing(0, "nonsense"), sing(0, "lo mom pu"), Deed::Rest] { s.act(9, d).unwrap(); }
    s
}

#[test]
fn living_a_log_again_leads_to_the_same_world() {
    let s = played();
    let (again, end) = replay(&s.log).unwrap();
    assert_eq!((again.state(), again.turns, end), (s.space.state(), 7, s.log.len()));
}
#[test]
fn sweeping_out_old_trees_changes_nothing() {
    let (mut a, mut b) = (played().space, played().space);
    a.sweep();
    assert!(a.world.trees.len() < b.world.trees.len());
    for d in [sing(4, "le lom mu peal mu"), Deed::Rest, sing(0, "ma la leip pu")] {
        let t = a.write_turn(9, &[a.sign(&key(1), &d).unwrap()], &[&key(1)]);
        a.live(&t).unwrap();
        b.live(&t).unwrap();
        assert_eq!(a.state(), b.state());
    }
}
#[test]
fn a_write_cut_short_anywhere_loses_only_itself() {
    let s = played();
    let (all, _) = records(&s.log).unwrap();
    let last = all.last().unwrap().0;
    for cut in last..s.log.len() { assert_eq!(records(&s.log[..cut]).unwrap().1, last) }
    let mut padded = s.log[..last + 20].to_vec();
    padded.truncate(last);
    padded.extend([0; 50]);
    assert_eq!(replay(&padded).unwrap().0.turns, 6);
}
#[test]
fn a_changed_byte_is_always_noticed() {
    let s = played();
    let honest = s.space.state();
    let first = records(&s.log).unwrap().0[1].0;
    for i in (0..s.log.len()).step_by(7) {
        let mut l = s.log.clone();
        l[i] ^= 4;
        match replay(&l) {
            Err(_) => {}
            // the founding decides the space's name. Changed from the start it is another space, and no turn of this one fits it
            Ok((space, _)) => panic!("byte {i} of {} (turns from {first}): {} turns, same state {}", l.len(), space.turns, space.state() == honest),
        }
    }
}
#[test]
fn turns_cannot_be_dropped_or_moved() {
    let s = played();
    let parts: Vec<&[u8]> = records(&s.log).unwrap().0.iter().map(|r| r.1).collect();
    let join = |which: &[usize]| which.iter().flat_map(|i| record(parts[*i])).collect::<Vec<u8>>();
    for which in [&[0, 2, 3][..], &[0, 1, 1], &[0, 2, 1], &[0, 1, 3]] { assert!(matches!(replay(&join(which)), Err(Broken::Turn { no: No::OutOfPlace, .. })), "{which:?}") }
    assert!(replay(&join(&[0, 1, 2])).is_ok());
    assert_eq!(replay(&[]).err(), Some(Broken::Empty));
}
#[test]
fn a_file_keeps_it_and_mends_a_torn_end() {
    let dir = std::env::temp_dir().join(format!("seven-helms-{}", std::process::id()));
    let _ = std::fs::remove_file(&dir);
    let written = Space::plan(&founding(&room(), &key(1)).unwrap());
    let mut space = Space::found(&written).unwrap();
    let mut book = Book::begin(&dir, &written).unwrap();
    assert!(Book::begin(&dir, &written).is_err(), "never writes over a log");
    let go = |space: &mut Space, book: &mut Book, d: Deed| { let t = space.write_turn(9, &[space.sign(&key(1), &d).unwrap()], &[&key(1)]); space.live(&t).unwrap(); book.add(&t).unwrap() };
    go(&mut space, &mut book, sing(0, "ma la leip pu"));
    drop(book);
    let good = std::fs::read(&dir).unwrap();
    std::fs::write(&dir, [&good[..], &record(b"half a turn")[..13]].concat()).unwrap();
    let (mut book, mut again) = Book::open(&dir).unwrap();
    assert_eq!(again.state(), space.state());
    assert_eq!(std::fs::read(&dir).unwrap(), good);
    go(&mut again, &mut book, Deed::Rest);
    drop(book);
    assert_eq!(Book::open(&dir).unwrap().1.state(), again.state());
    std::fs::remove_file(&dir).unwrap();
}

/// Three singers and four keepers: what networking will need, tested without any.
fn shared() -> Space {
    let mut f: Founding = founding(&room(), &key(1)).unwrap();
    f.singers.push((public(&key(2)), 5));
    f.keepers = (1..=4).map(|n| public(&key(n))).collect();
    Space::found(&Space::plan(&f)).unwrap()
}
#[test]
fn more_than_two_thirds_of_the_keepers_sign() {
    let s = shared();
    assert_eq!(s.enough(), 3);
    let with = |ks: &[u8]| { let ks: Vec<_> = ks.iter().map(|n| key(*n)).collect(); s.clone().live(&s.write_turn(9, &[], &ks.iter().collect::<Vec<_>>())).err() };
    assert_eq!(with(&[1, 2, 3]), None);
    assert_eq!(with(&[1, 2]), Some(No::TooFewKeepers));
    assert_eq!(with(&[1, 2, 3, 9]), Some(No::TooFewKeepers), "a stranger's signature counts against it");
}
#[test]
fn only_the_singer_sings_and_only_once() {
    let mut s = shared();
    let ks = [key(1), key(2), key(3)];
    let ks: Vec<_> = ks.iter().collect();
    assert!(s.sign(&key(3), &Deed::Rest).is_none(), "a keeper without a singer");
    let (a, b) = (s.sign(&key(1), &sing(5, "le lom mu leip pu")).unwrap(), s.sign(&key(2), &Deed::Rest).unwrap());
    let before = s.state();
    let refused = |s: &Space, deeds: &[Vec<u8>]| s.clone().live(&s.write_turn(9, deeds, &ks)).err();
    assert_eq!(refused(&s, &[a.clone(), a.clone()]), Some(No::Repeated));
    let mut forged = a.clone();
    *forged.last_mut().unwrap() ^= 1;
    assert!(matches!(refused(&s, &[forged]), Some(No::Bad(_))));
    let t = s.write_turn(9, &[a.clone(), b], &ks);
    s.live(&t).unwrap();
    assert_ne!(s.state(), before);
    assert_eq!(refused(&s, &[a]), Some(No::Repeated));
    assert_eq!(s.live(&t).err(), Some(No::OutOfPlace));
}
#[test]
fn one_space_does_not_take_songs_from_another() {
    let (a, mut b) = (shared(), Solo::begin(&room(), key(1)).unwrap().space);
    let t = b.write_turn(9, &[a.sign(&key(1), &Deed::Rest).unwrap()], &[&key(1)]);
    assert_eq!(b.live(&t).err(), Some(No::OutOfPlace));
}
#[test]
fn time_only_goes_forward_and_songs_never_see_it() {
    let (mut a, mut b) = (shared(), shared());
    let ks = [key(1), key(2), key(3)];
    let ks: Vec<_> = ks.iter().collect();
    a.live(&a.write_turn(1000, &[], &ks)).unwrap();
    b.live(&b.write_turn(2000, &[], &ks)).unwrap();
    assert_eq!(a.world.fingerprint(), b.world.fingerprint());
    assert_ne!(a.state(), b.state());
    assert_eq!(a.live(&a.write_turn(999, &[], &ks)).err(), Some(No::BackInTime));
    assert!(a.live(&a.write_turn(1000, &[], &ks)).is_ok());
    let mut s = Solo::begin(&room(), key(1)).unwrap();
    for now in [50, 20] { s.act(now, Deed::Rest).unwrap(); }
    assert_eq!(s.space.time, 50, "a clock that was set back");
}
#[test]
fn keepers_whose_state_differs_find_out_at_the_next_turn() {
    let (a, mut b) = (shared(), shared());
    b.world.things.get_mut(&2).unwrap().q[1] += 1;
    assert_eq!(b.live(&a.write_turn(9, &[], &[&key(1), &key(2), &key(3)])).err(), Some(No::OtherState));
}
#[test]
fn a_founding_that_makes_no_sense_is_refused() {
    let bad = |change: fn(&mut Founding)| { let mut f = founding(&room(), &key(1)).unwrap(); change(&mut f); Space::found(&Space::plan(&f)).is_err() };
    assert!(!bad(|_| {}));
    assert!(bad(|f| f.things.clear()));
    assert!(bad(|f| f.things[1].at = 9));
    assert!(bad(|f| f.joined.push((1, 3))));
    assert!(bad(|f| f.singers[0].1 = 2));
    assert!(bad(|f| f.things[0].place = false));
    assert!(bad(|f| f.things[5].place = true));
    assert!(bad(|f| f.keepers.clear()));
    assert!(bad(|f| f.keepers.push(f.keepers[0])));
    assert!(bad(|f| f.lines.push((1, 1, "lo lo lo".into()))));
    assert!(bad(|f| f.things[1].q[1] = u64::MAX));
}
#[test]
fn bytes_from_strangers_never_crash_it() {
    let s = played();
    let mut seed = 7u64;
    let mut dice = |n: usize| { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; (seed % n as u64) as usize };
    let (founding, turn) = { let r = records(&s.log).unwrap().0; (r[0].1.to_vec(), r[1].1.to_vec()) };
    for _ in 0..3000 {
        for good in [&founding, &turn] {
            let mut x = good.clone();
            for _ in 0..1 + dice(4) { let i = dice(x.len()); x[i] = dice(256) as u8 }
            x.truncate(1 + dice(x.len()));
            let _ = (sign::open_together("seven helms: a turn", &x), records(&x));
            if good.len() == founding.len() { let _ = Space::found(&x); } else { let _ = s.space.clone().live(&x); }
        }
    }
}

#[test]
fn the_throne_room_can_be_left() {
    let mut s = Solo::begin(&room(), key(1)).unwrap();
    let total = s.space.world.breath();
    let kinds = ["lem", "peal", "leal", "leip", "mom"].map(String::from);
    let see = |s: &mut Solo| facts(&mut s.space.world, 6, &kinds);
    assert_eq!(s.act(9, sing(0, "lo mom pu")).unwrap().0.as_deref(), Some("nothing here answers"), "there is no way out yet");
    assert_eq!(see(&mut s)["things"][0]["kind"], json!(1), "the torch burns");
    assert_eq!(s.act(9, sing(2, "le lom mu leal pu")).unwrap().0, None);
    let now = see(&mut s);
    assert_eq!(now["things"][0]["kind"], json!(2), "the torch is water");
    assert!(now["things"].as_array().unwrap().iter().any(|t| t["beside"] == true), "a way opened");
    assert_eq!(s.act(9, sing(0, "lo mom pu")).unwrap().0, None);
    assert_ne!(see(&mut s)["here"], json!(1), "out");
    assert_eq!(s.space.world.breath(), total, "no breath is ever made or lost");
}
#[test]
fn knowing_the_song_for_a_path_is_not_enough() {
    let mut s = Solo::begin(&room(), key(1)).unwrap();
    for song in ["ma la mom pu", "ma la mom pu. lo mom pu", "le lom mu pi le lom mu peal lu mu ma la mom pu mu mu"] {
        s.act(9, sing(0, song)).unwrap();
        s.act(9, sing(0, "lo mom pu")).unwrap();
        let w = &s.space.world;
        assert!(w.things[&1].joined.is_empty() && w.things[&6].at == 1, "{song} got out");
    }
    assert!(s.space.world.things[&6].q[1] < 200, "and trying costs breath");
}
#[test]
fn the_prisoner_can_follow() {
    let mut f = founding(&room(), &key(1)).unwrap();
    f.singers.push((public(&key(2)), 5));
    let mut s = Space::found(&Space::plan(&f)).unwrap();
    for (k, d) in [(1, sing(2, "le lom mu leal pu")), (1, sing(0, "lo mom pu")), (2, sing(0, "lo mom pu"))] {
        let t = s.write_turn(9, &[s.sign(&key(k), &d).unwrap()], &[&key(1)]);
        assert_eq!(s.live(&t).unwrap()[0].2, Ok(()));
    }
    assert_eq!(s.world.things[&5].at, s.world.things[&6].at);
    assert_ne!(s.world.things[&5].at, 1);
}
/// What the room's own file calls the thing with this number.
fn called(s: &mut Solo, id: u64) -> String {
    let room = room();
    let kinds: Vec<String> = room["kinds"].as_array().unwrap().iter().map(|k| k["rune"].as_str().unwrap().into()).collect();
    let seen = facts(&mut s.space.world, 6, &kinds);
    let t = seen["things"].as_array().unwrap().iter().find(|t| t["id"] == json!(id)).unwrap();
    t["kind"].as_u64().map_or("nothing with a name".into(), |k| room["kinds"][k as usize]["noun"].as_str().unwrap().into())
}
fn fresh(s: &mut Solo) { s.space.world.things.get_mut(&6).unwrap().q[1] = 200 }
#[test]
fn every_material_can_be_sung_from_nothing() {
    let room = room();
    for k in room["kinds"].as_array().unwrap() {
        let mut s = Solo::begin(&room, key(1)).unwrap();
        let done = s.space.world.sing(6, 0, &format!("ma la {} pu", k["rune"].as_str().unwrap()));
        assert_eq!(done, Ok(()), "{}", k["noun"]);
        assert_eq!(called(&mut s, 7), k["noun"].as_str().unwrap());
    }
}
#[test]
fn one_material_becomes_another_step_by_step() {
    for path in [
        &[("ma la leal pu", "water"), ("le lom mu leal leip mu pu", "mud"), ("le lom mu pe mu", "plant"), ("le lom mu pi mu", "tree"), ("le lom mu peal mu", "heap of embers"), ("", "dust")][..],
        &[("ma la leal leip mu pi mu pu", "clay"), ("le lom mu leal leip mu pi mu peal mu pu", "glowing clay"), ("", "brick")],
        &[("ma la leip peal mu pu", "glowing stone"), ("", "pumice")],
        &[("ma la peal leal mu pu", "steam"), ("", "mist")],
    ] {
        let mut s = Solo::begin(&room(), key(1)).unwrap();
        for (i, (song, want)) in path.iter().enumerate() {
            fresh(&mut s);
            if !song.is_empty() { assert_eq!(s.space.world.sing(6, if i > 0 { 7 } else { 0 }, song), Ok(()), "{song}") }
            s.space.world.turn(); // every action ends a turn
            assert_eq!(called(&mut s, 7), *want, "after {song}");
        }
    }
}
#[test]
fn a_new_fire_is_seen_before_it_fades_and_the_torch_burns_down() {
    let mut s = Solo::begin(&room(), key(1)).unwrap();
    s.act(9, sing(0, "ma la peal leal mu pu")).unwrap();
    assert_eq!(called(&mut s, 7), "steam");
    s.act(9, Deed::Rest).unwrap();
    assert_eq!(called(&mut s, 7), "mist");
    for _ in 0..60 { s.act(9, Deed::Rest).unwrap(); }
    assert_eq!(called(&mut s, 2), "air", "the torch has burned out");
}
#[test]
fn stone_does_not_wake_by_itself_but_can_be_woken() {
    let mut s = Solo::begin(&room(), key(1)).unwrap();
    let rest = |s: &mut Solo| for _ in 0..5 { s.act(9, Deed::Rest).unwrap(); };
    let prisoner = |s: &Solo| { let t = &s.space.world.things[&5]; (t.q, t.song) };
    for wake in ["le lom mu lem pu", "le lom mu pi la pu"] {
        s.act(9, sing(5, "le lom mu leip pu")).unwrap();
        rest(&mut s);
        assert_eq!(prisoner(&s), ([3, 0, 200, 1], true), "still stone, with the song still in it");
        assert_eq!(s.act(9, sing(5, wake)).unwrap().0, None);
        rest(&mut s);
        let (q, song) = prisoner(&s);
        assert!(song && q[1] > 1, "a person who rests again, after {wake}: {q:?}");
        s.space.world.things.get_mut(&5).unwrap().q = [3, 200, 200, 0];
    }
}
#[test]
fn someone_with_no_breath_left_still_rests() {
    let mut s = Solo::begin(&room(), key(1)).unwrap();
    s.space.world.things.get_mut(&6).unwrap().q[1] = 1;
    for _ in 0..5 { s.act(9, Deed::Rest).unwrap(); }
    assert_eq!(s.space.world.things[&6].q[1], 5);
}
#[test]
fn the_browser_s_door_does_the_same() {
    let (mut at, k) = (None, hex(&[1; 32]));
    let mut ask = |q: Value| serde_json::from_str::<Value>(&answer(&mut at, &q.to_string())).unwrap();
    assert!(ask(json!({ "do": "rest" }))["error"].is_string());
    let begun = ask(json!({ "do": "begin", "room": room(), "key": k }));
    let mut log = begun["log"].as_str().unwrap().to_string();
    let felt = ask(json!({ "do": "sing", "facing": 2, "song": "le lom mu leal pu mi to mu mu" }));
    log += felt["add"].as_str().unwrap();
    let sung = ask(json!({ "do": "sing", "facing": 2, "song": "le lom mu leal pu" }));
    assert!(sung["why"].is_null() && sung["felt"].is_null());
    let (costs, left) = (felt["felt"]["costs"].as_u64().unwrap(), |a: &Value| a["things"].as_array().unwrap().iter().find(|t| t["id"] == 6).unwrap()["breath"].as_u64().unwrap());
    assert!(costs > 0 && left(&ask(json!({ "do": "look" }))) < 200 - costs, "{felt}");
    log += sung["add"].as_str().unwrap();
    assert_eq!(ask(json!({ "do": "check" }))["same"], json!(true));
    let again = ask(json!({ "do": "resume", "log": log, "key": k }));
    assert_eq!((&again["state"], &again["turns"]), (&sung["state"], &json!(2)));
    assert!(ask(json!({ "do": "resume", "log": log, "key": hex(&[2; 32]) }))["error"].is_string());
    for odd in ["", "{}", "[]", "{\"do\":\"sing\",\"facing\":-1}", "{\"do\":\"begin\"}", "{\"do\":\"resume\",\"log\":\"é0\"}"] { answer(&mut None, odd); }
}

#[test]
fn nobody_takes_a_life_and_misses_the_mark_by_being_tired() {
    let room = room();
    let mark = room["laws"].as_array().unwrap().iter().find(|l| l["says"].as_str().unwrap().contains("remembered")).unwrap()["song"].as_str().unwrap();
    let mut landed = [0, 0];
    // `owe` is steps of an earlier song that don't yet make a whole breath
    for (breath, owe) in (1..=40).flat_map(|b| (0..1024).step_by(128).map(move |o| (b, o))) {
        let mut w = World::new(Ways::default());
        let r = w.place(0, 4000);
        w.found(r, r, mark).unwrap();
        let (a, b) = (w.add(r, true, [3, breath, 200, 0]), w.add(r, true, [3, 200, 200, 0]));
        w.things.get_mut(&a).unwrap().owe = owe;
        let all = w.breath();
        let sung = w.sing(a, b, "le lom mu me la pu").is_ok();
        assert_eq!(!w.things[&b].song, sung, "with {breath} breath");
        assert_eq!(!w.things[&a].did.is_empty(), sung, "with {breath} breath and {owe} steps owed: a life and its mark come together or not at all");
        assert_eq!(w.breath(), all);
        landed[sung as usize] += 1;
    }
    assert!(landed[0] > 0 && landed[1] > 0);
}

/// The world is songs. If the engine ever speaks of fire or stone, a rule has slipped into it.
#[test]
fn the_engine_names_no_thing_of_the_world() {
    for f in std::fs::read_dir("src").unwrap() {
        let f = f.unwrap().path();
        for line in std::fs::read_to_string(&f).unwrap().lines() {
            let code = line.split("//").next().unwrap().to_lowercase();
            for word in ["fire", "stone", "water", "mud", "torch", "throne", "ward", "death", "kill"] {
                assert!(!code.split(|c: char| !c.is_alphabetic()).any(|w| w == word), "{}: {line}", f.display());
            }
        }
    }
}
#[test]
fn words_on_a_thing_come_off_and_the_thing_stays() {
    let mut s = Solo::begin(&room(), key(1)).unwrap();
    let form = |s: &Solo| s.space.world.things[&5].q[0];
    let whole = form(&s);
    let fire = |s: &mut Solo| { let now = form(s); s.act(9, sing(5, "le lom mu peal mu")).unwrap(); now - form(s) };
    s.act(9, sing(5, "le lom mu peal tu")).unwrap();
    assert_eq!((fire(&mut s), s.space.world.things[&5].rules.len()), (0, 1));
    s.act(9, sing(5, "lo le lom mu leal tu lu")).unwrap();
    assert_eq!(s.space.world.things[&5].rules.len(), 1, "only the same words break them");
    s.act(9, sing(5, "lo le lom mu peal tu lu")).unwrap();
    assert_eq!((form(&s), s.space.world.things[&5].rules.len()), (whole, 0));
    assert_eq!(fire(&mut s), 1);
}
#[test]
fn the_throne_room_takes_no_new_laws() {
    let mut s = Solo::begin(&room(), key(1)).unwrap();
    let laws = s.space.world.things[&1].rules.len();
    for song in ["pi peal leal mu mu ma la leip pu mu mi mu", "mo peal tu", "pi mo mi pu mu me la mu mi mu"] {
        s.act(9, sing(0, song)).unwrap();
        assert_eq!(s.space.world.things[&1].rules.len(), laws, "{song}");
    }
    s.act(9, sing(0, "lo peal tu")).unwrap();
    assert_eq!(s.space.world.things[&6].rules.len(), 1, "a ward on yourself is another matter");
}
#[test]
fn nobody_can_sing_the_breath_out_of_a_room() {
    let mut s = Solo::begin(&room(), key(1)).unwrap();
    let all = |s: &Solo| s.space.world.things.values().map(|t| t.q[1]).sum::<u64>();
    let before = all(&s);
    for song in ["mo leal pu", "te mo leal pu mu", "mo pe la pu"] { s.act(9, sing(0, song)).unwrap(); assert_eq!(all(&s), before, "{song}"); }
    assert!(s.space.world.things[&1].q[1] >= 4000);
}
#[test]
fn only_what_is_true_can_be_shown() {
    let mut s = Solo::begin(&room(), key(1)).unwrap();
    let (law, kill) = ("pi ma la mom pu mu me la mu", "peal ma lu");
    let knows = |s: &Solo, i: u64| s.space.world.things[&i].did.len();
    s.act(9, sing(5, &format!("le lom mu {kill} to mu pu"))).unwrap();
    assert_eq!(knows(&s, 5), 0, "nobody can show what never happened");
    s.act(9, sing(5, &format!("le lom mu {law} to mu pu"))).unwrap();
    assert_eq!((knows(&s, 5), knows(&s, 6)), (1, 0), "the room's own law is there for anyone to point at");
    s.act(9, sing(0, &format!("lo {law} to mu pu"))).unwrap();
    assert_eq!(knows(&s, 6), 1);
    let now = facts(&mut s.space.world, 6, &[]);
    let me = now["things"].as_array().unwrap().iter().find(|t| t["id"] == 6).unwrap();
    assert_eq!((me["deeds"].as_u64(), me["seen"].as_u64()), (Some(0), Some(1)), "having seen it isn't having done it");
}
