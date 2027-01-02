//! One person in a space of their own: they sing, and keep the log alone. Everything goes in and out as JSON,
//! so a browser, a terminal or a test can all use the same door.

use crate::log;
use crate::space::{Deed, Founding, Space, Start};
use crate::watch::Seen;
use crate::world::{Id, Ways, World};
use ed25519_dalek::SigningKey;
use serde_json::{Value, json};

pub struct Solo { key: SigningKey, pub space: Space, pub log: Vec<u8>, seen: Option<Seen>, tried: Option<Seen> }

pub fn hex(b: &[u8]) -> String { b.iter().map(|b| format!("{b:02x}")).collect() }
pub fn unhex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 > 0 || !s.is_ascii() { return None }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}
fn key(v: &Value) -> Result<SigningKey, String> {
    let k: [u8; 32] = v.as_str().and_then(unhex).and_then(|k| k.try_into().ok()).ok_or("a key is 32 bytes in hex")?;
    Ok(SigningKey::from_bytes(&k))
}
fn num(v: &Value, k: &str) -> Result<u64, String> { match &v[k] { Value::Null => Ok(0), n => n.as_u64().ok_or(format!("{k} should be a number")) } }

/// A room as its author writes it, made into a founding that one person both keeps and sings in.
pub fn founding(room: &Value, key: &SigningKey) -> Result<Founding, String> {
    let list = |k: &str| room[k].as_array().cloned().unwrap_or_default();
    let me = *key.verifying_key().as_bytes();
    Ok(Founding {
        ways: Ways { calling: room["calling"] == true, guard: room["guard"] == true, free: false, opening: num(room, "opening")?, grows: num(room, "grows")? },
        things: list("things").iter().map(|t| Ok(Start { at: num(t, "in")?, q: [num(t, "form")?, num(t, "breath")?, num(t, "rest")?, num(t, "time")?], sings: t["sings"] == true, place: t["place"] == true })).collect::<Result<_, String>>()?,
        joined: list("joined").iter().map(|j| Some((j[0].as_u64()?, j[1].as_u64()?))).collect::<Option<_>>().ok_or("joined should be pairs of places")?,
        lines: list("laws").iter().map(|l| Ok((1, num(l, "facing")?.max(1), l["song"].as_str().ok_or("a law needs a song")?.into()))).collect::<Result<_, String>>()?,
        singers: vec![(me, num(room, "you")?)],
        keepers: vec![me],
    })
}

/// The plain facts of where someone is. Any telling of the world, in words or pictures, starts from these and adds nothing to them.
/// `kinds` are phrases in runes; each thing is the first one it fits.
pub fn facts(w: &mut World, me: Id, kinds: &[String]) -> Value {
    let here = w.scope(me)[0];
    let beside = w.things[&here].joined.clone();
    let things: Vec<Value> = w.near(here).into_iter().map(|i| {
        let kind = kinds.iter().position(|k| w.ask(me, i, k) == Ok(true));
        let t = &w.things[&i];
        let seen = t.did.iter().filter(|d| w.core.signs.seen(&w.trees, **d).is_some()).count();
        let filled = if t.place { w.filled(i) } else { 0 };
        json!({
            "filled": filled, "id": i, "kind": kind, "in": t.at, "beside": beside.contains(&i), "sings": t.song, "place": t.place,
            "form": t.q[0], "breath": t.q[1], "rest": t.q[2], "time": t.q[3], "songs": t.rules.len(), "deeds": t.did.len() - seen, "seen": seen,
        })
    }).collect();
    json!({ "me": me, "here": here, "things": things })
}

impl Solo {
    pub fn begin(room: &Value, key: SigningKey) -> Result<Solo, String> {
        let written = Space::plan(&founding(room, &key)?);
        let space = Space::found(&written).map_err(|e| format!("{e:?}"))?;
        Ok(Solo { key, space, log: log::record(&written), seen: None, tried: None })
    }
    /// Lives a log again. What was never finished at its end is left off.
    pub fn resume(log: &[u8], key: SigningKey) -> Result<Solo, String> {
        let (space, end) = log::replay(log).map_err(|e| format!("{e:?}"))?;
        if !space.singers.contains_key(key.verifying_key().as_bytes()) { return Err("nobody here has that key".into()) }
        Ok(Solo { key, space, log: log[..end].to_vec(), seen: None, tried: None })
    }
    pub fn me(&self) -> Id { self.space.singers[self.key.verifying_key().as_bytes()].id }
    /// Does one thing, as a turn of its own. `now` is the clock in seconds since 1970; one that was set back doesn't stop anything.
    /// Says what went wrong, if it did, and what to add to the log.
    pub fn act(&mut self, now: u64, deed: Deed) -> Result<(Option<String>, Vec<u8>), String> {
        let signed = self.space.sign(&self.key, &deed).expect("the key was checked when this began");
        let turn = self.space.write_turn(now.max(self.space.time), &[signed], &[&self.key]);
        let done = self.space.live(&turn).map_err(|e| format!("{e:?}"))?;
        let record = log::record(&turn);
        self.log.extend(&record);
        Ok((done[0].2.as_ref().err().map(|w| w.to_string()), record))
    }
    /// The same, with everything that happens inside noted down. Only the noting is extra: the world comes out the same.
    pub fn act_seen(&mut self, now: u64, deed: Deed) -> Result<(Option<String>, Vec<u8>), String> {
        let (me, before) = (self.me(), (self.space.world.things.clone(), self.space.world.words.clone()));
        let (faced, song) = match &deed { Deed::Sing { faced, song } => (*faced, Some(song.clone())), Deed::Rest => (0, None) };
        self.space.world.notes = Some(vec![]);
        let done = self.act(now, deed);
        let world = self.space.world.clone();
        self.space.world.notes = None;
        self.space.tidy();
        let done = done?;
        self.seen = Some(Seen::new(world, before, me, faced, song, done.0.clone(), hex(&self.space.state())));
        Ok(done)
    }
}

/// Answers one request. An answer either has "error" in it, or is what was asked for.
pub fn answer(at: &mut Option<Solo>, asked: &str) -> String {
    one(at, asked).unwrap_or_else(|e| json!({ "error": e })).to_string()
}
fn one(at: &mut Option<Solo>, asked: &str) -> Result<Value, String> {
    let q: Value = serde_json::from_str(asked).map_err(|e| e.to_string())?;
    let what = q["do"].as_str().unwrap_or("");
    let begun = |s: &Solo| json!({ "space": hex(&s.space.name), "turns": s.space.turns, "state": hex(&s.space.state()), "log": hex(&s.log) });
    match what {
        "begin" => { let s = at.insert(Solo::begin(&q["room"], key(&q["key"])?)?); return Ok(begun(s)) }
        "resume" => { let s = at.insert(Solo::resume(&q["log"].as_str().and_then(unhex).ok_or("a log is bytes in hex")?, key(&q["key"])?)?); return Ok(begun(s)) }
        _ => {}
    }
    let s = at.as_mut().ok_or("nothing has begun")?;
    let all = |k: &str| q[k].as_array().into_iter().flatten().filter_map(|k| k.as_str().map(String::from)).collect::<Vec<_>>();
    let (me, faced, song) = (s.me(), num(&q, "facing")?, q["song"].as_str().unwrap_or(""));
    Ok(match what {
        "sing" | "rest" => {
            let deed = if what == "rest" { Deed::Rest } else { Deed::Sing { faced, song: song.into() } };
            let (why, record) = if q["watch"] == true { s.act_seen(num(&q, "now")?, deed)? } else { s.act(num(&q, "now")?, deed)? };
            json!({ "why": why, "add": hex(&record), "turns": s.space.turns, "state": hex(&s.space.state()) })
        }
        "look" => {
            facts(&mut s.space.world, me, &all("kinds"))
        }
        "price" => {
            let cost = s.space.world.foresee(me, faced, song);
            json!({ "breath": cost.map(|c| c.0), "stretch": cost.map_or(0, |c| c.1) })
        }
        // the same song in a copy of this world, so nothing here changes
        "try" => {
            let mut copy = Solo { key: s.key.clone(), space: s.space.clone(), log: vec![], seen: None, tried: None };
            let (why, _) = copy.act_seen(num(&q, "now")?, Deed::Sing { faced, song: song.into() })?;
            s.tried = copy.seen;
            json!({ "why": why, "turns": copy.space.turns, "state": hex(&copy.space.state()) })
        }
        // what was noted of the last song that was watched, or tried: all of it, then one run of the machine, then one step of that run
        "told" | "steps" | "step" => {
            let w = if q["tried"] == true { &mut s.tried } else { &mut s.seen }.as_mut().ok_or("nothing was watched")?;
            match what {
                "told" => w.told(&all("kinds"), &all("laws")),
                "steps" => w.steps(num(&q, "run")? as usize).ok_or("there is no such run")?,
                _ => w.step(num(&q, "run")? as usize, num(&q, "at")?).ok_or("there is no such step")?,
            }
        }
        // whether the log alone leads to the same world, lived from the start
        "check" => { let (again, _) = log::replay(&s.log).map_err(|e| format!("{e:?}"))?; json!({ "same": again.state() == s.space.state(), "turns": again.turns, "state": hex(&again.state()), "bytes": s.log.len() }) }
        _ => return Err(format!("there is nothing called {what}")),
    })
}
