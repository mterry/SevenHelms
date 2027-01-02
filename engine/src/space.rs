//! A space: how it was founded, and every turn since. Its state is only what the turns lead to, so anyone who has them can check it all.

use crate::cbor::{Bad, Reader, Writer};
use crate::core::ENGINE;
use crate::sign::{self, Key};
use crate::world::{Id, Ways, Why, World};
use ed25519_dalek::SigningKey;
use std::collections::BTreeMap;

pub type Hash = [u8; 32];
/// Changes when the written form of a founding or a turn does.
const FORMAT: u64 = 2;
const SONG: &str = "seven helms: a song";
const TURN: &str = "seven helms: a turn";
/// The longest song anyone may sing at once, in bytes.
pub const LONGEST: usize = 1000;
/// The most songs in one turn.
pub const MOST: usize = 256;
/// Trees to gather before sweeping out the ones nothing uses any more.
const SWEEP: usize = 1 << 20;

/// A thing at the beginning: where it is, its form, breath, rest and time, and whether it can sing or is a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Start { pub at: Id, pub q: [u64; 4], pub sings: bool, pub place: bool }

/// What a space is made of before its first turn.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Founding {
    pub ways: Ways,
    /// The things, in order. The first is number 1, and has to be a place.
    pub things: Vec<Start>,
    pub joined: Vec<(Id, Id)>,
    /// What the founder sang: by which place, facing what, and the song.
    pub lines: Vec<(Id, Id, String)>,
    /// Whose key sings for whom.
    pub singers: Vec<(Key, Id)>,
    /// Who keeps the log. More than two thirds of them have to sign each turn.
    pub keepers: Vec<Key>,
}

impl Founding {
    pub fn write(&self, core: &Hash) -> Vec<u8> {
        let mut w = Writer::default();
        w.list(11).num(FORMAT).num(ENGINE).bytes(core).num(self.ways.calling as u64 | (self.ways.guard as u64) << 1).num(self.ways.opening).num(self.ways.grows);
        w.list(self.things.len());
        for t in &self.things { w.list(4).num(t.at).list(4); for n in t.q { w.num(n); } w.yes(t.sings).yes(t.place); }
        w.list(self.joined.len());
        for (a, b) in &self.joined { w.list(2).num(*a).num(*b); }
        w.list(self.lines.len());
        for (a, b, s) in &self.lines { w.list(3).num(*a).num(*b).text(s); }
        w.list(self.singers.len());
        for (k, i) in &self.singers { w.list(2).bytes(k).num(*i); }
        w.list(self.keepers.len());
        for k in &self.keepers { w.bytes(k); }
        w.0
    }
    fn read(b: &[u8]) -> Result<(Founding, Hash), No> {
        let mut r = Reader::new(b);
        // an older founding has fewer parts, so its version is looked at first
        let parts = r.list()?;
        if r.num()? != FORMAT || r.num()? != ENGINE { return Err(No::OtherEngine) }
        if parts != 11 { return Err(Bad::Wrong.into()) }
        let core = r.fixed()?;
        let ways = r.num()?;
        if ways > 3 { return Err(Bad::Wrong.into()) }
        let mut f = Founding { ways: Ways { calling: ways & 1 > 0, guard: ways & 2 > 0, free: false, opening: r.num()?, grows: r.num()? }, ..Founding::default() };
        for _ in 0..r.list()? { r.exactly(4)?; let at = r.num()?; r.exactly(4)?; f.things.push(Start { at, q: [r.num()?, r.num()?, r.num()?, r.num()?], sings: r.yes()?, place: r.yes()? }) }
        for _ in 0..r.list()? { r.exactly(2)?; f.joined.push((r.num()?, r.num()?)) }
        for _ in 0..r.list()? { r.exactly(3)?; f.lines.push((r.num()?, r.num()?, r.text()?.into())) }
        for _ in 0..r.list()? { r.exactly(2)?; f.singers.push((r.fixed()?, r.num()?)) }
        for _ in 0..r.list()? { f.keepers.push(r.fixed()?) }
        if r.done() { Ok((f, core)) } else { Err(Bad::Wrong.into()) }
    }
}

/// Why a founding or a turn isn't one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum No {
    /// It isn't written the way the engine writes, or a signature is bad.
    Bad(Bad),
    /// It was founded on another version of the engine or of the language.
    OtherEngine,
    /// The founding speaks of something it doesn't have, or has too much of something.
    Founding(&'static str),
    /// The founder's song did nothing.
    Line(usize, Why),
    /// The turn is for another space, or for another moment in this one.
    OutOfPlace,
    /// The turn says it happened before the one it follows.
    BackInTime,
    /// The turn was made by someone whose state is not ours.
    OtherState,
    TooFewKeepers,
    /// Nobody here has that key.
    Stranger,
    /// A song that was already sung, or came before its turn.
    Repeated,
    TooMuch,
}
impl From<Bad> for No { fn from(b: Bad) -> No { No::Bad(b) } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Deed { Sing { faced: Id, song: String }, Rest }

#[derive(Clone)]
pub struct Singer { pub id: Id, sung: u64 }

#[derive(Clone)]
pub struct Space { pub name: Hash, pub world: World, pub singers: BTreeMap<Key, Singer>, keepers: Vec<Key>, pub turns: u64, last: Hash,
    /// When the last turn happened, in seconds since 1970, as the keepers agreed. Songs are never shown it.
    pub time: u64 }

pub fn fingerprint(b: &[u8]) -> Hash { *blake3::hash(b).as_bytes() }

impl Space {
    /// Writes a founding down, for the log to begin with.
    pub fn plan(f: &Founding) -> Vec<u8> {
        let mut w = World::new(f.ways);
        let core = w.core.clone().fingerprint(&mut w.trees, f.ways.calling);
        f.write(&core)
    }
    pub fn found(written: &[u8]) -> Result<Space, No> {
        let (f, core) = Founding::read(written)?;
        let mut w = World::new(f.ways);
        if w.core.clone().fingerprint(&mut w.trees, f.ways.calling) != core { return Err(No::OtherEngine) }
        if f.things.len() > 1000 || f.lines.len() > 1000 || f.lines.iter().any(|l| l.2.len() > LONGEST) || f.things.iter().any(|t| t.q.iter().any(|n| *n > 1 << 40)) { return Err(No::TooMuch) }
        for (k, t) in f.things.iter().enumerate() {
            if t.at > k as u64 { return Err(No::Founding("a thing is in something that comes later")) }
            if t.place && t.sings || t.at == 0 && !t.place { return Err(No::Founding("everything is in a place, and a place doesn't sing")) }
            if t.place { w.place(t.at, t.q[1]); w.things.get_mut(&(k as u64 + 1)).unwrap().q = t.q } else { w.add(t.at, t.sings, t.q); }
        }
        if f.things.is_empty() { return Err(No::Founding("there is no place")) }
        let place = |w: &World, i: &Id| w.things.get(i).is_some_and(|t| t.place);
        for (a, b) in &f.joined {
            if a == b || !place(&w, a) || !place(&w, b) { return Err(No::Founding("only two places can be joined")) }
            w.join(*a, *b);
        }
        for (i, (who, faced, song)) in f.lines.iter().enumerate() {
            if !place(&w, who) { return Err(No::Founding("only a place sings at a founding")) }
            w.found(*who, *faced, song).map_err(|why| No::Line(i, why))?;
        }
        let mut singers = BTreeMap::new();
        for (key, id) in &f.singers {
            if !w.things.get(id).is_some_and(|t| t.song) || singers.values().any(|s: &Singer| s.id == *id) { return Err(No::Founding("a key needs a singer of its own")) }
            if singers.insert(*key, Singer { id: *id, sung: 0 }).is_some() { return Err(No::Founding("a key needs a singer of its own")) }
        }
        if f.keepers.is_empty() || f.keepers.iter().enumerate().any(|(i, k)| f.keepers[..i].contains(k)) { return Err(No::Founding("a space needs keepers, each of them once")) }
        let name = fingerprint(written);
        Ok(Space { name, world: w, singers, keepers: f.keepers, turns: 0, last: name, time: 0 })
    }
    /// How many keepers have to sign: more than two thirds.
    pub fn enough(&self) -> usize { self.keepers.len() * 2 / 3 + 1 }

    /// The fingerprint of everything that can make a difference later. Two who agree on it agree on the world.
    pub fn state(&self) -> Hash {
        let mut w = Writer::default();
        w.list(3).num(self.time);
        self.world.write(&mut w);
        w.list(self.singers.len());
        for (k, s) in &self.singers { w.list(3).bytes(k).num(s.id).num(s.sung); }
        fingerprint(&w.0)
    }
    /// A deed, signed by whoever does it. It only works once, and only in this space.
    pub fn sign(&self, key: &SigningKey, deed: &Deed) -> Option<Vec<u8>> {
        let sung = self.singers.get(key.verifying_key().as_bytes())?.sung;
        let mut w = Writer::default();
        w.list(3).bytes(&self.name).num(sung + 1);
        match deed { Deed::Rest => w.list(0), Deed::Sing { faced, song } => w.list(2).num(*faced).text(song) };
        Some(sign::sign(key, SONG, &w.0))
    }
    /// The next turn: when it happens, and the deeds in the order they will happen.
    pub fn write_turn(&self, time: u64, deeds: &[Vec<u8>], keepers: &[&SigningKey]) -> Vec<u8> {
        let mut w = Writer::default();
        w.list(6).bytes(&self.name).num(self.turns + 1).bytes(&self.last).bytes(&self.state()).num(time).list(deeds.len());
        for d in deeds { w.bytes(d); }
        sign::sign_together(keepers, TURN, &w.0)
    }
    /// Checks a turn and lives through it. A turn that isn't right changes nothing.
    /// The answer says who did what, and why it failed if it did.
    pub fn live(&mut self, turn: &[u8]) -> Result<Vec<(Id, Deed, Result<(), Why>)>, No> {
        let (signed, payload) = sign::open_together(TURN, turn)?;
        if signed.iter().any(|k| !self.keepers.contains(k)) || signed.len() < self.enough() { return Err(No::TooFewKeepers) }
        let mut r = Reader::new(payload);
        r.exactly(6)?;
        if r.fixed::<32>()? != self.name || r.num()? != self.turns + 1 || r.fixed::<32>()? != self.last { return Err(No::OutOfPlace) }
        if r.fixed::<32>()? != self.state() { return Err(No::OtherState) }
        let time = r.num()?;
        if time < self.time { return Err(No::BackInTime) }
        let n = r.list()?;
        if n > MOST { return Err(No::TooMuch) }
        let (mut deeds, mut singers) = (vec![], self.singers.clone());
        for _ in 0..n {
            let (key, said) = sign::open(SONG, r.bytes()?)?;
            let s = singers.get_mut(&key).ok_or(No::Stranger)?;
            let mut r = Reader::new(said);
            r.exactly(3)?;
            if r.fixed::<32>()? != self.name { return Err(No::OutOfPlace) }
            s.sung += 1;
            if r.num()? != s.sung { return Err(No::Repeated) }
            let deed = match r.list()? { 0 => Deed::Rest, 2 => Deed::Sing { faced: r.num()?, song: r.text()?.into() }, _ => return Err(Bad::Wrong.into()) };
            if matches!(&deed, Deed::Sing { song, .. } if song.len() > LONGEST) { return Err(No::TooMuch) }
            if !r.done() { return Err(Bad::Wrong.into()) }
            deeds.push((s.id, deed));
        }
        if !r.done() { return Err(Bad::Wrong.into()) }
        // all of it is right, so it happens
        self.singers = singers;
        self.time = time;
        let done = deeds.into_iter().map(|(id, deed)| {
            let end = match &deed { Deed::Rest => Ok(()), Deed::Sing { faced, song } => self.world.sing(id, *faced, song) };
            (id, deed, end)
        }).collect();
        self.world.turn();
        self.turns += 1;
        self.last = fingerprint(payload);
        if self.world.notes.is_none() { self.tidy() }
        Ok(done)
    }
    /// Sweeps when there is enough to sweep.
    pub fn tidy(&mut self) { if self.world.trees.len() > SWEEP { self.sweep() } }
    /// Keeps only the trees the world still uses. Nothing anyone can notice changes.
    pub fn sweep(&mut self) {
        let mut w = Writer::default();
        self.world.write(&mut w);
        self.world = World::from(&mut Reader::new(&w.0)).expect("what the engine writes, it can read");
    }
}
