//! What stands around the core: the things in a space, what each song may see, and applying what it asks for, all or nothing.
//! It knows amounts, places and who may move breath. It names no material, creature or law, because those are songs.

use crate::cbor::{Bad, Reader, Writer};
use crate::core::Core;
use crate::song::{Words, spelled};
use crate::tree::{LEAF, Lines, Tree, Trees};
use std::collections::{BTreeMap, VecDeque};

/// A thing's lasting number in its space. 0 is nobody.
pub type Id = u64;
/// Steps in one breath.
pub const UNIT: u64 = 1024;
/// The most steps one rule may take.
const RULE_FUEL: u64 = 1 << 20;
/// The most happenings one song or one moment of time may set off.
const CHAIN: usize = 400;

pub const FORM: usize = 0;
pub const BREATH: usize = 1;
pub const REST: usize = 2;
pub const TIME: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule { pub song: Tree, pub by: Id, waits_for: u64, exact: u64 }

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
    /// Steps of song this space has held since time last passed.
    pub used: u64,
    /// Deeds it is remembered for. Each really happened, and nothing takes one away.
    pub did: Vec<Tree>,
    /// Deeds done to it, and who did them.
    pub borne: Vec<(Tree, Id)>,
}

/// How a thing was: where, how much of each, whether it could sing, what it had done, and the places beside it.
type Was = (Id, [u64; 4], bool, Vec<Tree>, Vec<Id>);

#[derive(Clone, Debug)]
/// Something that happened. A way between two places changes both, so each end hears of the other, and `seen_from` says which end that is.
/// What a law refused never happened, but that someone tried did.
pub enum Event { Time { x: Id, still: bool }, Touch(Id, Id), Changed { x: Id, was: Option<Was>, seen_from: Option<Id> }, Broke { by: Id, x: Id }, Went(Id, Id), Rubbed { by: Id, x: Id, words: Tree }, Took { x: Id, words: Tree }, Shown { x: Id, what: Tree }, Refused(Box<Event>) }

impl Event {
    /// The thing isn't as it was. How it was is filled in when the whole line is done.
    fn changed(x: Id) -> Event { Event::Changed { x, was: None, seen_from: None } }
    fn at_both_ends(a: Id, b: Id) -> [Event; 2] { [(b, a), (a, b)].map(|(x, from)| Event::Changed { x, was: None, seen_from: Some(from) }) }
    fn kind(&self) -> u64 { match self { Event::Time { .. } => 0, Event::Touch(..) => 1, Event::Changed { .. } => 2, Event::Broke { .. } => 3, Event::Went(..) => 6, Event::Refused(_) => 7, Event::Rubbed { .. } => 8, Event::Took { .. } => 9, Event::Shown { .. } => 10 } }
    /// What happened, or what would have.
    fn itself(&self) -> &Event { if let Event::Refused(e) = self { e } else { self } }
    /// Whom it happened to or through.
    fn first(&self) -> Id { match *self.itself() { Event::Time { x, .. } | Event::Changed { x, .. } | Event::Touch(x, _) | Event::Went(x, _) | Event::Took { x, .. } | Event::Shown { x, .. } => x, Event::Broke { by, .. } | Event::Rubbed { by, .. } => by, Event::Refused(_) => 0 } }
    fn second(&self) -> Option<Id> { match *self.itself() { Event::Touch(_, y) | Event::Went(_, y) => Some(y), Event::Broke { x, .. } | Event::Rubbed { x, .. } => Some(x), _ => None } }
}

/// Why nothing happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why { NoSong, Fizzled(crate::song::Fizzle), OutOfBreath, NoAnswer, CantBe, WordTaken, Refused, NothingThere, NotYours, NotEnough, NotEnoughBreath, HasBreath, NeverBecomes, NoneToGive, Itself, Nowhere, NoWay, Held, NoRefusingTime, NeverHappened, TooFar, NotAPlace, OnlyPlacesGuard, LawsHold, NoSuchWords, NobodyToGiveTo }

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
            Why::NoRefusingTime => "nobody can refuse time",
            Why::NeverHappened => "that never happened",
            Why::TooFar => "too far",
            Why::NotAPlace => "only places can be joined",
            Why::OnlyPlacesGuard => "only a place can guard words",
            Why::LawsHold => "a place's laws hold",
            Why::NoSuchWords => "no such words there",
            Why::NobodyToGiveTo => "a place has nobody to give it to",
        })
    }
}

/// Whom a request speaks of: what was just made, something the song called up, or a thing in the view.
#[derive(Clone, Copy, Debug)]
enum Whom { Made, Called(Tree), Thing(Id) }

#[derive(Clone, Copy, Debug)]
struct Request { op: u64, x: Whom, x_tree: Tree, q: Tree, n: Tree, y: Whom, y_tree: Tree, r: Tree }

const TAKE: u64 = 0; const MAKE: u64 = 1; const LEAST: u64 = 2; const NO: u64 = 3; const MOVE: u64 = 4; const TIE: u64 = 5; const TEACH: u64 = 6;
const TOUCH: u64 = 7; const NAME: u64 = 8; const REFUSE: u64 = 9; const DONE: u64 = 11; const JOIN: u64 = 12; const PART: u64 = 13; const MARK: u64 = 14; const EFFACE: u64 = 15;

/// Who pays for a run, who did what it does, whether a place's law does it, and what woke it, with who did that.
/// `waking` is the rule whose answer this is, and `known` the deeds already found true, when what woke it can no longer be seen.
#[derive(Clone, Copy)]
struct By<'a> { pays: Id, doer: Id, law: bool, rule: Option<(Id, &'a Rule)>, cause: Option<(&'a Event, Id)>, known: Option<&'a [Tree]>, waking: Option<(Id, Tree)> }

/// What a rule asked for when it heard that something was refused. It waits until what was tried is undone.
#[derive(Clone)]
struct Answer { from: Id, rule: Rule, asked: Option<Vec<Request>>, steps: u64, pays: Id, law: bool, did: Id, tried: Event, doer: Id, known: Vec<Tree> }

/// Whoever is singing now: what they have paid in steps, and the most they can. `given` is whole breaths the song asked for, and they are in `spent` too. `hold` is the steps of song the space still has room for.
#[derive(Clone, Copy)]
struct Singer { id: Id, spent: u64, purse: u64, given: u64, hold: u64 }
impl Singer {
    fn steps(&self) -> u64 { self.spent - self.given * UNIT }
    /// The breaths of room this song needs beyond what the space has. Whole breaths given away aren't song, and take no room.
    fn stretch(&self) -> u64 { self.steps().saturating_sub(self.hold).div_ceil(UNIT) }
    /// Whether it is more than they have, with the stretching.
    fn over(&self) -> bool { self.spent.saturating_add(self.stretch() * UNIT) > self.purse }
}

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
    /// What it costs in breath to open a space. The new one begins with that much breath, and room for it.
    /// Every law costs a breath for each rune as well, which makes the room to hold it.
    /// If it is 0, both are free.
    pub opening: u64,
    /// Every so many turns each space gains room for one more breath. Never, if it is 0.
    pub grows: u64,
}

#[derive(Clone)]
pub struct World { pub trees: Trees, pub core: Core, pub ways: Ways, pub things: BTreeMap<Id, Thing>, pub next: Id, pub words: Words, grown: u64, pub steps: u64, late: u64, heard: u64, stretched: u64, answers: Vec<Answer>, answering: bool, singer: Option<Singer>,
    /// What happened inside, in order, if someone is watching. It changes nothing and is never written down.
    pub notes: Option<Vec<Note>> }

/// One run of the machine: the program, what it was given, which thing each short number in that meant, and the steps it took.
#[derive(Clone, Debug)]
pub struct Ran { pub program: Tree, pub song: Tree, pub view: Tree, pub nums: Vec<Id>, pub steps: u64, pub fuel: u64 }
/// One thing a song or a law asked for. `made` and `called` are things that weren't there yet.
#[derive(Clone, Debug)]
pub struct Wish { pub what: &'static str, pub x: Who, pub y: Who, pub quality: Option<usize>, pub song: Tree, pub n: Option<u64> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who { Made, Called(Tree), Thing(Id) }
/// What someone watching a song is told.
#[derive(Clone, Debug)]
pub enum Note {
    /// A line was run. No wishes if it was cut short or meant nothing here.
    Sang { ran: Ran, wishes: Option<Vec<Wish>> },
    /// A law was asked about something, and had nothing to say, or had wishes. To refuse is a wish too.
    Heard { at: Id, ran: Ran, event: Event, wishes: Option<Vec<Wish>> },
    /// What was asked for last was done, all of it, or none of it and why. `held` if something was refused on the way.
    /// `law` is what was asked for it, if the singer's own line wasn't.
    Done { law: Option<(Id, Tree)>, before: Things, after: Things, why: Option<Why>, held: bool },
    /// A law had wishes, but an earlier one had already settled the same thing the other way.
    Late { at: Id, song: Tree },
    /// The engine asked its own programs something else: what wakes a new law, or whether a deed was really done.
    Checked { steps: u64 },
    /// The song was paid for, in steps and in whole breaths it asked for, and this is the world after it.
    Paid { steps: u64, given: u64, stretch: u64, why: Option<Why>, after: Things },
    /// The song is over, and a moment passes.
    Time,
}

pub type Things = BTreeMap<Id, Thing>;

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
        World { trees, core, ways, things: BTreeMap::new(), next: 1, words, grown: 0, steps: 0, late: 0, heard: 0, stretched: 0, answers: vec![], answering: false, singer: None, notes: None }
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
    /// Breath that goes from whoever pays to something else, a whole breath at a time.
    fn spend(&mut self, by: Id, to: Id, n: u64) -> Result<(), Why> {
        let b = self.thing(by);
        b.q[BREATH] = b.q[BREATH].checked_sub(n).ok_or(Why::NotEnoughBreath)?;
        self.thing(to).q[BREATH] += n;
        if let Some(s) = self.singer.as_mut().filter(|s| s.id == by) { s.spent += n * UNIT; s.given += n }
        Ok(())
    }
    /// A thing becomes a space. Whoever opens it pays for the room in it, and the breath is there from then on.
    /// A founder pays nothing, and gets no more than the founding says.
    fn open(&mut self, i: Id, by: Id, founding: bool) -> Result<(), Why> {
        if self.things[&i].place || founding { self.thing(i).place = true; return Ok(()) }
        let n = self.ways.opening;
        self.spend(by, i, n)?;
        let t = self.thing(i);
        t.q[REST] += n;
        t.place = true;
        Ok(())
    }
    /// How much of a space's room its laws take: one for every rune.
    pub fn filled(&self, i: Id) -> u64 { self.things[&i].rules.iter().map(|r| self.core.signs.length(&self.trees, r.song)).sum() }
    /// How many steps of song there is still room for where someone is, until time passes. A space's laws take their runes of it first.
    pub fn hold(&self, me: Id) -> u64 {
        if self.ways.free || self.ways.opening == 0 { return u64::MAX }
        let i = self.scope(me)[0];
        (self.things[&i].q[REST].saturating_sub(self.filled(i)) * UNIT).saturating_sub(self.things[&i].used)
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
        let beside: Vec<Id> = self.things.get(&here).map_or(vec![], |t| t.joined.iter().filter(|j| !o.contains(j)).copied().collect());
        o.extend(beside);
        o.push(here);
        o
    }

    // ---- what a run is shown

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
        let mut shown = vec![];
        for &i in &nums {
            let Thing { at, q, song, place: is_place, did, .. } = self.things[&i].clone();
            let am = self.amounts(q);
            let place = if !near.contains(&i) { away } else if joined.contains(&i) { beside } else { no(at) };
            let did = self.trees.list(&did);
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
                    Event::Changed { x, was: Some((at, q, song, did, joined)), .. } => {
                        let am = self.amounts(q);
                        let did = self.trees.list(&did);
                        let sings = self.trees.fork(if song { yes } else { LEAF }, did);
                        let rest = self.trees.fork(if joined.contains(&s.here) { beside } else { no(at) }, sings);
                        let rest = self.trees.fork(am, rest);
                        self.trees.fork(no(x), rest)
                    }
                    Event::Rubbed { x, words, .. } => self.trees.fork(no(x), words),
                    Event::Took { words: said, .. } | Event::Shown { what: said, .. } => said,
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
        if self.notes.is_none() { return self.apply_all(requests, b, held) }
        let (before, was) = (self.things.clone(), std::mem::take(held));
        let done = self.apply_all(requests, b, held);
        let note = Note::Done { law: b.waking, before, after: self.things.clone(), why: done.as_ref().err().cloned(), held: *held };
        self.note(note);
        *held |= was;
        done
    }
    fn apply_all(&mut self, requests: Option<Vec<Request>>, b: By, held: &mut bool) -> Result<Vec<Event>, Why> {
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
                let was = before.0.get(&x).map(|t| (t.at, t.q, t.song, t.did.clone(), t.joined.clone()));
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
        let By { pays: by, doer, law, rule, cause, known, .. } = b;
        let (mut ev, mut made, mut stack, mut called) = (vec![], 0, vec![], vec![]);
        let here = if law { by } else { self.scope(by)[0] };
        let founding = law && cause.is_none();
        let signs = self.core.signs.clone();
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
                DONE => { made = stack.pop().ok_or(Why::CantBe)?; continue }
                NAME => {
                    let w = spelled(&self.trees, r.x_tree).ok_or(Why::CantBe)?;
                    if self.words.contains_key(&w) { return Err(Why::WordTaken) }
                    self.words.insert(w, r.q);
                    continue;
                }
                REFUSE => return Err(Why::Refused),
                TAKE | LEAST | NO | MOVE | TIE | TEACH | TOUCH | JOIN | PART | MARK | EFFACE => {}
                _ => return Err(Why::CantBe),
            }
            let i = who(r.x, made, &called);
            if !self.things.contains_key(&i) { return Err(Why::NothingThere) }
            if let (MARK, Some(what)) = (r.op, signs.seen(&self.trees, r.q)) {
                // seen, read or shown: true if whoever tells it did it or knows it, if the words are here, or if it is what just happened
                let near = self.near(here);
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
                }
                continue;
            }
            if r.op == MARK {
                // a memory is only of what was really done, by the one who did it
                let (e, _) = cause.filter(|c| c.1 == i).ok_or(Why::NeverHappened)?;
                if !known.map_or_else(|| self.truly(r.q, e, i, Some(by)), |k| k.contains(&r.q)) { return Err(Why::NeverHappened) }
                if !self.things[&i].did.contains(&r.q) { self.thing(i).did.push(r.q) }
                if let Some(v) = self.things.get_mut(&e.first()).filter(|v| !v.borne.contains(&(r.q, i))) { v.borne.push((r.q, i)) }
                continue;
            }
            if before.0.contains_key(&i) && !self.near(here).contains(&i) && !(law && self.scope(i).contains(&here)) { return Err(Why::TooFar) }
            let k = signs.quality(r.q);
            if !match r.op { LEAST => k.is_some(), NO => k.is_some_and(|k| k != STILL && k != PLACE), TAKE | MOVE => k.is_some_and(|k| k < 4), _ => true } { return Err(Why::CantBe) }
            let n = self.trees.unnat(r.n).unwrap_or(0);
            let j = who(r.y, made, &called);
            let other = || if self.things.contains_key(&j) { Ok(j) } else { Err(Why::NothingThere) };
            match r.op {
                TEACH => {
                    let waits_for = self.waits_for(r.q, by);
                    if waits_for == 5 && self.refuses(r.q) { return Err(Why::NoRefusingTime) }
                    // or two lines that guard each other could never be broken
                    if waits_for == 8 && self.refuses(r.q) && !self.things[&i].place { return Err(Why::OnlyPlacesGuard) }
                    // what a place's founder adds isn't judged
                    let e = Event::Took { x: i, words: r.q };
                    if (rule.is_some() || !law) && self.barred(e.clone(), i, b) { *held = true; continue }
                    // a law in a space needs room, and whoever sings it makes that room, a breath for each rune
                    if self.things[&i].place && self.ways.opening > 0 {
                        let n = signs.length(&self.trees, r.q);
                        if !founding { self.spend(by, i, n)? }
                        self.thing(i).q[REST] += n;
                    }
                    let by = if self.things.contains_key(&doer) { doer } else { by };
                    let exact = signs.exact(&self.trees, r.q);
                    self.thing(i).rules.push(Rule { song: r.q, by, waits_for, exact });
                    ev.extend([e, Event::changed(i)]);
                }
                LEAST => match k.unwrap() {
                    STILL => self.thing(i).busy = false,
                    PLACE => self.open(i, by, founding)?,
                    SONG => if !self.things[&i].song { self.thing(i).song = true; ev.push(Event::changed(i)) },
                    k => {
                        let has = self.things[&i].q[k];
                        if has < n {
                            if k == BREATH {
                                let b = self.thing(by);
                                b.q[BREATH] = b.q[BREATH].checked_sub(n - has).ok_or(Why::NotEnoughBreath)?;
                            }
                            // room is bought, one breath for one. A space keeps what its own room cost
                            if k == REST && !founding { let to = if self.things[&i].place { i } else { here }; self.spend(by, to, n - has)? }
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
                    let t = self.thing(i);
                    t.q[k] = t.q[k].saturating_sub(n);
                    if k == BREATH { self.thing(here).q[BREATH] += n }
                    ev.extend([Event::Broke { by: a, x: i }, Event::changed(i)]);
                }
                MOVE => {
                    let j = other()?;
                    let k2 = signs.quality(r.r);
                    if i != by && !law { return Err(Why::NotYours) }
                    if !(k == k2 && matches!(k, Some(BREATH)) || k == Some(REST) && k2 == Some(BREATH) && i == j || k == k2 && k == Some(REST) && i == j) { return Err(Why::NeverBecomes) }
                    let (k, k2) = (k.unwrap(), k2.unwrap());
                    if n == 0 || self.things[&i].q[k] < n { return Err(Why::NotEnough) }
                    if k == REST {
                        // what capacity held was the place's breath once, and comes back as breath
                        let p = self.thing(here);
                        p.q[BREATH] = p.q[BREATH].checked_sub(n).ok_or(Why::NoneToGive)?;
                    }
                    self.thing(i).q[k] -= n;
                    self.thing(j).q[k2] += n;
                    ev.extend([Event::changed(i), Event::changed(j)]);
                }
                JOIN => {
                    if i == here { return Err(Why::Itself) }
                    if !before.0.contains_key(&i) {
                        // a new place lies beside this one, not in it
                        let at = self.things[&here].at;
                        self.thing(i).at = at;
                        self.open(i, by, founding)?;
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
                    self.spend(by, here, n)?;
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
        Ok(ev)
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
        for g in own.into_iter().flatten().chain(around) { if !who.contains(&g) { who.push(g) } }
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
    fn wake(&mut self, g: Id, r: &Rule, by: Id, e: &Event) -> (Asked, u64) {
        let x = e.first();
        let near = self.around(e);
        let (here, world) = (near[0], Some(g).filter(|g| near.contains(g) || self.things[g].place));
        let v = self.view(Stand { lo: if self.things.contains_key(&r.by) { r.by } else { g }, po: by, to: g, faced: x, here }, Some(e), world);
        let (a, n) = self.go(self.core.rule[self.ways.calling as usize], r.song, Some(v.tree), RULE_FUEL);
        let asked = a.filter(|a| *a != LEAF).map(|a| self.requests(a, &v));
        if self.notes.is_some() {
            let wishes = asked.as_ref().map(|q| self.wishes(q.as_deref().unwrap_or(&[])));
            let ran = Ran { program: self.core.rule[self.ways.calling as usize], song: r.song, view: v.tree, nums: v.nums, steps: n, fuel: RULE_FUEL };
            self.note(Note::Heard { at: g, ran, event: e.clone(), wishes });
        }
        (asked, n)
    }
    fn note(&mut self, n: Note) { if let Some(o) = &mut self.notes { o.push(n) } }
    fn wishes(&self, asked: &[Request]) -> Vec<Wish> {
        let who = |w: Whom| match w { Whom::Made => Who::Made, Whom::Called(d) => Who::Called(d), Whom::Thing(i) => Who::Thing(i) };
        asked.iter().map(|r| Wish {
            what: match r.op { TAKE => "take", MAKE => "make", LEAST => "least", NO => "no", MOVE => "move", TIE => "tie", TEACH => "teach", TOUCH => "touch", NAME => "name", REFUSE => "refuse", DONE => "done", JOIN => "join", PART => "part", MARK => "mark", EFFACE => "efface", _ => "cant" },
            x: who(r.x), y: who(r.y), quality: if r.op < TIE { self.core.signs.quality(r.q) } else { None }, song: r.q, n: self.trees.unnat(r.n),
        }).collect()
    }
    /// Whether what happened was this deed. Asks the same program that reads laws: when this, refuse.
    fn truly(&mut self, deed: Tree, e: &Event, doer: Id, by: Option<Id>) -> bool {
        let pi = self.core.signs.rune("pi").unwrap();
        let when = self.trees.fork(pi, deed);
        let when = self.trees.fork(LEAF, when);
        let both = self.trees.fork(when, self.core.signs.refuse);
        let song = self.trees.fork(LEAF, both);
        let x = e.first();
        let notes = self.notes.take();
        let (asked, n) = self.wake(x, &Rule { song, by: x, waits_for: 4, exact: 0 }, doer, e);
        self.notes = notes;
        self.note(Note::Checked { steps: n });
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
            let b = By { pays, doer: if a.did == 0 { pays } else { a.did }, law: a.law, rule: a.law.then_some((a.from, &a.rule)), cause: Some((&a.tried, a.doer)), known: Some(&a.known), waking: Some((a.from, a.rule.song)) };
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
        t.q[BREATH] -= got;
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
                if sets.iter().any(|(k, v)| made.get(k).is_some_and(|m| m != v)) { self.note(Note::Late { at: g, song: r.song }); continue }
                let did = if law { doer } else if self.things[&g].song { g } else { r.by };
                let pays = payer.filter(|_| !law).unwrap_or(g);
                let b = By { pays, doer: if did == 0 { pays } else { did }, law, rule: law.then_some((g, &r)), cause: Some((&e, doer)), known: None, waking: Some((g, r.song)) };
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
        self.note(Note::Checked { steps: n });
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
        if !self.things.get(&me).is_some_and(|t| t.song && t.q[BREATH] > 0) { return Err(Why::NoSong) }
        let lines = self.read(song)?;
        let (before, owe) = (self.save(), self.things[&me].owe);
        let (mut events, mut owed, mut held) = (vec![], 0, false);
        self.late = 0;
        self.answers.clear();
        // what a space has room for beyond its laws is for songs, and it is fixed before the first line
        let (space, hold) = (self.scope(me)[0], self.hold(me));
        self.stretched = 0;
        // a song is paid whole, with every law it wakes, or it doesn't happen
        let purse = if self.ways.free { u64::MAX } else { (self.things[&me].q[BREATH] + 1) * UNIT - owe - 1 };
        self.singer = Some(Singer { id: me, spent: 0, purse, given: 0, hold });
        let mut sung = (|| {
            for line in lines {
                let here = self.scope(me)[0];
                let v = self.view(Stand { lo: me, po: me, to: me, faced, here }, None, None);
                let fuel = if self.ways.free { RULE_FUEL } else { self.things[&me].q[BREATH] * UNIT };
                let (a, n) = self.go(self.core.sing[self.ways.calling as usize], line, Some(v.tree), fuel);
                if self.notes.is_some() {
                    let asked = a.filter(|a| *a != LEAF).and_then(|a| self.requests(a, &v));
                    let wishes = asked.map(|q| self.wishes(&q));
                    let ran = Ran { program: self.core.sing[self.ways.calling as usize], song: line, view: v.tree, nums: v.nums.clone(), steps: n, fuel };
                    self.note(Note::Sang { ran, wishes });
                }
                owed += n;
                let paid = self.pay(Some(me), n);
                let a = a.filter(|_| paid).ok_or(Why::OutOfBreath)?;
                if a == LEAF { return Err(Why::NoAnswer) }
                let asked = self.requests(a, &v);
                events.extend(self.apply(asked, By { pays: me, doer: me, law: false, rule: None, cause: None, known: None, waking: None }, &mut held)?);
                if self.singer.is_some_and(|s| s.over()) { return Err(Why::OutOfBreath) }
            }
            Ok(())
        })();
        if sung.is_ok() {
            self.thing(me).busy = true;
            for e in &events { if let Some(t) = self.things.get_mut(&e.first()) { t.busy = true } }
            if !self.settle(events, Some(me), me) { sung = Err(Why::OutOfBreath) }
        }
        let singer = self.singer.take();
        let over = singer.is_some_and(|s| s.over());
        // a song too great for the space stretches it for good, and the singer gives the space that breath
        let wide = singer.map_or(0, |s| s.stretch());
        if sung.is_ok() && wide > 0 && self.things.contains_key(&me) && self.things.contains_key(&space) {
            match self.spend(me, space, wide) { Ok(()) => { self.thing(space).q[REST] += wide; self.stretched = wide } Err(_) => sung = Err(Why::OutOfBreath) }
        }
        if let Err(why) = sung {
            self.restore(&before);
            self.thing(me).owe = owe;
            let why = if over { Why::OutOfBreath } else { why };
            let steps = if over { purse } else { owed + self.late };
            self.pay(Some(me), steps);
            if hold < u64::MAX { self.thing(space).used += steps }
            if self.notes.is_some() { let after = self.things.clone(); self.note(Note::Paid { steps, given: 0, stretch: 0, after, why: Some(why.clone()) }) }
            self.thing(me).busy = true;
            self.answer();
            return Err(why);
        }
        if let (Some(t), Some(s)) = (self.things.get_mut(&space).filter(|_| hold < u64::MAX), singer) { t.used += s.steps() }
        if self.notes.is_some() { let after = self.things.clone(); self.note(Note::Paid { steps: singer.map_or(0, |s| s.steps()), given: singer.map_or(0, |s| s.given), stretch: wide, why: held.then_some(Why::Held), after }) }
        self.answer();
        if held { Err(Why::Held) } else { Ok(()) }
    }
    /// A founder's line: sung by the place itself, before anyone is there to pay.
    pub fn found(&mut self, place: Id, faced: Id, line: &str) -> Result<(), Why> {
        for l in self.read(line)? {
            let v = self.view(Stand { lo: place, po: place, to: place, faced, here: place }, None, None);
            let (a, _) = self.go(self.core.sing[self.ways.calling as usize], l, Some(v.tree), 1 << 24);
            let a = a.ok_or(Why::OutOfBreath)?;
            if a == LEAF { return Err(Why::NoAnswer) }
            let asked = self.requests(a, &v);
            self.apply(asked, By { pays: place, doer: place, law: true, rule: None, cause: None, known: None, waking: None }, &mut false)?;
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
    pub fn price(&self, me: Id, faced: Id, song: &str) -> Option<u64> { self.foresee(me, faced, song).map(|(n, _)| n) }
    /// The same, and how much of it would go to stretch the space.
    pub fn foresee(&self, me: Id, faced: Id, song: &str) -> Option<(u64, u64)> {
        let mut w = self.clone();
        let _ = w.sing(me, faced, song);
        let t = &w.things[&me];
        t.song.then(|| (self.things[&me].q[BREATH].saturating_sub(t.q[BREATH]), w.stretched))
    }
    /// Time passes over everything here.
    pub fn turn(&mut self) {
        self.note(Note::Time);
        // room grows with time alone, and wakes nothing, or every space would wake everyone at once
        if self.ways.grows > 0 {
            self.grown += 1;
            if self.grown >= self.ways.grows {
                self.grown = 0;
                for t in self.things.values_mut().filter(|t| t.place) { t.q[REST] += 1 }
            }
        }
        for t in self.things.values_mut() { t.used = 0 }
        let still: Vec<(Id, bool)> = self.things.iter_mut().map(|(i, t)| (*i, !std::mem::take(&mut t.busy))).collect();
        for (x, still) in still {
            self.settle(vec![Event::Time { x, still }], None, 0);
            self.answer();
        }
    }

    // ---- the whole world as bytes

    /// Everything that can make a difference later, written the one right way.
    pub fn write(&self, w: &mut Writer) {
        w.list(7).num(self.ways.calling as u64 | (self.ways.guard as u64) << 1 | (self.ways.free as u64) << 2).num(self.ways.opening).num(self.ways.grows).num(self.grown).num(self.next);
        w.list(self.words.len());
        for (name, t) in &self.words { w.list(2).text(name); self.trees.lines(*t).write(w) }
        w.list(self.things.len());
        for (i, t) in &self.things {
            w.list(12).num(*i).num(t.at).list(4);
            for n in t.q { w.num(n); }
            w.yes(t.song).yes(t.place).yes(t.busy).num(t.owe).list(t.joined.len());
            for j in &t.joined { w.num(*j); }
            w.list(t.rules.len());
            for r in &t.rules { w.list(3).num(r.by).num(r.waits_for); self.trees.lines(r.song).write(w) }
            w.list(t.did.len());
            for d in &t.did { self.trees.lines(*d).write(w) }
            w.list(t.borne.len());
            for (d, who) in &t.borne { w.list(2).num(*who); self.trees.lines(*d).write(w) }
            w.num(t.used);
        }
    }
    pub fn from(r: &mut Reader) -> Result<World, Bad> {
        r.exactly(7)?;
        let ways = r.num()?;
        if ways > 7 { return Err(Bad::Wrong) }
        let mut w = World::new(Ways { calling: ways & 1 > 0, guard: ways & 2 > 0, free: ways & 4 > 0, opening: r.num()?, grows: r.num()? });
        w.grown = r.num()?;
        w.next = r.num()?;
        w.words.clear();
        let mut last = String::new();
        for _ in 0..r.list()? {
            r.exactly(2)?;
            let name = r.text()?.to_string();
            if name <= last { return Err(Bad::Wrong) }
            let t = w.trees.read(&Lines::from(r)?).ok_or(Bad::Wrong)?;
            last = name.clone();
            w.words.insert(name, t);
        }
        for _ in 0..r.list()? {
            r.exactly(12)?;
            let (i, at) = (r.num()?, r.num()?);
            if i == 0 || i >= w.next || w.things.last_key_value().is_some_and(|(l, _)| *l >= i) { return Err(Bad::Wrong) }
            r.exactly(4)?;
            let q = [r.num()?, r.num()?, r.num()?, r.num()?];
            let mut t = Thing { at, q, song: r.yes()?, place: r.yes()?, busy: r.yes()?, owe: r.num()?, ..Thing::default() };
            for _ in 0..r.list()? { t.joined.push(r.num()?) }
            for _ in 0..r.list()? {
                r.exactly(3)?;
                let (by, waits_for) = (r.num()?, r.num()?);
                let song = w.trees.read(&Lines::from(r)?).ok_or(Bad::Wrong)?;
                t.rules.push(Rule { song, by, waits_for, exact: w.core.signs.exact(&w.trees, song) });
            }
            for _ in 0..r.list()? { t.did.push(w.trees.read(&Lines::from(r)?).ok_or(Bad::Wrong)?) }
            for _ in 0..r.list()? { r.exactly(2)?; let who = r.num()?; t.borne.push((w.trees.read(&Lines::from(r)?).ok_or(Bad::Wrong)?, who)) }
            t.used = r.num()?;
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
