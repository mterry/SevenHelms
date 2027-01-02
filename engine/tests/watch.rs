//! What someone is shown of a song is what really happened, and showing it changes nothing.

use ed25519_dalek::SigningKey;
use serde_json::{Value, json};
use sevenhelms_engine::solo::{Solo, answer};

fn rooms() -> Vec<(Value, Vec<String>)> {
    let read = |f: &str| -> Value { serde_json::from_str(&std::fs::read_to_string(format!("{}/{f}", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap() };
    let case = read("cases/01-sing-something-into-being.json");
    let sung = case["spells"].as_array().unwrap().iter().map(|s| s["song"].as_str().unwrap().into()).collect();
    let more = ["le lom mu leal pu", "ma la peal pu", "le lom mu leip pu . le lom mu leal pu", "me lom mu ma la pu", "lo peal tu", "ma la mom pu", "leal leal", "pi peal mu", "le lom mu lu", "lo pa pa pa mu",
        "pi peal leal pu mu leip mi mu", "peal le la pu", "mep leal pu", "mo pi leal mu me la mu mi mu pu", "leal leip mu pe mu"];
    vec![(case["space"].clone(), sung), (read("rooms/throne.json"), more.map(String::from).to_vec())]
}
fn ask(s: &mut Option<Solo>, q: Value) -> Value {
    let a: Value = serde_json::from_str(&answer(s, &q.to_string())).unwrap();
    assert!(a["error"].is_null(), "{q}: {a}");
    a
}
fn begin(room: &Value) -> Option<Solo> { Some(Solo::begin(room, SigningKey::from_bytes(&[1; 32])).unwrap()) }

#[test]
fn watching_changes_nothing_and_shows_what_happened() {
    let (mut worked, mut refused, mut laws) = (0, 0, 0);
    for (room, songs) in rooms() {
        for facing in 0..6 {
            let (mut plain, mut seen) = (begin(&room), begin(&room));
            for (i, song) in songs.iter().enumerate() {
                let q = |what: &str| json!({ "do": what, "now": 100 + i, "facing": facing, "song": song, "watch": what == "sing", "kinds": ["leal", "peal", "leip"], "laws": [] });
                let before = plain.as_ref().unwrap().space.state();
                let tried = ask(&mut seen, q("try"));
                let told_first = ask(&mut seen, json!({ "do": "told", "tried": true, "kinds": ["leal", "peal", "leip"], "laws": [] }));
                assert_eq!(seen.as_ref().unwrap().space.state(), before, "trying {song} changed something");
                let steps = |s: &Option<Solo>| s.as_ref().unwrap().space.world.steps;
                let was = (steps(&plain), steps(&seen));
                let a = ask(&mut plain, json!({ "do": "sing", "now": 100 + i, "facing": facing, "song": song }));
                let b = ask(&mut seen, q("sing"));
                assert_eq!((&a, &a["state"], &a["why"]), (&b, &tried["state"], &tried["why"]), "{song}");
                assert_eq!(steps(&plain) - was.0, steps(&seen) - was.1, "{song}");
                let told = ask(&mut seen, q("told"));
                assert_eq!(told, told_first, "{song}");
                assert_eq!(told["state"], a["state"]);
                // the last world shown is the one that is there, and the first is the one that was
                let now = ask(&mut seen, q("look"));
                assert_eq!(told["worlds"][told["last"].as_u64().unwrap() as usize], now, "{song}");
                let notes = told["notes"].as_array().unwrap();
                // every step that was paid for is one that is shown
                let song_over = notes.iter().position(|n| n["note"] == "paid");
                if let Some(end) = song_over.filter(|_| a["why"].is_null()) {
                    let steps: u64 = notes[..end].iter().filter(|n| n["note"] != "done").map(|n| n["steps"].as_u64().unwrap_or(0)).sum();
                    assert_eq!(steps, notes[end]["steps"].as_u64().unwrap(), "{song}: {notes:#?}");
                    worked += 1;
                } else { refused += 1 }
                for n in notes.iter().filter(|n| !n["run"].is_null()) {
                    let run = ask(&mut seen, json!({ "do": "steps", "run": n["run"] }));
                    assert_eq!((&run["steps"], run["rules"].as_str().unwrap().len() as u64), (&n["steps"], n["steps"].as_u64().unwrap()), "{song}");
                    let last = ask(&mut seen, json!({ "do": "step", "run": n["run"], "at": n["steps"].as_u64().unwrap() - 1 }));
                    assert_eq!(last["at"].as_u64().unwrap() + 1, n["steps"].as_u64().unwrap());
                    laws += (n["note"] == "heard") as u32;
                }
            }
        }
    }
    println!("{worked} worked, {refused} didn't, {laws} laws asked");
    assert!(worked > 60 && refused > 20 && laws > 200);
}

#[test]
fn a_line_is_read_a_rune_at_a_time() {
    let (room, _) = &rooms()[0];
    let mut s = begin(room);
    ask(&mut s, json!({ "do": "try", "song": "ma la leal pu . ma pu" }));
    let told = ask(&mut s, json!({ "do": "told", "tried": true }));
    let line = &told["lines"][0];
    assert_eq!(line["runes"], json!(["ma", "la", "leal", "pu"]));
    let nothing = json!({ "rune": "la", "of": [{ "rune": "ma" }], "sung": "ma la" });
    assert_eq!(line["built"], json!([[{ "rune": "ma" }], [nothing], [nothing, { "word": "leal" }], [{ "rune": "pu", "of": [nothing, { "word": "leal" }], "sung": "ma la leal pu" }]]));
    assert!(told["lines"][1]["bad"].is_string());
    // it couldn't be read, so nothing ran
    assert!(told["notes"].as_array().unwrap().iter().all(|n| n["note"] != "sang"));
}
