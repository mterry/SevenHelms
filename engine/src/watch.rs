//! What someone watching a song is shown: how it was read, every step the machine took, what was asked for,
//! which laws were asked and what they said, and what changed. All of it is what the engine noted while it ran, not a telling.

use crate::solo::facts;
use crate::song::{Part, Words, tokens};
use crate::tree::{LEAF, Rule, Shape, Tree};
use crate::world::{Event, Id, Note, Ran, Things, Who, Why, Wish, World};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The last thing that was sung, and everything noted on the way.
pub struct Seen { world: World, notes: Vec<Note>, before: Things, words: Words, me: Id, faced: Id, song: Option<String>, pub why: Option<String>, pub state: String }

const MOST: usize = 2000;      // pieces of a tree that fit in one picture

impl Seen {
    /// `world` is the one it happened in, afterwards, with its notes. `before` is what was there first, and the words.
    pub fn new(mut world: World, (before, words): (Things, Words), me: Id, faced: Id, song: Option<String>, why: Option<String>, state: String) -> Seen {
        Seen { notes: world.notes.take().unwrap_or_default(), world, before, words, me, faced, song, why, state }
    }
    fn runs(&self) -> impl Iterator<Item = &Ran> { self.notes.iter().filter_map(|n| match n { Note::Sang { ran, .. } | Note::Heard { ran, .. } => Some(ran), _ => None }) }

    /// A song, or a piece of one, as what it is made of.
    fn piece(&self, x: Tree) -> Value {
        let w = &self.world;
        match w.core.signs.part(&w.trees, &w.words, x, false) {
            Part::Rune(r) => json!({ "rune": r }),
            Part::Word(n) => json!({ "word": n }),
            Part::Name(n) => json!({ "name": n }),
            Part::Act(r, of) => json!({ "rune": r, "of": of.into_iter().map(|p| self.piece(p)).collect::<Vec<_>>(), "sung": self.sung(x) }),
            Part::Count(a, n) => json!({ "rune": "pa", "of": [self.piece(a)], "n": n, "sung": self.sung(x) }),
            Part::Share(a, n, m) => json!({ "rune": "pa ma", "of": [self.piece(a)], "n": n, "m": m, "sung": self.sung(x) }),
            Part::Strange => json!({}),
        }
    }
    fn sung(&self, x: Tree) -> Option<String> { self.world.core.signs.sung(&self.world.trees, &self.world.words, x) }
    /// How each line was read, rune by rune, and what was built so far after each.
    fn read(&mut self) -> Vec<Value> {
        let song = self.song.clone().unwrap_or_default();
        song.split('.').filter(|l| !l.trim().is_empty()).map(|l| {
            let mut built: Vec<Vec<Tree>> = vec![];
            let (signs, words) = (self.world.core.signs.clone(), self.words.clone());
            let end = signs.assemble_seen(&mut self.world.trees, &words, l, |n, st| { built.resize(n, vec![]); *built.last_mut().unwrap() = st.to_vec() });
            json!({ "runes": tokens(l), "built": built.iter().map(|st| st.iter().map(|x| self.piece(*x)).collect::<Vec<_>>()).collect::<Vec<_>>(), "bad": end.err().map(|z| Why::Fizzled(z).to_string()) })
        }).collect()
    }
    fn wishes(&self, w: &Option<Vec<Wish>>) -> Value {
        let who = |w: Who| match w { Who::Made => json!("new"), Who::Called(d) => json!({ "called": self.sung(d) }), Who::Thing(i) => json!(i) };
        w.as_ref().map_or(Value::Null, |w| w.iter().map(|w| {
            let quality = w.quality.map(|k| ["form", "breath", "rest", "time", "song", "stillness", "space"][k]);
            json!({ "what": w.what, "x": who(w.x), "y": who(w.y), "quality": quality, "n": w.n, "song": if w.song == LEAF { None } else { self.sung(w.song) } })
        }).collect())
    }
    fn event(&self, e: &Event) -> Value {
        let (what, x, y, words) = match *e {
            Event::Time { x, still } => (if still { "time, still" } else { "time" }, x, 0, None),
            Event::Touch(x, y) => ("touch", x, y, None),
            Event::Changed { x, seen_from, .. } => ("change", x, seen_from.unwrap_or(0), None),
            Event::Broke { by, x } => ("break", by, x, None),
            Event::Went(x, y) => ("go", x, y, None),
            Event::Rubbed { by, x, words } => ("rub", by, x, Some(words)),
            Event::Took { x, words } => ("take", x, 0, Some(words)),
            Event::Shown { x, what } => ("see", x, 0, Some(what)),
            Event::Refused(ref e) => { let mut v = self.event(e); v["refused"] = json!(true); return v }
        };
        json!({ "what": what, "x": x, "y": y, "words": words.and_then(|w| self.sung(w)) })
    }
    /// Everything in the order it happened. `laws` are songs to know a law by: one that is the same program gets its number.
    pub fn told(&mut self, kinds: &[String], laws: &[String]) -> Value {
        let lines = self.read();
        let words = self.world.words.clone();
        let signs = self.world.core.signs.clone();
        // a law is sung as words that are made to last, and what is kept is the words
        let known: BTreeMap<Tree, usize> = laws.iter().enumerate().rev().filter_map(|(i, l)| {
            let x = signs.assemble(&mut self.world.trees, &words, l).ok()?;
            Some((if let Part::Act("mu", of) = signs.part(&self.world.trees, &words, x, false) && Some(of[1]) == signs.rune("mi") { of[0] } else { x }, i))
        }).collect();
        let law = |s: &Seen, at: Id, song: Tree| json!({ "at": at, "song": s.sung(song), "known": known.get(&song), "exact": signs.exact(&s.world.trees, song) });
        // each way the world was, once
        let (mut ways, mut worlds): (Vec<Things>, Vec<Value>) = (vec![], vec![]);
        let notes = std::mem::take(&mut self.notes);
        let end = self.world.things.clone();
        let mut way = |w: &mut World, t: &Things| {
            if let Some(i) = ways.iter().rposition(|o| o == t) { return i }
            w.things = t.clone();
            worlds.push(facts(w, self.me, kinds));
            ways.push(t.clone());
            ways.len() - 1
        };
        let first = way(&mut self.world, &self.before);
        let on: Vec<(Option<usize>, usize)> = notes.iter().map(|n| match n {
            Note::Done { before, after, .. } => (Some(way(&mut self.world, before)), way(&mut self.world, after)),
            Note::Paid { after, .. } => (None, way(&mut self.world, after)),
            _ => (None, 0),
        }).collect();
        let last = way(&mut self.world, &end);
        self.world.things = end;
        let mut run = 0;
        let told: Vec<Value> = notes.iter().zip(on).map(|(n, (before, after))| {
            if matches!(n, Note::Sang { .. } | Note::Heard { .. }) { run += 1 }
            match n {
                Note::Sang { ran, wishes } => json!({ "note": "sang", "run": run - 1, "sees": ran.nums, "steps": ran.steps, "cut": ran.steps >= ran.fuel, "asked": self.wishes(wishes) }),
                Note::Heard { at, ran, event, wishes } => json!({ "note": "heard", "run": run - 1, "sees": ran.nums, "steps": ran.steps, "law": law(self, *at, ran.song), "event": self.event(event), "asked": self.wishes(wishes) }),
                Note::Done { law: l, why, held, .. } => json!({ "note": "done", "law": l.map(|(at, song)| law(self, at, song)), "before": before, "after": after, "why": why.as_ref().map(Why::to_string), "held": held }),
                Note::Late { at, song } => json!({ "note": "late", "law": law(self, *at, *song) }),
                Note::Checked { steps } => json!({ "note": "checked", "steps": steps }),
                Note::Paid { steps, given, stretch, why, .. } => json!({ "note": "paid", "steps": steps, "given": given, "stretch": stretch, "why": why.as_ref().map(Why::to_string), "after": after }),
                Note::Time => json!({ "note": "time" }),
            }
        }).collect();
        self.notes = notes;
        json!({ "me": self.me, "facing": self.faced, "song": self.song, "why": self.why, "state": self.state, "lines": lines, "worlds": worlds, "first": first, "last": last, "notes": told })
    }

    /// Every step of one run: a letter for each, for which of the five rules it was, and the piece of the song the machine was looking at, if it was one.
    pub fn steps(&mut self, run: usize) -> Option<Value> {
        let ran = self.runs().nth(run)?.clone();
        // the pieces of the song, from the whole of it down to its runes
        let (mut pieces, mut left) = (vec![], vec![ran.song]);
        while let Some(x) = left.pop() {
            if pieces.contains(&x) || pieces.len() > MOST { continue }
            pieces.push(x);
            if let Part::Act(_, of) = self.world.core.signs.part(&self.world.trees, &self.world.words, x, false) { left.extend(of.into_iter().rev()) }
            else if let Part::Count(a, _) | Part::Share(a, ..) = self.world.core.signs.part(&self.world.trees, &self.world.words, x, false) { left.push(a) }
        }
        let (mut rules, mut looks) = (String::new(), vec![]);
        let steps = self.world.trees.watch(ran.program, &[ran.song, ran.view], ran.fuel, |_, n, rule, _, x| {
            rules.push(match rule { Rule::Keep => 'k', Rule::Share => 's', Rule::Leaf => '0', Rule::Stem => '1', Rule::Fork => '2' });
            if matches!(rule, Rule::Leaf | Rule::Stem | Rule::Fork) && let Some(p) = pieces.iter().position(|p| *p == x) { looks.push(json!([n, p])) }
            true
        });
        Some(json!({ "steps": steps, "rules": rules, "looks": looks, "song": self.piece(ran.song), "pieces": pieces.iter().map(|p| self.sung(*p)).collect::<Vec<_>>() }))
    }
    /// The two trees one step is about.
    pub fn step(&mut self, run: usize, at: u64) -> Option<Value> {
        let ran = self.runs().nth(run)?.clone();
        let (signs, words) = (self.world.core.signs.clone(), self.world.words.clone());
        let mut found = None;
        self.world.trees.watch(ran.program, &[ran.song, ran.view], ran.fuel, |t, n, rule, f, x| {
            if n < at { return true }
            let draw = |x: Tree| {
                fn draw(t: &crate::tree::Trees, x: Tree, deep: u64, name: &dyn Fn(Tree) -> Option<String>) -> Value {
                    if x == LEAF { return json!([]) }
                    if let Some(n) = name(x) { return json!(n) }
                    if deep == 0 { return Value::Null }
                    match t.shape(x) {
                        Shape::Leaf => json!([]),
                        Shape::Stem(a) => json!([draw(t, a, deep - 1, name)]),
                        Shape::Fork(a, b) => json!([draw(t, a, deep - 1, name), draw(t, b, deep - 1, name)]),
                    }
                }
                let name = |x: Tree| if x == ran.song { Some("the song".into()) } else if x == ran.view { Some("what it sees".into()) } else if x == ran.program { Some("the rules of song".into()) } else { signs.sung(t, &words, x).filter(|s| s.len() < 40) };
                draw(t, x, 4, &name)
            };
            found = Some(json!({ "at": n, "rule": format!("{rule:?}").to_lowercase(), "f": draw(f), "x": draw(x) }));
            false
        });
        found
    }
}
