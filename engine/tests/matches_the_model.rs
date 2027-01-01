//! The engine must do exactly what the language's model does, step for step. The recordings are made by core/export.py.

use serde_json::Value;
use sevenhelms_engine::tree::{End, Lines, Run, Tree, Trees};
use sevenhelms_engine::world::{Sung, Ways, World};

fn load(name: &str) -> Value { serde_json::from_slice(&std::fs::read(format!("tests/golden/{name}.json")).unwrap()).unwrap() }
fn n(v: &Value) -> u64 { v.as_u64().unwrap_or_else(|| panic!("a number, not {v}")) }
fn all(v: &Value) -> &Vec<Value> { v.as_array().unwrap() }

/// The recorded trees, as the bytes the engine would read them from.
fn lines(v: &Value) -> Lines {
    let mut w = sevenhelms_engine::cbor::Writer::default();
    w.list(all(v).len());
    for l in all(v) { w.list(all(l).len()); for x in all(l) { w.num(n(x)); } }
    Lines::from(&mut sevenhelms_engine::cbor::Reader::new(&w.0)).unwrap()
}
fn keep(t: &mut Trees, book: &Value) -> Vec<Tree> { all(&book["trees"]).iter().map(|l| t.read(&lines(l)).unwrap()).collect() }

#[test]
fn the_machine_gives_the_same_answers_in_the_same_steps() {
    let book = load("machine");
    let mut t = Trees::default();
    let trees = keep(&mut t, &book);
    for (i, r) in all(&book["runs"]).iter().enumerate() {
        let (f, x, fuel, steps) = (trees[n(&r[0]) as usize], trees[n(&r[1]) as usize], n(&r[2]), n(&r[3]));
        let answer = r[4].as_u64().map(|a| trees[a as usize]);
        assert_eq!(t.run(f, &[x], fuel), (answer, steps), "run {i}");
        // stop half way, write the whole run down as a tree, read it back, and carry on
        let mut a = Run::new(f, x, fuel);
        if a.go(&mut t, Some(steps / 2)) == End::Paused {
            let look = a.look(&mut t);
            let written = t.lines(look);
            let mut t2 = Trees::default();
            let look = t2.read(&written).unwrap();
            let mut b = Run::back(&mut t2, look, a.steps, fuel).unwrap();
            b.go(&mut t2, None);
            assert_eq!(b.steps, steps, "run {i}, paused");
            assert_eq!(b.answer().map(|b| t2.lines(b)), answer.map(|a| t.lines(a)), "run {i}, paused");
        }
    }
}

/// A recorded world in the engine's own written form, so that reading one is tested too.
fn world(v: &Value, trees: &[Lines]) -> World {
    let mut w = sevenhelms_engine::cbor::Writer::default();
    let yes = |k: &str| v[k].as_bool().unwrap() as u64;
    w.list(4).num(yes("calls") | yes("guard") << 1 | yes("free") << 2).num(n(&v["next"])).list(all(&v["words"]).len());
    for x in all(&v["words"]) { w.list(2).text(x[0].as_str().unwrap()); trees[n(&x[1]) as usize].write(&mut w) }
    w.list(all(&v["things"]).len());
    for t in all(&v["things"]) {
        w.list(15).num(n(&t[0])).num(n(&t[1])).list(4);
        for q in all(&t[2]) { w.num(n(q)); }
        w.yes(t[3].as_bool().unwrap()).yes(t[10].as_bool().unwrap()).yes(t[5].as_bool().unwrap()).num(n(&t[7])).list(all(&t[6]).len());
        for j in all(&t[6]) { w.num(n(j)); }
        w.list(all(&t[4]).len());
        for r in all(&t[4]) { w.list(4).num(n(&r[1])).num(n(&r[2])).num(n(&r[3])); trees[n(&r[0]) as usize].write(&mut w) }
        w.list(all(&t[8]).len());
        for d in all(&t[8]) { trees[n(d) as usize].write(&mut w) }
        w.list(all(&t[9]).len());
        for d in all(&t[9]) { w.list(2).num(n(&d[1])); trees[n(&d[0]) as usize].write(&mut w) }
        w.num(n(&t[11])).list(t[12].as_u64().iter().len());
        if let Some(d) = t[12].as_u64() { trees[d as usize].write(&mut w) }
        match &t[13] {
            Value::Null => { w.list(0); }
            Value::Array(l) => { w.list(2).num(0).list(l.len()); for x in l { w.num(n(&x[0]) * 2 + x[1].as_bool().unwrap() as u64); } }
            d => { w.list(1); trees[n(d) as usize].write(&mut w) }
        }
        w.list(all(&t[14]).len());
        for d in all(&t[14]) { w.list(4).num(n(&d[1])).yes(d[2].as_bool().unwrap()).num(n(&d[3])); trees[n(&d[0]) as usize].write(&mut w) }
    }
    World::from(&mut sevenhelms_engine::cbor::Reader::new(&w.0)).unwrap()
}

fn replay(name: &str) {
    let book = load(name);
    let trees: Vec<Lines> = all(&book["trees"]).iter().map(lines).collect();
    let mut wrong = vec![];
    for (i, o) in all(&book["ops"]).iter().enumerate() {
        let (mut w, want) = (world(&o["before"], &trees), world(&o["after"], &trees));
        let a = &o["args"];
        let s = |k: usize| a[k].as_str().unwrap();
        let (ok, why) = match o["op"].as_str().unwrap() {
            "sing" => { let r = w.sing(n(&a[0]), n(&a[1]), s(2)); (Value::Bool(r.is_ok()), r.err().map_or(String::new(), |e| e.to_string())) }
            "law" => { let r = w.found(n(&a[0]), n(&a[0]), s(1)); (Value::Bool(r.is_ok()), r.err().map_or(String::new(), |e| e.to_string())) }
            "ask" => (Value::Bool(w.ask(n(&a[0]), n(&a[1]), s(2)).unwrap()), String::new()),
            "price" => (w.price(n(&a[0]), n(&a[1]), s(2)).into(), String::new()),
            _ => { w.turn(); (Value::Null, String::new()) }
        };
        let felt = w.felt.clone().flatten().map_or(Value::Null, |f| match f.capacity { None => serde_json::json!({ "costs": f.costs, "enough": f.enough }), Some(c) => serde_json::json!({ "costs": f.costs, "capacity": c }) });
        if o["op"] == "sing" && felt != o["felt"] { wrong.push(format!("{name} {i}: {a}\n  wanted to feel {}\n  felt {felt}", o["felt"])) }
        let same_why = o["result"] != Value::Bool(false) || o["why"] == why.as_str();
        if ok != o["result"] || !same_why || w.steps != n(&o["steps"]) && o["op"] != "price" || w.things != remap(&want, &w) || w.fingerprint() != want.fingerprint() {
            wrong.push(format!("{name} {i}: {} {a}\n  wanted {} '{}' in {} steps\n  got    {ok} '{why}' in {} steps\n  wanted {:?}\n  got    {:?}", o["op"], o["result"], o["why"], o["steps"], w.steps, want.things, w.things));
        }
    }
    assert!(wrong.is_empty(), "{} of {} differ\n{}", wrong.len(), all(&book["ops"]).len(), wrong[..wrong.len().min(3)].join("\n"));
}
/// The same things, with rule trees numbered as they are in another world.
fn remap(w: &World, to: &World) -> std::collections::BTreeMap<u64, sevenhelms_engine::world::Thing> {
    let (mut things, mut t) = (w.things.clone(), to.trees.clone());
    let mut same = |x: &mut Tree| *x = t.read(&w.trees.lines(*x)).unwrap();
    for x in things.values_mut() {
        for r in &mut x.rules { same(&mut r.song) }
        for d in &mut x.did { same(d) }
        for d in &mut x.borne { same(&mut d.0) }
        for h in &mut x.heard { same(&mut h.words) }
        if let Some(d) = &mut x.was { same(d) }
        if let Some(Sung::As(d)) = &mut x.sung { same(d) }
    }
    things
}

#[test]
fn every_test_of_the_language_comes_out_the_same() { replay("scenarios") }
#[test]
fn so_do_random_songs_in_random_rooms() { replay("wild") }

#[test]
fn the_first_song_comes_out_the_same() { replay("first_song") }

/// The First Song in runes is the proof of the world: each proved step claims something the world denies before it and confirms after it.
#[test]
fn the_first_song_proves_what_it_says() {
    let song: Value = serde_json::from_slice(&std::fs::read("core/model/first_song.json").unwrap()).unwrap();
    let mut w = World::new(Ways { calling: true, ..Ways::default() });
    w.words.clear();                // every word has to be named by the song itself
    let (place, first, mut teller) = (1, 2, 2);
    let mut told = all(&song["recording"]).iter();
    let mut proved = vec![];
    for beat in all(&song["lines"]) {
        let b = n(&beat[0]);
        let lights = |w: &World| w.things.iter().filter(|(i, t)| t.q[1] > 0 && t.q[0] == 0 && !t.song && !t.place && w.things.values().any(|u| u.at == **i)).count();
        let people = |w: &World| w.things.values().filter(|t| t.song).count();
        let (lit, many) = (lights(&w), people(&w));
        // a trial is sung in a copy of the world, so asking changes nothing
        let claim = |w: &World, teller: u64| -> Option<bool> {
            let mut w = w.clone();
            Some(match b {
                9 => w.things.clone().keys().any(|i| *i != place && w.ask(teller, *i, "le pi mu pe la mu") == Ok(true)),
                13 => {
                    let p = w.add(place, true, [3, 9, 9, 0]);
                    let _ = w.sing(teller, p, "lo le lom mu lu");
                    w.things[&p].q[0] == 3
                }
                16 => people(&w) >= many + 7,
                22 => w.things.contains_key(&6) && w.ask(teller, 6, "pe le la mu") == Ok(true),
                24 => {
                    let before = w.next;
                    let _ = w.sing(teller, place, "ma la le pi mu pe la mu le me pe mu mu mu pu");
                    !(w.things.len() >= 2 && w.things.get(&(before + 1)).is_some_and(|t| t.at == before))
                }
                28 => !w.things[&first].song,
                43 => lights(&w) > lit,
                _ => return None,
            })
        };
        let before = claim(&w, teller);
        for _ in 0..n(&beat[1]) {
            let mut c = told.next().unwrap();
            while c[0] != "sing" {
                let q = &c[1];
                if c[0] == "place" { assert_eq!(w.place(0, n(q)), n(&c[2])) }
                else {
                    teller = w.add(n(&q["at"]), true, [n(&q["le"]), n(&q["pe"]), n(&q["te"]), 0]);
                    let t = w.things.get_mut(&teller).unwrap();
                    (t.busy, t.sung) = (false, Some(Sung::Left(vec![(0, true), (4, true), (1, true)])));
                    assert_eq!(teller, n(&c[2]));
                }
                c = told.next().unwrap();
            }
            assert_eq!(w.sing(n(&c[1]), n(&c[2]), c[3].as_str().unwrap()).is_ok(), c[4] == true, "step {b}: {}", c[3]);
        }
        let after = claim(&w, teller);
        if !before.unwrap_or(false) && after == Some(true) { proved.push(b) }
    }
    assert!(told.next().is_none());
    assert_eq!(proved, [9, 13, 16, 24, 28, 43], "the water of 22 had already burnt, in 7");
}

#[test]
fn a_world_reads_back_as_it_was_written() {
    let mut w = World::new(Ways::default());
    let r = w.place(0, 4000);
    let me = w.add(r, true, [3, 200, 200, 0]);
    w.sing(me, me, "lo peal tu").unwrap();
    let mut b = sevenhelms_engine::cbor::Writer::default();
    w.write(&mut b);
    let back = World::from(&mut sevenhelms_engine::cbor::Reader::new(&b.0)).unwrap();
    assert_eq!(back.fingerprint(), w.fingerprint());
}
