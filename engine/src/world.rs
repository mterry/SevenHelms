//! What stands around the core: the things in a space, what each song may see, and applying what it asks for, all or nothing.
//! It knows amounts, places and who may move breath. It names no material, creature or law, because those are songs.

use crate::cbor::{Bad, Reader, Writer};
use crate::core::Core;
use crate::song::{Says, Words, spelled};
use crate::tree::{LEAF, Lines, Tree, Trees};
use std::collections::{BTreeMap, VecDeque};

/// A thing's lasting number in its space. 0 is nobody.
pub type Id = u64;
/// Steps in one breath.
pub const UNIT: u64 = 1024;
/// The most steps one rule may take.
const RULE_FUEL: u64 = 1 << 20;
/// Nobody has the breath for a law that takes longer than this to read.
const READING: u64 = 1 << 20;
/// The most happenings one song or one moment of time may set off.
const CHAIN: usize = 400;

pub const FORM: usize = 0;
pub const BREATH: usize = 1;
pub const REST: usize = 2;
pub const TIME: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule { pub song: Tree, pub by: Id, waits_for: u64,
    /// For a law, whom its singer faced when they sang it, or 0.
    at: Id,
    exact: u64 }

/// What a thing was last said to be: a phrase, or only the qualities that are left of one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sung { As(Tree), Left(Says) }

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Thing {
    /// The place it's in, or 0 for a place that's in none.
    pub at: Id,
    /// Form, breath, rest and time.
    pub q: [u64; 4],
    /// Whether it can sing.
    pub song: bool,
    /// Whether things can be in it. A place holds breath and has no form, and yet it's no fire.
    pub place: bool,
    pub rules: Vec<Rule>,
    /// Whether anything happened to it since time last passed.
    pub busy: bool,
    pub joined: Vec<Id>,
    /// Steps it has used that don't yet make a whole breath.
    pub owe: u64,
    /// Deeds it is remembered for. Each really happened, and nothing takes one away.
    pub did: Vec<Tree>,
    /// Deeds done to it, and who did them.
    pub borne: Vec<(Tree, Id)>,
    /// The thing this is a piece of, or 0, and how that, and what broke it, were then.
    pub from: Id,
    pub was: Option<Tree>,
    /// What it was sung as. Nothing for what was never sung, which goes by its amounts.
    pub sung: Option<Sung>,
    /// What it was told. It need not be so.
    pub heard: Vec<Heard>,
}

/// Something someone was told: the words, who said them, whether they knew otherwise when they did, and the space it was said of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Heard { pub words: Tree, pub who: Id, pub knew: bool, pub of: Id }

/// How a thing was: where, how much of each, whether it could sing, what it had done, the places beside it, and what it was sung as.
type Was = (Id, [u64; 4], bool, Vec<Tree>, Vec<Id>, Option<Sung>);

#[derive(Clone, Debug)]
/// Something that happened. A way between two places changes both, so each end hears of the other, and `seen_from` says which end that is.
/// What a law refused never happened, but that someone tried did.
pub enum Event { Time { x: Id, still: bool }, Touch(Id, Id), Changed { x: Id, was: Option<Was>, seen_from: Option<Id> }, Broke { by: Id, x: Id }, Went(Id, Id), Rubbed { by: Id, x: Id, words: Tree }, Took { x: Id, words: Tree }, Shown { x: Id, what: Tree }, Refused(Box<Event>),
    /// A song spoke of this, and there was none.
    Missing(Id),
    /// Breath given, by `x`.
    Gave { x: Id, to: Id, n: u64 },
    /// Someone was told something, and someone learnt that what `who` told them isn't so.
    Told { x: Id, what: Tree }, Better { x: Id, what: Tree, who: Id, knew: bool } }

impl Event {
    /// The thing isn't as it was. How it was is filled in when the whole line is done.
    fn changed(x: Id) -> Event { Event::Changed { x, was: None, seen_from: None } }
    fn at_both_ends(a: Id, b: Id) -> [Event; 2] { [(b, a), (a, b)].map(|(x, from)| Event::Changed { x, was: None, seen_from: Some(from) }) }
    fn kind(&self) -> u64 { match self { Event::Time { .. } => 0, Event::Touch(..) => 1, Event::Changed { .. } => 2, Event::Broke { .. } => 3, Event::Went(..) => 6, Event::Refused(_) => 7, Event::Rubbed { .. } => 8, Event::Took { .. } => 9, Event::Shown { .. } => 10, Event::Missing(_) => 11, Event::Gave { .. } => 12, Event::Told { .. } => 13, Event::Better { .. } => 14 } }
    /// What happened, or what would have.
    fn itself(&self) -> &Event { if let Event::Refused(e) = self { e } else { self } }
    /// Whom it happened to or through.
    fn first(&self) -> Id { match *self.itself() { Event::Time { x, .. } | Event::Changed { x, .. } | Event::Touch(x, _) | Event::Went(x, _) | Event::Took { x, .. } | Event::Shown { x, .. } | Event::Missing(x) | Event::Gave { x, .. } | Event::Told { x, .. } | Event::Better { x, .. } => x, Event::Broke { by, .. } | Event::Rubbed { by, .. } => by, Event::Refused(_) => 0 } }
    fn second(&self) -> Option<Id> { match *self.itself() { Event::Touch(_, y) | Event::Went(_, y) => Some(y), Event::Broke { x, .. } | Event::Rubbed { x, .. } => Some(x), _ => None } }
}

/// Why nothing happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why { NoSong, Fizzled(crate::song::Fizzle), OutOfBreath, NoAnswer, CantBe, WordTaken, Refused, NothingThere, NotYours, NotEnough, NotEnoughBreath, HasBreath, NeverBecomes, NoneToGive, Itself, Nowhere, NoWay, Held, TooLongToLearn, NoRefusingTime, NeverHappened, TooFar, NotAPlace, OnlyPlacesGuard, LawsHold, NoSuchWords, NobodyToGiveTo, NobodyToTell, PieceMissing, NothingBrings, OneSong }

impl std::fmt::Display for Why {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            Why::Fizzled(z) => return z.fmt(f),
            Why::NoSong => "no song left",
            Why::OutOfBreath => "out of breath",
            Why::NoAnswer => "nothing here answers",
            Why::CantBe => "the engine has no way to do that",
            Why::WordTaken => "that word is taken",
            Why::Refused => "refused",
            Why::NothingThere => "nothing there",
            Why::NotYours => "not yours",
            Why::NotEnough => "not enough",
            Why::NotEnoughBreath => "not enough breath",
            Why::HasBreath => "it still has breath",
            Why::NeverBecomes => "that never becomes this",
            Why::NoneToGive => "the place has none to give",
            Why::Itself => "a place is already itself",
            Why::Nowhere => "nowhere",
            Why::NoWay => "no way there",
            Why::Held => "held",
            Why::TooLongToLearn => "too long to learn",
            Why::NoRefusingTime => "nobody can refuse time",
            Why::NeverHappened => "that never happened",
            Why::TooFar => "too far",
            Why::NotAPlace => "only places can be joined",
            Why::OnlyPlacesGuard => "only a place can guard words",
            Why::LawsHold => "a place's laws hold",
            Why::NoSuchWords => "no such words there",
            Why::NobodyToGiveTo => "a place has nobody to give it to",
            Why::NobodyToTell => "nobody to tell",
            Why::PieceMissing => "a piece is missing",
            Why::NothingBrings => "nothing here brings it",
            Why::OneSong => "one song at a time",
        })
    }
}

/// Whom a request speaks of: what was just made, something the song called up, or a thing in the view.
#[derive(Clone, Copy, Debug)]
enum Whom { Made, Called(Tree), Thing(Id) }

#[derive(Clone, Copy, Debug)]
struct Request { op: u64, x: Whom, x_tree: Tree, q: Tree, n: Tree, y: Whom, y_tree: Tree, r: Tree }

const TAKE: u64 = 0; const MAKE: u64 = 1; const LEAST: u64 = 2; const NO: u64 = 3; const MOVE: u64 = 4; const TIE: u64 = 5; const TEACH: u64 = 6;
const TOUCH: u64 = 7; const NAME: u64 = 8; const REFUSE: u64 = 9; const DONE: u64 = 11; const JOIN: u64 = 12; const PART: u64 = 13; const MARK: u64 = 14; const EFFACE: u64 = 15; const MEND: u64 = 16; const AS: u64 = 17;

/// Who pays for a run, who did what it does, whether a place's law does it, and what woke it, with who did that.
/// `known` is the deeds already found true, when what woke it can no longer be seen.
#[derive(Clone, Copy)]
struct By<'a> { pays: Id, doer: Id, law: bool, rule: Option<(Id, &'a Rule)>, cause: Option<(&'a Event, Id)>, known: Option<&'a [Tree]> }

/// What a rule asked for when it heard that something was refused. It waits until what was tried is undone.
#[derive(Clone)]
struct Answer { from: Id, rule: Rule, asked: Option<Vec<Request>>, steps: u64, pays: Id, law: bool, did: Id, tried: Event, doer: Id, known: Vec<Tree> }

/// Whoever is singing now: what they have paid in steps, and the most they can.
#[derive(Clone, Copy)]
struct Singer { id: Id, spent: u64, purse: u64 }
impl Singer { fn over(&self) -> bool { self.spent > self.purse } }

/// What a song was felt to take: how much breath, whether the singer has it, and how much capacity would make up for it if they offered some.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Felt { pub costs: u64, pub enough: bool, pub capacity: Option<u64> }

/// What a run was shown, and which thing each short number in it meant.
struct View { tree: Tree, nums: Vec<Id> }
/// What someone is, where a song is read from: the singer, whose deed it was, whose rule it is, what's faced, and where.
struct Stand { lo: Id, po: Id, to: Id, faced: Id, here: Id }

/// What the rules for a space are, fixed when it is founded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Ways {
    /// A song that names something that isn't here calls it up.
    pub calling: bool,
    /// Nobody can take form, breath or song from another singer who still has breath, except by a break or a law.
    pub guard: bool,
    /// Songs cost no breath. Only for tests.
    pub free: bool,
}

#[derive(Clone)]
pub struct World { pub trees: Trees, pub core: Core, pub ways: Ways, pub things: BTreeMap<Id, Thing>, pub next: Id, pub words: Words, pub steps: u64, late: u64, heard: u64, answers: Vec<Answer>, answering: bool, singer: Option<Singer>, aim: Id, 
    /// What the last song was felt to take, if it was one that is felt and not sung. Nothing inside that if it is more than the singer could ever hold.
    pub felt: Option<Option<Felt>>,
    laws: BTreeMap<Tree, (Option<Tree>, u64)> }

/// Nothing if the run was cut short or had nothing to say, and nothing inside that if what it asked for makes no sense.
type Asked = Option<Option<Vec<Request>>>;
/// What these requests settle about things that are already there: that one has a quality or hasn't, and where it is.
fn settles(asked: &[Request]) -> Vec<((Id, Tree), u64)> {
    asked.iter().filter_map(|r| match (r.op, r.x, r.y) {
        (LEAST | NO, Whom::Thing(i), _) => Some(((i, r.q), (r.op == LEAST) as u64)),
        (TIE, Whom::Thing(i), Whom::Thing(j)) => Some(((i, LEAF), j)),
        _ => None,
    }).collect()
}
fn refused(a: Asked) -> bool { a.flatten().is_some_and(|q| q.iter().any(|q| q.op == REFUSE)) }

type Saved = (BTreeMap<Id, Thing>, Id, Words);

impl World {
    pub fn new(ways: Ways) -> World {
        let mut trees = Trees::default();
        let core = Core::load(&mut trees);
        let words = core.signs.words(&mut trees);
        World { trees, core, ways, things: BTreeMap::new(), next: 1, words, steps: 0, late: 0, heard: 0, answers: vec![], answering: false, singer: None, aim: 0, felt: None, laws: BTreeMap::new() }
    }
    pub fn add(&mut self, at: Id, song: bool, q: [u64; 4]) -> Id {
        let i = self.next;
        self.next += 1;
        self.things.insert(i, Thing { at, q, song, busy: true, ..Thing::default() });
        i
    }
    /// A place, holding this much breath. It may be inside another one.
    pub fn place(&mut self, at: Id, air: u64) -> Id {
        let i = self.add(at, false, [0, air, 0, 0]);
        self.thing(i).place = true;
        i
    }
    pub fn breath(&self) -> u64 { self.things.values().map(|t| t.q[BREATH]).sum() }
    /// Two places, side by side.
    pub fn join(&mut self, a: Id, b: Id) {
        for (x, y) in [(a, b), (b, a)] {
            let t = self.things.get_mut(&x).expect("a place that is here");
            if x != y && !t.joined.contains(&y) { t.joined.push(y) }
        }
    }
    /// The place a thing is in, and the places that one is in.
    pub fn scope(&self, i: Id) -> Vec<Id> {
        let at = |i: Id| self.things.get(&i).map_or(0, |t| t.at);
        let (mut o, mut p) = (vec![], if at(i) != 0 { at(i) } else { i });
        while p != 0 && !o.contains(&p) { o.push(p); p = at(p) }
        o
    }
    /// What can be perceived from a place, in the order everyone lists it: what is in it, what those things hold, the places beside it, and itself.
    pub fn near(&self, here: Id) -> Vec<Id> {
        let of = |f: &dyn Fn(&Thing) -> bool| self.things.iter().filter(|(_, t)| f(t)).map(|(i, _)| *i).collect::<Vec<_>>();
        let mut o = of(&|t| t.at == here);
        let held = of(&|t| o.contains(&t.at));
        o.extend(held);
        // what is held is there however deep it is held, up to the next place
        loop {
            let more: Vec<Id> = self.things.iter().filter(|(i, t)| **i != here && o.contains(&t.at) && !o.contains(i) && !self.things[&t.at].place).map(|(i, _)| *i).collect();
            if more.is_empty() { break }
            o.extend(more);
        }
        let beside: Vec<Id> = self.things.get(&here).map_or(vec![], |t| t.joined.iter().filter(|j| !o.contains(j)).copied().collect());
        o.extend(beside);
        o.push(here);
        o
    }

    // ---- what a run is shown

    /// The names that fit a thing's amounts and say more than was ever said of it: a ring isn't water.
    fn not_as(&mut self, sung: &Option<Sung>, q: [u64; 4], song: bool, known: &[(Tree, Says)]) -> Vec<Tree> {
        let own = match sung { None => return vec![], Some(Sung::Left(l)) => l.clone(), Some(Sung::As(d)) => self.core.signs.says(&self.trees, *d) };
        let many = |l: &Says, x| l.iter().filter(|y| **y == x).count();
        known.iter().filter(|(_, l)| {
            let fits = (0..5).all(|k| l.iter().rev().find(|x| x.0 == k).is_none_or(|x| x.1 == if k == 4 { song } else { q[k] > 0 }));
            fits && l.iter().any(|x| many(&own, *x) < many(l, *x))
        }).map(|(d, _)| *d).collect::<Vec<_>>().into_iter().map(|d| self.trees.fork(self.core.signs.not_as, d)).collect()
    }
    fn amounts(&mut self, q: [u64; 4]) -> Tree {
        let [f, b, r, t] = q.map(|n| self.trees.nat(n));
        let rt = self.trees.fork(r, t);
        let brt = self.trees.fork(b, rt);
        self.trees.fork(f, brt)
    }
    /// Things get short numbers that mean nothing outside this run. Those in the song come first, so nobody's price depends on when they arrived.
    /// In a place's law, `world` is that place, wherever inside it the thing happened.
    fn view(&mut self, s: Stand, event: Option<&Event>, world: Option<Id>) -> View {
        let near = self.near(s.here);
        let about = event.map_or(0, Event::first);
        let mut nums: Vec<Id> = vec![];
        for i in [s.po, s.faced, about, event.and_then(Event::second).unwrap_or(0), s.lo, s.to].into_iter().filter(|i| near.contains(i) || (*i == s.po || *i == about) && self.things.contains_key(i)).chain(near.iter().copied()).chain(world) {
            if !nums.contains(&i) { nums.push(i) }
        }
        let no: BTreeMap<Id, Tree> = nums.iter().enumerate().map(|(k, i)| (*i, self.trees.nat(k as u64 + 1))).collect();
        let no = |i: Id| no.get(&i).copied().unwrap_or(LEAF);
        let yes = self.trees.stem(LEAF);
        let beside = self.trees.fork(yes, yes);
        let a_place = self.trees.stem(yes);
        let away = self.trees.stem(yes);
        let away = self.trees.fork(yes, away);
        let joined = self.things[&s.here].joined.clone();
        let mut known: Vec<(Tree, Says)> = vec![];
        for (_, d) in self.words.iter() {
            if known.iter().any(|k| k.0 == *d) { continue }
            let l = self.core.signs.says(&self.trees, *d);
            if !l.is_empty() { known.push((*d, l)) }
        }
        let broken: Vec<Id> = self.things.values().filter(|t| t.from != 0).map(|t| t.from).collect();
        let mut shown = vec![];
        for &i in &nums {
            let Thing { at, q, song, place: is_place, did, rules, was, sung, heard, .. } = self.things[&i].clone();
            let am = self.amounts(q);
            let place = if !near.contains(&i) { away } else if joined.contains(&i) { beside } else { no(at) };
            let mut marks = self.not_as(&sung, q, song, &known);
            if let Some(w) = was { marks.push(self.trees.fork(self.core.signs.piece, w)) }
            if broken.contains(&i) { marks.push(self.core.signs.broken) }
            if !is_place { marks.extend(rules.iter().map(|r| r.song)) }
            marks.extend(heard.iter().map(|h| h.words).chain(did));
            let did = self.trees.list(&marks);
            let sings = self.trees.fork(if song { yes } else if is_place { a_place } else { LEAF }, did);
            let rest = self.trees.fork(place, sings);
            let rest = self.trees.fork(am, rest);
            shown.push(self.trees.fork(no(i), rest));
        }
        let happened = match event {
            None => LEAF,
            Some(e) => {
                let second = match e.itself().clone() {
                    Event::Time { still, .. } => if still { LEAF } else { self.trees.nat(1) },
                    Event::Changed { was: None, .. } => LEAF,
                    Event::Changed { x, was: Some((at, q, song, did, joined, sung)), .. } => {
                        let am = self.amounts(q);
                        let mut marks = self.not_as(&sung, q, song, &known);
                        marks.extend(did);
                        let did = marks;
                        let did = self.trees.list(&did);
                        let sings = self.trees.fork(if song { yes } else { LEAF }, did);
                        let rest = self.trees.fork(if joined.contains(&s.here) { beside } else { no(at) }, sings);
                        let rest = self.trees.fork(am, rest);
                        self.trees.fork(no(x), rest)
                    }
                    Event::Rubbed { x, words, .. } => self.trees.fork(no(x), words),
                    Event::Took { words: said, .. } | Event::Shown { what: said, .. } => said,
                    Event::Told { what, .. } => self.trees.fork(what, LEAF),
                    Event::Better { what, knew, .. } => self.trees.fork(what, if knew { yes } else { LEAF }),
                    Event::Gave { to, n, .. } => { let n = self.trees.nat(n); self.trees.fork(no(to), n) }
                    _ => no(e.second().unwrap_or(0)),
                };
                let mut all = second;
                for kind in std::iter::once(e.itself().kind()).chain(matches!(e, Event::Refused(_)).then_some(7)) {
                    let xy = self.trees.fork(no(e.first()), all);
                    let kind = self.trees.nat(kind);
                    all = self.trees.fork(kind, xy);
                }
                all
            }
        };
        let who = [s.lo, s.po, s.to, s.faced, world.unwrap_or(s.here)].iter().rev().fold(happened, |t, i| self.trees.fork(no(*i), t));
        let things = self.trees.list(&shown);
        let whole = self.trees.fork(who, things);
        View { tree: self.trees.fork(LEAF, whole), nums }
    }
    fn go(&mut self, program: Tree, song: Tree, view: Option<Tree>, fuel: u64) -> (Option<Tree>, u64) {
        let (r, n) = match view { Some(v) => self.trees.run(program, &[song, v], fuel), None => self.trees.run(program, &[song], fuel) };
        self.steps += n;
        (r, n)
    }

    // ---- what a run asks for

    fn requests(&self, answer: Tree, view: &View) -> Option<Vec<Request>> {
        let t = &self.trees;
        let whom = |z: Tree| -> Option<Whom> {
            if z == LEAF { return Some(Whom::Made) }
            let (a, b) = t.pair(z)?;
            if let Some((k, l)) = t.pair(a) { if k == l && k != LEAF { return Some(Whom::Called(b)) } }
            Some(Whom::Thing(*view.nums.get(t.unnat(z)?.checked_sub(1)? as usize)?))
        };
        t.unlist(answer)?.into_iter().map(|r| {
            let (op, r) = t.pair(r)?;
            let (x, r) = t.pair(r)?;
            let (q, r) = t.pair(r)?;
            let (n, r) = t.pair(r)?;
            let (y, r) = t.pair(r)?;
            let op = t.unnat(op)?;
            Some(Request { op, x: if op == NAME { Whom::Made } else { whom(x)? }, x_tree: x, q, n, y: if matches!(op, NAME | MAKE) { Whom::Made } else { whom(y)? }, y_tree: y, r })
        }).collect()
    }
    fn save(&self) -> Saved { (self.things.clone(), self.next, self.words.clone()) }
    /// Puts everything back, except the steps someone already owes for.
    fn restore(&mut self, s: &Saved) {
        let mut things = s.0.clone();
        for (i, t) in &mut things { if let Some(now) = self.things.get(i) { t.owe = now.owe } }
        (self.things, self.next, self.words) = (things, s.1, s.2.clone());
    }
    fn thing(&mut self, i: Id) -> &mut Thing { self.things.get_mut(&i).expect("checked to be here") }

    /// All of it or none. Breath leaves only the one whose run it is, or anyone when a place's law moves it.
    /// A hold that stops one part is no failure, but it is told.
    fn apply(&mut self, requests: Option<Vec<Request>>, b: By, held: &mut bool) -> Result<Vec<Event>, Why> {
        let (by, before) = (b.pays, self.save());
        let (owe, late) = (self.things[&by].owe, self.late);
        let done = match requests { Some(r) => self.each(&r, b, held, &before), None => Err(Why::CantBe) };
        let events = match done { Ok(e) => e, Err(why) => return Err(self.undo(&before, by, owe, late, why)) };
        // one 'is not as it was' for each thing, with how it was before
        let (mut out, mut seen) = (vec![], vec![]);
        for e in events {
            if let Event::Changed { x, seen_from, .. } = e {
                if seen.contains(&(x, seen_from)) { continue }
                seen.push((x, seen_from));
                let was = before.0.get(&x).map(|t| (t.at, t.q, t.song, t.did.clone(), t.joined.clone(), t.sung.clone()));
                out.push(Event::Changed { x, was, seen_from });
            } else { out.push(e) }
        }
        if b.rule.is_some() || !b.law {
            let (no, n) = self.judged(&out, b);
            if b.rule.is_some() { self.heard += n } else { self.late += n }
            if no { return Err(self.undo(&before, by, owe, late, Why::Refused)) }
            if b.rule.is_none() { self.pay(Some(by), n); }
        }
        Ok(out)
    }
    /// Puts a failed line back, but asking a law costs its steps all the same.
    fn undo(&mut self, before: &Saved, by: Id, owe: u64, late: u64, why: Why) -> Why {
        self.restore(before);
        self.thing(by).owe = owe;
        self.pay(Some(by), self.late - late);
        why
    }
    fn each(&mut self, requests: &[Request], b: By, held: &mut bool, before: &Saved) -> Result<Vec<Event>, Why> {
        let By { pays: by, doer, law, rule, cause, known } = b;
        let (mut ev, mut made, mut stack, mut called, mut said) = (vec![], 0, vec![], vec![], vec![]);
        let here = if law { by } else { self.scope(by)[0] };
        let signs = self.core.signs.clone();
        let quality = |q: Tree| ["le", "pe", "te", "pi", "me", "ti", "mo"].iter().position(|r| signs.rune(r) == Some(q));
        const SONG: usize = 4;
        const STILL: usize = 5;
        const PLACE: usize = 6;
        for r in requests {
            let who = |w: Whom, made: Id, called: &[(Tree, Id)]| match w {
                Whom::Made => made,
                Whom::Thing(i) => i,
                Whom::Called(d) => called.iter().rev().find(|c| c.0 == d).map_or(0, |c| c.1),
            };
            match r.op {
                MAKE => {
                    let called_up = r.q != LEAF;
                    let fresh = r.y_tree != LEAF;
                    let into = if matches!(r.x, Whom::Made) && made == 0 || fresh || called_up { here } else { who(r.x, made, &called) };
                    if fresh { stack.clear() }
                    if into == 0 { return Err(Why::NothingThere) }
                    let new = self.add(into, false, [0; 4]);
                    ev.push(Event::changed(new));
                    if called_up { called.push((r.q, new)) } else { stack.push(made); made = new }
                    continue;
                }
                // becoming one who did something is not becoming another thing
                AS => {
                    let i = who(r.x, made, &called);
                    said.push(i);
                    let t = self.things.get(&i).ok_or(Why::NothingThere)?;
                    if !t.place && !signs.says(&self.trees, r.q).is_empty() { self.thing(i).sung = Some(Sung::As(r.q)) }
                    continue;
                }
                DONE => { made = stack.pop().ok_or(Why::CantBe)?; continue }
                NAME => {
                    let w = spelled(&self.trees, r.x_tree).ok_or(Why::CantBe)?;
                    if self.words.get(&w).is_some() { return Err(Why::WordTaken) }
                    self.words.insert(w, r.q);
                    continue;
                }
                REFUSE => return Err(Why::Refused),
                TAKE | LEAST | NO | MOVE | TIE | TEACH | TOUCH | JOIN | PART | MARK | EFFACE | MEND => {}
                _ => return Err(Why::CantBe),
            }
            let i = who(r.x, made, &called);
            if !self.things.contains_key(&i) { return Err(Why::NothingThere) }
            if let (MARK, Some(what)) = (r.op, signs.told(&self.trees, r.q)) {
                // told: it need not be so. It is kept apart from what was seen or done
                if !self.near(here).contains(&i) { return Err(Why::TooFar) }
                if !self.things[&i].song || i == doer { return Err(Why::NobodyToTell) }
                let e = Event::Told { x: i, what };
                if (rule.is_some() || !law && i != by) && self.barred(e.clone(), i, b) { *held = true; continue }
                ev.push(e);
                let not = signs.against(&mut self.trees, what);
                // whether the teller knew otherwise is settled when they say it. Nobody has to look first to know what is in front of them, unless they were told so too
                let heard = |w: &World, i: Id| w.things[&i].heard.iter().any(|h| h.words == r.q);
                let knew = self.things.contains_key(&doer) && (self.knows(doer, not) || !signs.about_a_deed(&self.trees, what) && !heard(self, doer) && !self.so(doer, what, by));
                if self.knows(i, not) { ev.push(Event::Better { x: i, what, who: doer, knew }) }
                else if !self.knows(i, what) && !heard(self, i) { let of = self.scope(i)[0]; self.thing(i).heard.push(Heard { words: r.q, who: doer, knew, of }) }
                continue;
            }
            if let (MARK, Some(what)) = (r.op, signs.seen(&self.trees, r.q)) {
                // seen, read or shown: true if whoever tells it did it or knows it, if the words are here, or if it is what just happened
                let near = self.near(here);
                if let Some(what) = signs.told(&self.trees, what) {
                    // how things are: it is so, and they can see it
                    if !near.contains(&i) || !self.so(if self.things.contains_key(&doer) { doer } else { by }, what, by) { return Err(Why::NeverHappened) }
                    ev.extend(self.watch(i, what));
                    continue;
                }
                let knows = self.things.get(&doer).is_some_and(|t| t.did.contains(&what) || t.did.contains(&r.q));
                let written = || near.iter().chain([&here]).any(|j| self.things[j].rules.iter().any(|m| m.song == what));
                if !knows && !written() && !cause.is_some_and(|(e, who)| self.truly(what, e, who, Some(by))) { return Err(Why::NeverHappened) }
                let to: Vec<Id> = if r.n == LEAF { vec![i] } else { near.iter().copied().filter(|j| self.things[j].song && (law || *j != doer)).collect() };
                for j in to {
                    if !near.contains(&j) { return Err(Why::TooFar) }
                    let e = Event::Shown { x: j, what };
                    if (rule.is_some() || !law && j != by) && self.barred(e.clone(), j, b) { *held = true; continue }
                    if !self.things[&j].did.contains(&r.q) { self.thing(j).did.push(r.q) }
                    ev.push(e);
                    ev.extend(self.learnt(j, what));
                }
                continue;
            }
            if r.op == MARK {
                // a memory is only of what was really done, by the one who did it
                let (e, _) = cause.filter(|c| c.1 == i).ok_or(Why::NeverHappened)?;
                if !known.map_or_else(|| self.truly(r.q, e, i, Some(by)), |k| k.contains(&r.q)) { return Err(Why::NeverHappened) }
                if !self.things[&i].did.contains(&r.q) { self.thing(i).did.push(r.q) }
                ev.extend(self.learnt(i, r.q));
                if let Some(v) = self.things.get_mut(&e.first()).filter(|v| !v.borne.contains(&(r.q, i))) { v.borne.push((r.q, i)) }
                continue;
            }
            if before.0.contains_key(&i) && !self.near(here).contains(&i) && !(law && self.scope(i).contains(&here)) { return Err(Why::TooFar) }
            let k = quality(r.q);
            if !match r.op { LEAST => k.is_some(), NO => k.is_some_and(|k| k != STILL && k != PLACE), TAKE | MOVE => k.is_some_and(|k| k < 4), _ => true } { return Err(Why::CantBe) }
            let n = self.trees.unnat(r.n).unwrap_or(0);
            if let (LEAST | NO, Some(k @ 0..=SONG), false, Some(s)) = (r.op, k, said.contains(&i), &self.things[&i].sung) {
                let mut own = match s { Sung::As(d) => signs.says(&self.trees, *d), Sung::Left(l) => l.clone() };
                if !own.contains(&(k, r.op == LEAST)) { own.push((k, r.op == LEAST)) }
                self.thing(i).sung = Some(Sung::Left(own));
            }
            let j = who(r.y, made, &called);
            let other = || if self.things.contains_key(&j) { Ok(j) } else { Err(Why::NothingThere) };
            match r.op {
                TEACH => {
                    let waits_for = self.waits_for(r.q, by);
                    // it would never be heard
                    if self.read_law(r.q).0.is_none() { return Err(Why::TooLongToLearn) }
                    if waits_for == 5 && self.refuses(r.q) { return Err(Why::NoRefusingTime) }
                    // or two lines that guard each other could never be broken
                    if waits_for == 8 && self.refuses(r.q) && !self.things[&i].place { return Err(Why::OnlyPlacesGuard) }
                    // what a place's founder adds isn't judged
                    let e = Event::Took { x: i, words: r.q };
                    if (rule.is_some() || !law) && self.barred(e.clone(), i, b) { *held = true; continue }
                    let by = if self.things.contains_key(&doer) { doer } else { by };
                    let at = if self.things[&i].place && !law && self.singer.is_some_and(|s| s.id == b.pays) { self.aim } else { 0 };
                    let exact = signs.exact(&self.trees, r.q);
                    self.thing(i).rules.push(Rule { song: r.q, by, waits_for, at, exact });
                    ev.extend([e, Event::changed(i)]);
                }
                LEAST => match k.unwrap() {
                    STILL => self.thing(i).busy = false,
                    PLACE => self.thing(i).place = true,
                    SONG => if !self.things[&i].song { self.thing(i).song = true; ev.push(Event::changed(i)) },
                    k => {
                        let has = self.things[&i].q[k];
                        if has < n {
                            if k == BREATH {
                                let left = self.things[&by].q[BREATH].checked_sub(n - has).ok_or(Why::NotEnoughBreath)?;
                                self.shift(by, BREATH, left);
                            }
                            self.thing(i).q[k] = n;
                            ev.push(Event::changed(i));
                        }
                    }
                },
                NO => {
                    let k = k.unwrap();
                    let t = &self.things[&i];
                    if if k == SONG { !t.song } else { t.q[k] == 0 } { continue }
                    if self.ways.guard && t.song && i != by && !law && matches!(k, FORM | BREATH | SONG) && before.0.get(&i).is_some_and(|t| t.q[BREATH] > 0) { return Err(Why::HasBreath) }
                    if k == BREATH && i == here { return Err(Why::NobodyToGiveTo) }
                    if k == SONG { self.thing(i).song = false }
                    else {
                        let had = std::mem::take(&mut self.thing(i).q[k]);
                        if k == BREATH { self.thing(here).q[BREATH] += had }
                    }
                    ev.push(Event::changed(i));
                }
                TAKE => {
                    let k = k.unwrap();
                    let a = other()?;
                    if k != FORM && i != by && !law { return Err(Why::NotYours) }
                    let n = n.min(self.things[&i].q[k]);
                    if k == FORM && a != i && self.barred(Event::Broke { by: a, x: i }, i, b) { *held = true; continue }
                    if n == 0 { continue }
                    if k == FORM { self.piece(i, a, n) }
                    self.shift(i, k, self.things[&i].q[k].saturating_sub(n));
                    if k == BREATH { self.thing(here).q[BREATH] += n }
                    ev.extend([Event::Broke { by: a, x: i }, Event::changed(i)]);
                }
                MOVE => {
                    let j = other()?;
                    let k2 = quality(r.r);
                    if i != by && !law { return Err(Why::NotYours) }
                    if !(k == k2 && matches!(k, Some(BREATH)) || k == Some(REST) && k2 == Some(BREATH) && i == j || k == k2 && k == Some(REST) && i == j) { return Err(Why::NeverBecomes) }
                    let (k, k2) = (k.unwrap(), k2.unwrap());
                    if n == 0 || self.things[&i].q[k] < n { return Err(Why::NotEnough) }
                    if k == REST {
                        // what capacity held was the place's breath once, and comes back as breath
                        let p = self.thing(here);
                        p.q[BREATH] = p.q[BREATH].checked_sub(n).ok_or(Why::NoneToGive)?;
                    }
                    self.shift(i, k, self.things[&i].q[k] - n);
                    self.shift(j, k2, self.things[&j].q[k2] + n);
                    ev.extend([Event::changed(i), Event::changed(j)]);
                    if i != j { ev.push(Event::Gave { x: i, to: j, n }) }
                }
                MEND => {
                    let mut whole = i;
                    while self.things.contains_key(&self.things[&whole].from) { whole = self.things[&whole].from }
                    let had = self.things[&whole].q[FORM];
                    if self.things[&whole].from != 0 || !self.gather(whole, here) { return Err(Why::PieceMissing) }
                    if self.things[&whole].q[FORM] != had { ev.push(Event::changed(whole)) }
                }
                JOIN => {
                    if i == here { return Err(Why::Itself) }
                    if !before.0.contains_key(&i) {
                        // a new place lies beside this one, not in it
                        let at = self.things[&here].at;
                        (self.thing(i).at, self.thing(i).place) = (at, true);
                    } else if !self.things[&i].place { return Err(Why::NotAPlace) }
                    self.join(here, i);
                    ev.extend(Event::at_both_ends(here, i));
                }
                PART => if self.things[&here].joined.contains(&i) {
                    self.thing(here).joined.retain(|x| *x != i);
                    self.thing(i).joined.retain(|x| *x != here);
                    ev.extend(Event::at_both_ends(here, i));
                },
                TIE => {
                    if !self.things.contains_key(&j) || i == j { return Err(Why::Nowhere) }
                    let at = self.things[&i].at;
                    if at == j { continue }
                    let h = &self.things[&here];
                    if !(j == here || self.things[&j].at == here || h.at == j || h.joined.contains(&j)) { return Err(Why::NoWay) }
                    if self.barred(Event::Went(i, j), i, b) { *held = true; continue }
                    self.thing(i).at = j;
                    ev.extend([Event::Went(i, j), Event::changed(i)]);
                }
                // words on a thing are broken, and the thing isn't. A breath for every rune in them
                EFFACE => {
                    if self.things[&i].place { return Err(Why::LawsHold) }
                    let at = self.things[&i].rules.iter().position(|x| x.song == r.q).ok_or(Why::NoSuchWords)?;
                    let e = Event::Rubbed { by: j, x: i, words: r.q };
                    if self.barred(e.clone(), i, b) { *held = true; continue }
                    let n = self.core.signs.length(&self.trees, r.q);
                    let left = self.things[&by].q[BREATH].checked_sub(n).ok_or(Why::NotEnoughBreath)?;
                    self.shift(by, BREATH, left);
                    self.thing(here).q[BREATH] += n;
                    if let Some(s) = self.singer.as_mut().filter(|s| s.id == by) { s.spent += n * UNIT }
                    self.thing(i).rules.remove(at);
                    ev.extend([e, Event::changed(i)]);
                }
                _ => {
                    let j = other()?;
                    if self.barred(Event::Touch(i, j), i, b) { *held = true; continue }
                    ev.push(Event::Touch(i, j));
                }
            }
        }
        for (_, i) in called { if self.things.contains_key(&i) && !self.brought(i, b) { return Err(Why::NothingBrings) } }
        Ok(ev)
    }
    /// A thing that is called and isn't here comes only if some law, hearing that it is missing, makes one.
    fn brought(&mut self, i: Id, b: By) -> bool {
        let e = Event::Missing(i);
        for (g, r) in self.listeners(i, &e) {
            if self.refuses(r.song) { continue }
            let (asked, n) = self.wake(g, &r, b.doer, &e);
            self.pay(Some(b.pays), n);
            self.late += n;
            if asked.flatten().is_some_and(|q| q.iter().any(|q| q.op == MAKE)) { return true }
        }
        false
    }
    /// Some of an amount comes or goes. When the last of it leaves, or the first arrives, that is said of the thing too: the world did it, and nobody had to sing it.
    fn shift(&mut self, i: Id, k: usize, n: u64) {
        let had = std::mem::replace(&mut self.thing(i).q[k], n) > 0;
        let Some(s) = self.things[&i].sung.clone().filter(|_| had != (n > 0)) else { return };
        let mut own = match s { Sung::As(d) => self.core.signs.says(&self.trees, d), Sung::Left(l) => l };
        if !own.contains(&(k, n > 0)) { own.push((k, n > 0)); self.thing(i).sung = Some(Sung::Left(own)) }
    }
    /// What breaks off lies where it fell, and knows what it came from and what broke it, as both were then.
    fn piece(&mut self, i: Id, by: Id, n: u64) {
        let t = self.things[&i].clone();
        let holds = self.things.values().any(|u| u.at == i);
        let at = if t.at == 0 || t.q[FORM] == 0 && !t.song && holds { i } else { t.at };
        if let Some(u) = self.things.values_mut().find(|u| u.from == i && u.at == at) { u.q[FORM] += n; return }
        let inside: Vec<Id> = self.things.iter().filter(|(_, u)| u.at == i).map(|(j, _)| *j).collect();
        let here = self.trees.nat(1);
        let mut shown: Vec<Tree> = vec![];
        for (k, x) in [i, by].into_iter().chain(inside).enumerate() {
            let Thing { q, song, .. } = self.things[&x];
            let (k_, am, yes) = (self.trees.nat(k as u64 + 1), self.amounts(q), self.trees.stem(LEAF));
            let sings = self.trees.fork(if song { yes } else { LEAF }, LEAF);
            let rest = self.trees.fork(if k < 2 { LEAF } else { here }, sings);
            let rest = self.trees.fork(am, rest);
            shown.push(self.trees.fork(k_, rest));
        }
        let held = self.trees.list(&shown[2..]);
        let was = self.trees.fork(shown[1], held);
        let was = self.trees.fork(shown[0], was);
        let sung = t.sung.map(|s| Sung::Left(match s { Sung::As(d) => self.core.signs.says(&self.trees, d), Sung::Left(l) => l }.into_iter().filter(|x| ![(BREATH, true), (4, true), (REST, true)].contains(x)).collect()));
        let j = self.add(at, false, [n, 0, 0, t.q[TIME]]);
        let p = self.thing(j);
        (p.from, p.was, p.sung) = (i, Some(was), sung);
    }
    /// Takes every piece of a thing back into it, if all of them are here.
    fn gather(&mut self, x: Id, here: Id) -> bool {
        let pieces: Vec<Id> = self.things.iter().filter(|(_, u)| u.from == x).map(|(j, _)| *j).collect();
        for j in pieces {
            let near = self.near(here);
            if !near.contains(&j) || !near.contains(&x) || !self.gather(j, here) { return false }
            let u = self.things.remove(&j).expect("it was just found");
            let t = self.thing(x);
            (t.q[FORM], t.q[BREATH]) = (t.q[FORM] + u.q[FORM], t.q[BREATH] + u.q[BREATH]);
            t.rules.extend(u.rules);
            for c in self.things.values_mut() { if c.at == j { c.at = x } }
        }
        true
    }
    /// Whether someone did this, or saw it, read it or was shown it, or saw that it is so.
    fn knows(&mut self, i: Id, d: Tree) -> bool {
        let signs = self.core.signs.clone();
        let (saw, looked) = (signs.saw(&mut self.trees, d), signs.looked(&mut self.trees, d));
        self.things[&i].did.iter().any(|x| [d, saw, looked].contains(x))
    }
    /// Whether it is so, here and now, for `i`, if they look. Looking takes work, and `by` does it.
    fn so(&mut self, i: Id, claim: Tree, by: Id) -> bool {
        let signs = self.core.signs.clone();
        if let Some(not) = signs.denied(&self.trees, claim) { return !self.so(i, not, by) }
        let (found, n) = if signs.a_thing(&self.trees, claim) {
            // a thing is here if one would hear its name
            let called = signs.mu(&mut self.trees, claim, signs.rune("lo").unwrap());
            let here = self.scope(i)[0];
            let v = self.view(Stand { lo: i, po: i, to: i, faced: i, here }, None, None);
            let (a, n) = self.go(self.core.sing[0], called, Some(v.tree), RULE_FUEL);
            (a != Some(LEAF), n)
        } else {
            let (pi, ma) = (signs.rune("pi").unwrap(), signs.rune("ma").unwrap());
            let when = signs.mu(&mut self.trees, pi, claim);
            let then = signs.mu(&mut self.trees, when, signs.refuse);
            let when = signs.mu(&mut self.trees, pi, ma);
            let song = signs.mu(&mut self.trees, when, then);
            let (asked, n) = self.judge(i, &Rule { song, by: i, waits_for: 4, at: 0, exact: 0 }, i, &Event::Time { x: i, still: false }, false);
            (asked.is_some(), n)
        };
        self.late += n;
        self.pay(Some(by), n);
        found
    }
    /// They see that it is so. How things are can change, so only the last look is kept.
    fn watch(&mut self, i: Id, claim: Tree) -> Vec<Event> {
        let signs = self.core.signs.clone();
        let not = signs.against(&mut self.trees, claim);
        let (saw, other) = (signs.looked(&mut self.trees, claim), signs.looked(&mut self.trees, not));
        let did = &mut self.thing(i).did;
        if let Some(k) = did.iter().position(|d| *d == other) { did.remove(k); }
        if !did.contains(&saw) { did.push(saw) }
        let mut ev = vec![Event::Shown { x: i, what: signs.seen(&self.trees, saw).unwrap() }];
        ev.extend(self.learnt(i, claim));
        ev
    }
    /// Someone looks around for everything they were told is so in this space.
    fn look(&mut self, i: Id) -> Vec<Event> {
        let (signs, mut ev) = (self.core.signs.clone(), vec![]);
        for h in self.things[&i].heard.clone() {
            let Some(c) = signs.told(&self.trees, h.words) else { continue };
            if h.of != self.scope(i)[0] || signs.about_a_deed(&self.trees, c) { continue }
            let c = if self.so(i, c, i) { c } else { signs.against(&mut self.trees, c) };
            ev.extend(self.watch(i, c));
        }
        ev
    }
    /// They know it now, so whatever they were told about it goes. If they were told otherwise, that is a happening, and the teller is its doer.
    fn learnt(&mut self, i: Id, d: Tree) -> Vec<Event> {
        let signs = self.core.signs.clone();
        let not = signs.against(&mut self.trees, d);
        let mut o = vec![];
        for h in self.things[&i].heard.clone() {
            let c = signs.told(&self.trees, h.words);
            if c != Some(d) && c != Some(not) { continue }
            self.thing(i).heard.retain(|x| *x != h);
            if c == Some(not) { o.push(Event::Better { x: i, what: not, who: h.who, knew: h.knew }) }
        }
        o
    }

    // ---- who listens

    /// The places whose laws hear it, the nearest first.
    fn around(&self, e: &Event) -> Vec<Id> {
        let Event::Changed { seen_from: Some(from), .. } = e.itself() else { return self.scope(e.first()) };
        let mut o = vec![*from];
        for g in self.scope(*from) { if !o.contains(&g) { o.push(g) } }
        o
    }
    /// What carries a rule hears what happens to itself, and a place hears everything in it.
    /// A way is heard only by the places at the end it is seen from.
    fn who(&self, i: Id, e: &Event) -> Vec<Id> {
        let (around, mut who) = (self.around(e), vec![]);
        let own = if matches!(e.itself(), Event::Changed { seen_from: Some(_), .. }) { [None, None] }
            else { [Some(i).filter(|i| !self.scope(*i).contains(i)), e.second().filter(|j| self.things.contains_key(j))] };
        // whoever does the breaking hears it too, and words on them can hold their hand
        let hand = if let Event::Broke { by, .. } = e.itself() { Some(*by).filter(|g| self.things.contains_key(g)) } else { None };
        for g in own.into_iter().flatten().chain(hand).chain(around) { if !who.contains(&g) { who.push(g) } }
        who
    }
    /// The laws that hear it, in the order they go.
    fn listeners(&self, i: Id, e: &Event) -> Vec<(Id, Rule)> {
        let hears = |k: u64| k == 4 || k == (if e.kind() == 0 { 5 } else { e.kind() }) || k == 6 && e.kind() == 2;
        let mut o: Vec<(Id, Rule)> = self.who(i, e).into_iter().flat_map(|g| self.things[&g].rules.iter().filter(|r| hears(r.waits_for)).map(move |r| (g, r.clone()))).collect();
        // the one that says most about what happened goes first, then the nearest, then the oldest
        o.sort_by_key(|(_, r)| std::cmp::Reverse(r.exact));
        o
    }
    /// Whether a rule's answer is a refusal, however many times it says when.
    fn refuses(&self, mut song: Tree) -> bool {
        let pi = self.core.signs.rune("pi");
        while let Some((when, then)) = self.trees.pair(song).filter(|p| p.0 == LEAF).and_then(|p| self.trees.pair(p.1)) {
            if self.trees.pair(when).filter(|p| p.0 == LEAF).and_then(|p| self.trees.pair(p.1)).map(|p| p.0) != pi { break }
            song = then;
        }
        song == self.core.signs.refuse
    }
    fn wake(&mut self, g: Id, r: &Rule, by: Id, e: &Event) -> (Asked, u64) { self.judge(g, r, by, e, true) }
    /// A law is read once, when it is taught, and whoever teaches it pays for that. What comes of it is a tree that takes a view.
    /// The engine can always read it again, so nobody has to keep or send what came of it.
    fn read_law(&mut self, song: Tree) -> (Option<Tree>, u64) {
        if let Some(r) = self.laws.get(&song) { return *r }
        let r = self.trees.run(self.core.rule[self.ways.calling as usize], &[song], READING);
        self.laws.insert(song, r);
        r
    }
    /// Asks a law about something that happened. A question that is asked only once pays for its own reading.
    fn judge(&mut self, g: Id, r: &Rule, by: Id, e: &Event, etched: bool) -> (Asked, u64) {
        let x = e.first();
        let near = self.around(e);
        let (here, world) = (near[0], Some(g).filter(|g| near.contains(g) || self.things[g].place));
        let v = self.view(Stand { lo: if self.things.contains_key(&r.by) { r.by } else { g }, po: by, to: if self.things.contains_key(&r.at) { r.at } else { g }, faced: x, here }, Some(e), world);
        let (a, n) = if etched {
            let Some(law) = self.read_law(r.song).0 else { return (None, 0) };
            self.go(law, v.tree, None, RULE_FUEL)
        } else { self.go(self.core.rule[self.ways.calling as usize], r.song, Some(v.tree), RULE_FUEL) };
        (a.filter(|a| *a != LEAF).map(|a| self.requests(a, &v)), n)
    }
    /// Whether what happened was this deed. Asks the same program that reads laws: when this, refuse.
    fn truly(&mut self, deed: Tree, e: &Event, doer: Id, by: Option<Id>) -> bool {
        let pi = self.core.signs.rune("pi").unwrap();
        let when = self.trees.fork(pi, deed);
        let when = self.trees.fork(LEAF, when);
        let both = self.trees.fork(when, self.core.signs.refuse);
        let song = self.trees.fork(LEAF, both);
        let x = e.first();
        let (asked, n) = self.judge(x, &Rule { song, by: x, waits_for: 4, at: 0, exact: 0 }, doer, e, false);
        self.late += n;
        self.pay(by, n);
        asked.is_some()
    }
    /// What a singer or a creature does is judged before it stands. What a place's law does is judged only by what goes before that law.
    /// Whether any rule refuses what something has become, and the steps it took to find out.
    fn judged(&mut self, events: &[Event], b: By) -> (bool, u64) {
        let mut steps = 0;
        for e in events.iter().filter(|e| matches!(e, Event::Changed { .. })) {
            for (g, r) in self.listeners(e.first(), e) {
                if !self.refuses(r.song) || b.rule.is_some_and(|l| !self.before((g, &r), l, e)) { continue }
                let (asked, n) = self.wake(g, &r, b.doer, e);
                steps += n;
                if refused(asked) { self.tried(e, b); return (true, steps) }
            }
        }
        (false, steps)
    }
    /// Asks every rule whose answer is a refusal whether this may happen to `i`. Whoever's run it is pays for the asking.
    fn barred(&mut self, e: Event, i: Id, b: By) -> bool {
        for (g, r) in self.listeners(i, &e) {
            if !self.refuses(r.song) || e.kind() == 8 && !self.things[&g].place || b.rule.is_some_and(|l| !self.before((g, &r), l, &e)) { continue }
            let (asked, n) = self.wake(g, &r, b.doer, &e);
            if b.rule.is_some() { self.heard += n } else { self.pay(Some(b.pays), n); self.late += n }
            if refused(asked) { self.tried(&e, b); return true }
        }
        false
    }
    /// Whether one law goes before another for this. The one that says more does, then the nearest, then the oldest.
    /// So a later, broader law can't get past a refusal that says more, and a broad refusal can't hold back a law that says more.
    fn before(&self, a: (Id, &Rule), b: (Id, &Rule), e: &Event) -> bool {
        let who = self.who(e.first(), e);
        let key = |(g, r): (Id, &Rule)| (std::cmp::Reverse(r.exact), who.iter().position(|w| *w == g).unwrap_or(who.len()), self.things.get(&g).and_then(|t| t.rules.iter().position(|o| o.song == r.song && o.by == r.by)).unwrap_or(0));
        key(a) < key(b)
    }
    /// Something was refused. Whoever listens for that is asked now, while what was tried can still be seen, and answers once it is undone.
    /// An answer is never itself a try, so answers can't chase each other.
    fn tried(&mut self, e: &Event, b: By) {
        if self.answering { return }
        let e = Event::Refused(Box::new(e.clone()));
        for (g, r) in self.listeners(e.first(), &e) {
            if self.refuses(r.song) { continue }
            let law = self.around(&e).contains(&g);
            let (asked, steps) = self.wake(g, &r, b.doer, &e);
            let asked = asked.unwrap_or(Some(vec![]));
            let mut known = vec![];
            for q in asked.iter().flatten().filter(|q| q.op == MARK) { if self.truly(q.q, &e, b.doer, None) { known.push(q.q) } }
            let did = if law { b.doer } else if self.things[&g].song { g } else { r.by };
            self.answers.push(Answer { from: g, rule: r.clone(), asked, steps, pays: b.pays, law, did, tried: e.clone(), doer: b.doer, known });
        }
    }
    /// What was tried is undone. Now the answers to it happen.
    fn answer(&mut self) {
        self.answering = true;
        for a in std::mem::take(&mut self.answers) {
            // it was made by the song that was undone
            if !self.things.contains_key(&a.from) || !self.things.contains_key(&a.pays) { continue }
            self.pay(Some(a.pays), a.steps);
            let pays = if a.law { a.from } else { a.pays };
            let b = By { pays, doer: if a.did == 0 { pays } else { a.did }, law: a.law, rule: a.law.then_some((a.from, &a.rule)), cause: Some((&a.tried, a.doer)), known: Some(&a.known) };
            self.heard = 0;
            let more = self.apply(a.asked, b, &mut false);
            self.pay(Some(a.pays), self.heard);
            if let Ok(more) = more { self.settle(more, Some(a.pays), a.did); }
        }
        self.answering = false;
    }
    /// Steps are breath: it goes from the one whose run it is to the place.
    fn pay(&mut self, by: Option<Id>, steps: u64) -> bool {
        let Some(by) = by.filter(|_| !self.ways.free) else { return true };
        if let Some(s) = self.singer.as_mut().filter(|s| s.id == by) { s.spent += steps }
        let place = self.scope(by)[0];
        let t = self.thing(by);
        t.owe += steps;
        let n = t.owe / UNIT;
        t.owe %= UNIT;
        let got = n.min(t.q[BREATH]);
        let left = t.q[BREATH] - got;
        self.shift(by, BREATH, left);
        self.thing(place).q[BREATH] += got;
        got == n
    }
    /// Lets everything that listens answer, and everything that listens to those answers, until it is quiet.
    /// A place's law passes on whose doing it was. Anything else that wakes is the doing of what carries it, if that can sing, or of its maker.
    /// Says whether the singer could pay for all of it. If not, none of it may stand.
    fn settle(&mut self, events: Vec<Event>, by: Option<Id>, doer: Id) -> bool {
        let (mut ev, mut left) = (events.into_iter().map(|e| (e, doer)).collect::<VecDeque<_>>(), CHAIN);
        while let Some((e, doer)) = ev.pop_front().filter(|_| left > 0) {
            left -= 1;
            // what laws have made of things because of this, so that a later law can't unmake it in the same moment
            let mut made: BTreeMap<(Id, Tree), u64> = BTreeMap::new();
            let x = e.first();
            let doer = if let Event::Better { who, .. } = e { who } else { doer };
            if !self.things.contains_key(&x) { continue }
            for (g, r) in self.listeners(x, &e) {
                if self.refuses(r.song) { continue }
                let law = self.around(&e).contains(&g);
                let payer = by.or((!law).then_some(g));
                if payer.is_some_and(|p| self.things[&p].q[BREATH] == 0 && self.singer.is_none_or(|s| s.id != p)) { continue }
                let (asked, n) = self.wake(g, &r, if doer != 0 || law { doer } else { g }, &e);
                self.pay(payer, n);
                if self.singer.is_some_and(|s| s.over()) { return false }
                let Some(asked) = asked else { continue };
                let sets = asked.as_deref().map_or(vec![], settles);
                if sets.iter().any(|(k, v)| made.get(k).is_some_and(|m| m != v)) { continue }
                let did = if law { doer } else if self.things[&g].song { g } else { r.by };
                let pays = payer.filter(|_| !law).unwrap_or(g);
                let b = By { pays, doer: if did == 0 { pays } else { did }, law, rule: law.then_some((g, &r)), cause: Some((&e, doer)), known: None };
                self.heard = 0;
                let more = self.apply(asked, b, &mut false);
                self.pay(payer, self.heard);
                if self.singer.is_some_and(|s| s.over()) { return false }
                if let Ok(more) = more {
                    made.extend(sets);
                    ev.extend(more.into_iter().map(|e| (e, did)));
                }
            }
        }
        true
    }
    fn waits_for(&mut self, song: Tree, by: Id) -> u64 {
        let (k, n) = self.go(self.core.keyof, song, None, RULE_FUEL);
        let reading = self.read_law(song).1;
        self.steps += reading;
        let n = n + reading;
        self.pay(self.things[&by].song.then_some(by), n);
        k.and_then(|k| self.trees.unnat(k)).unwrap_or(4)
    }

    // ---- what the outside may do

    fn read(&mut self, song: &str) -> Result<Vec<Tree>, Why> {
        song.split('.').filter(|l| !l.trim().is_empty()).map(|l| self.core.signs.assemble(&mut self.trees, &self.words, l).map_err(Why::Fizzled)).collect()
    }
    /// Someone sings. Each line sees what the lines before it did, and the work is paid for before it takes effect.
    /// If their breath runs out on the way, even on a law the song woke, all of it is undone and the breath is gone.
    pub fn sing(&mut self, me: Id, faced: Id, song: &str) -> Result<(), Why> {
        self.felt = None;
        if !self.things.get(&me).is_some_and(|t| t.song && t.q[BREATH] > 0) { return Err(Why::NoSong) }
        let lines = self.read(song)?;
        self.sing_lines(me, faced, lines)
    }
    fn sing_lines(&mut self, me: Id, faced: Id, mut lines: Vec<Tree>) -> Result<(), Why> {
        if !self.things.get(&me).is_some_and(|t| t.song && t.q[BREATH] > 0) { return Err(Why::NoSong) }
        let (before, owe) = (self.save(), self.things[&me].owe);
        let (mut events, mut owed, mut held) = (vec![], 0, false);
        self.late = 0;
        self.answers.clear();
        // a song is paid whole, with every law it wakes, or it doesn't happen
        let purse = if self.ways.free { u64::MAX } else { (self.things[&me].q[BREATH] + 1) * UNIT - owe - 1 };
        (self.aim, self.felt) = (faced, None);
        let signs = self.core.signs.clone();
        let several = lines.len() > 1;
        for line in &mut lines {
            if let Some((song, offer)) = signs.felt(&self.trees, *line) {
                // the song is felt, not sung: a breath for every rune of it
                let n = signs.length(&self.trees, song);
                if several { return Err(Why::OneSong) }
                if self.things[&me].q[BREATH] <= n { return Err(Why::OutOfBreath) }
                let here = self.scope(me)[0];
                self.thing(me).q[BREATH] -= n;
                self.thing(here).q[BREATH] += n;
                self.felt = Some(self.feel(me, faced, song, offer));
                return Ok(());
            }
            if self.words.iter().any(|w| w.1 == *line) && signs.a_name_alone(&self.trees, *line) { *line = signs.mu(&mut self.trees, *line, signs.rune("lo").unwrap()) }
        }
        let look = signs.saw(&mut self.trees, signs.rune("lo").unwrap());
        self.singer = Some(Singer { id: me, spent: 0, purse });
        let mut sung = (|| {
            for line in lines {
                let here = self.scope(me)[0];
                let v = self.view(Stand { lo: me, po: me, to: me, faced, here }, None, None);
                let fuel = if self.ways.free { RULE_FUEL } else { self.things[&me].q[BREATH] * UNIT };
                let (a, n) = self.go(self.core.sing[self.ways.calling as usize], line, Some(v.tree), fuel);
                owed += n;
                let paid = self.pay(Some(me), n);
                let a = a.filter(|_| paid).ok_or(Why::OutOfBreath)?;
                if a == LEAF { return Err(Why::NoAnswer) }
                let asked = self.requests(a, &v);
                let named: Vec<Tree> = asked.iter().flatten().filter(|q| q.op == NAME && signs.a_thing(&self.trees, q.q)).map(|q| q.q).collect();
                let b = By { pays: me, doer: me, law: false, rule: None, cause: None, known: None };
                events.extend(self.apply(asked, b, &mut held)?);
                if self.singer.is_some_and(|s| s.over()) { return Err(Why::OutOfBreath) }
                // whoever sings it is the watcher
                if line == look { events.extend(self.look(me)) }
                // naming a thing makes it, and naming a deed does it. If a law won't have it, the word is still learnt
                for d in named {
                    let song = if signs.a_deed(&self.trees, d) { d } else { signs.comes(&mut self.trees, d) };
                    let here = self.scope(me)[0];
                    let v = self.view(Stand { lo: me, po: me, to: me, faced, here }, None, None);
                    let fuel = if self.ways.free { RULE_FUEL } else { self.things[&me].q[BREATH] * UNIT };
                    let (a, n) = self.go(self.core.sing[self.ways.calling as usize], song, Some(v.tree), fuel);
                    owed += n;
                    let paid = self.pay(Some(me), n);
                    let a = a.filter(|_| paid).ok_or(Why::OutOfBreath)?;
                    if a != LEAF { let asked = self.requests(a, &v); if let Ok(more) = self.apply(asked, b, &mut false) { events.extend(more) } }
                    if self.singer.is_some_and(|s| s.over()) { return Err(Why::OutOfBreath) }
                }
            }
            Ok(())
        })();
        if sung.is_ok() {
            self.thing(me).busy = true;
            for e in &events { if let Some(t) = self.things.get_mut(&e.first()) { t.busy = true } }
            if !self.settle(events, Some(me), me) { sung = Err(Why::OutOfBreath) }
        }
        let over = self.singer.take().is_some_and(|s| s.over());
        if let Err(why) = sung {
            self.restore(&before);
            self.thing(me).owe = owe;
            self.pay(Some(me), if over { purse } else { owed + self.late });
            self.thing(me).busy = true;
            self.answer();
            return Err(if over { Why::OutOfBreath } else { why });
        }
        self.answer();
        if held { Err(Why::Held) } else { Ok(()) }
    }
    /// What a song would take, tried on the side and put back. Nothing, if it is more than they can hold.
    fn feel(&mut self, me: Id, faced: Id, song: Tree, offer: bool) -> Option<Felt> {
        let (steps, before) = (self.steps, self.save());
        let [_, have, rest, _] = self.things[&me].q;
        let mut costs = 0;
        // first with the breath they have, so that what they feel is what they will pay. Then with the most that could still tell them anything
        for much in [have, have + rest] {
            self.thing(me).q[BREATH] = much;
            let done = self.sing_lines(me, faced, vec![song]);
            costs = much - self.things[&me].q[BREATH].min(much);
            self.things = before.0.clone();
            self.restore(&before);
            if !matches!(done, Err(Why::OutOfBreath | Why::NotEnoughBreath)) { break }
        }
        self.steps = steps;
        let short = costs.saturating_sub(have);
        if if offer { short > 0 && short >= rest } else { costs > rest } { return None }
        Some(Felt { costs, enough: costs <= have, capacity: offer.then_some(short) })
    }
    /// A founder's line: sung by the place itself, before anyone is there to pay.
    pub fn found(&mut self, place: Id, faced: Id, line: &str) -> Result<(), Why> {
        for l in self.read(line)? {
            let v = self.view(Stand { lo: place, po: place, to: place, faced, here: place }, None, None);
            let (a, _) = self.go(self.core.sing[self.ways.calling as usize], l, Some(v.tree), 1 << 24);
            let a = a.ok_or(Why::OutOfBreath)?;
            if a == LEAF { return Err(Why::NoAnswer) }
            let asked = self.requests(a, &v);
            self.apply(asked, By { pays: place, doer: place, law: true, rule: None, cause: None, known: None }, &mut false)?;
        }
        Ok(())
    }
    /// Whether what someone faces is as a phrase describes it.
    pub fn ask(&mut self, me: Id, faced: Id, phrase: &str) -> Result<bool, Why> {
        let d = self.core.signs.assemble(&mut self.trees, &self.words, phrase).map_err(Why::Fizzled)?;
        let here = self.scope(me)[0];
        let v = self.view(Stand { lo: me, po: me, to: me, faced, here }, None, None);
        Ok(self.go(self.core.ask, d, Some(v.tree), 1 << 24).0 == Some(LEAF))
    }
    /// What a song would cost, found by singing it in a copy of the world. None if it would cost the singer their song.
    pub fn price(&self, me: Id, faced: Id, song: &str) -> Option<u64> {
        let mut w = self.clone();
        let _ = w.sing(me, faced, song);
        let t = &w.things[&me];
        t.song.then(|| self.things[&me].q[BREATH].saturating_sub(t.q[BREATH]))
    }
    /// Time passes over everything here.
    pub fn turn(&mut self) {
        let still: Vec<(Id, bool)> = self.things.iter_mut().map(|(i, t)| (*i, !std::mem::take(&mut t.busy))).collect();
        for (x, still) in still {
            self.settle(vec![Event::Time { x, still }], None, 0);
            self.answer();
        }
    }

    // ---- the whole world as bytes

    /// Everything that can make a difference later, written the one right way.
    pub fn write(&self, w: &mut Writer) {
        w.list(4).num(self.ways.calling as u64 | (self.ways.guard as u64) << 1 | (self.ways.free as u64) << 2).num(self.next);
        w.list(self.words.len());
        for (name, t) in self.words.iter() { w.list(2).text(name); self.trees.lines(*t).write(w) }
        w.list(self.things.len());
        for (i, t) in &self.things {
            w.list(15).num(*i).num(t.at).list(4);
            for n in t.q { w.num(n); }
            w.yes(t.song).yes(t.place).yes(t.busy).num(t.owe).list(t.joined.len());
            for j in &t.joined { w.num(*j); }
            w.list(t.rules.len());
            for r in &t.rules { w.list(4).num(r.by).num(r.waits_for).num(r.at); self.trees.lines(r.song).write(w) }
            w.list(t.did.len());
            for d in &t.did { self.trees.lines(*d).write(w) }
            w.list(t.borne.len());
            for (d, who) in &t.borne { w.list(2).num(*who); self.trees.lines(*d).write(w) }
            w.num(t.from).list(t.was.iter().len());
            if let Some(d) = t.was { self.trees.lines(d).write(w) }
            match &t.sung {
                None => { w.list(0); }
                Some(Sung::As(d)) => { w.list(1); self.trees.lines(*d).write(w) }
                Some(Sung::Left(l)) => { w.list(2).num(0).list(l.len()); for (k, v) in l { w.num(*k as u64 * 2 + *v as u64); } }
            }
            w.list(t.heard.len());
            for h in &t.heard { w.list(4).num(h.who).yes(h.knew).num(h.of); self.trees.lines(h.words).write(w) }
        }
    }
    pub fn from(r: &mut Reader) -> Result<World, Bad> {
        r.exactly(4)?;
        let ways = r.num()?;
        if ways > 7 { return Err(Bad::Wrong) }
        let mut w = World::new(Ways { calling: ways & 1 > 0, guard: ways & 2 > 0, free: ways & 4 > 0 });
        w.next = r.num()?;
        w.words.clear();
        for _ in 0..r.list()? {
            r.exactly(2)?;
            let name = r.text()?.to_string();
            if w.words.get(&name).is_some() { return Err(Bad::Wrong) }
            let t = w.trees.read(&Lines::from(r)?).ok_or(Bad::Wrong)?;
            w.words.insert(name, t);
        }
        for _ in 0..r.list()? {
            r.exactly(15)?;
            let (i, at) = (r.num()?, r.num()?);
            if i == 0 || i >= w.next || w.things.last_key_value().is_some_and(|(l, _)| *l >= i) { return Err(Bad::Wrong) }
            r.exactly(4)?;
            let q = [r.num()?, r.num()?, r.num()?, r.num()?];
            let mut t = Thing { at, q, song: r.yes()?, place: r.yes()?, busy: r.yes()?, owe: r.num()?, ..Thing::default() };
            for _ in 0..r.list()? { t.joined.push(r.num()?) }
            for _ in 0..r.list()? {
                r.exactly(4)?;
                let (by, waits_for, at) = (r.num()?, r.num()?, r.num()?);
                let song = w.trees.read(&Lines::from(r)?).ok_or(Bad::Wrong)?;
                t.rules.push(Rule { song, by, waits_for, at, exact: w.core.signs.exact(&w.trees, song) });
            }
            for _ in 0..r.list()? { t.did.push(w.trees.read(&Lines::from(r)?).ok_or(Bad::Wrong)?) }
            for _ in 0..r.list()? { r.exactly(2)?; let who = r.num()?; t.borne.push((w.trees.read(&Lines::from(r)?).ok_or(Bad::Wrong)?, who)) }
            t.from = r.num()?;
            t.was = match r.list()? { 0 => None, 1 => Some(w.trees.read(&Lines::from(r)?).ok_or(Bad::Wrong)?), _ => return Err(Bad::Wrong) };
            t.sung = match r.list()? {
                0 => None,
                1 => Some(Sung::As(w.trees.read(&Lines::from(r)?).ok_or(Bad::Wrong)?)),
                2 if r.num()? == 0 => { let mut l = vec![]; for _ in 0..r.list()? { let k = r.num()?; if k > 9 { return Err(Bad::Wrong) } l.push((k as usize / 2, k % 2 > 0)) } Some(Sung::Left(l)) }
                _ => return Err(Bad::Wrong),
            };
            for _ in 0..r.list()? { r.exactly(4)?; let (who, knew, of) = (r.num()?, r.yes()?, r.num()?); t.heard.push(Heard { words: w.trees.read(&Lines::from(r)?).ok_or(Bad::Wrong)?, who, knew, of }) }
            w.things.insert(i, t);
        }
        let here = |i: &Id| w.things.contains_key(i);
        if w.things.values().all(|t| (t.at == 0 || here(&t.at)) && t.joined.iter().all(here)) { Ok(w) } else { Err(Bad::Wrong) }
    }
    pub fn fingerprint(&self) -> [u8; 32] {
        let mut w = Writer::default();
        self.write(&mut w);
        *blake3::hash(&w.0).as_bytes()
    }
}
