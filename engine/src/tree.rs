//! Trees, and the machine that runs them. A tree has no branches (a leaf), one (a stem) or two (a fork).
//! There is one instruction, apply, and five rules that cost a step each (tree calculus, by Barry Jay).
//! The machine has no clock, network, files or chance, so the same program costs the same steps everywhere.

use crate::cbor::{Bad, Reader, Writer};
use std::collections::HashMap;

/// A tree, as a number in a `Trees`. Two trees kept there are the same exactly when their numbers are.
pub type Tree = u32;
pub const LEAF: Tree = 0;
const NONE: u32 = u32::MAX;

/// One line for each different branch, children first: how trees are stored, sent and fingerprinted.
#[derive(Clone, PartialEq, Eq, Debug, Default, Hash)]
pub struct Lines(pub Vec<(u32, u32)>);

#[derive(Clone)]
pub struct Trees {
    node: Vec<(u32, u32)>,
    at: HashMap<(u32, u32), Tree>,
}

impl Default for Trees {
    fn default() -> Self { Trees { node: vec![(NONE, NONE)], at: HashMap::from([((NONE, NONE), LEAF)]) } }
}

/// The five things the machine can do in a step: keep one part and drop the other, give the same thing to two parts,
/// or look at something and find a leaf, a stem or a fork.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Rule { Keep, Share, Leaf, Stem, Fork }

/// What a tree looks like from outside.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Shape { Leaf, Stem(Tree), Fork(Tree, Tree) }

impl Trees {
    fn keep(&mut self, n: (u32, u32)) -> Tree {
        *self.at.entry(n).or_insert_with(|| { self.node.push(n); self.node.len() as u32 - 1 })
    }
    /// How many different trees are kept.
    pub fn len(&self) -> usize { self.node.len() }
    pub fn is_empty(&self) -> bool { self.node.is_empty() }
    pub fn stem(&mut self, a: Tree) -> Tree { self.keep((a, NONE)) }
    pub fn fork(&mut self, a: Tree, b: Tree) -> Tree { self.keep((a, b)) }
    pub fn shape(&self, t: Tree) -> Shape {
        match self.node[t as usize] { (NONE, _) => Shape::Leaf, (a, NONE) => Shape::Stem(a), (a, b) => Shape::Fork(a, b) }
    }
    pub fn pair(&self, t: Tree) -> Option<(Tree, Tree)> { if let Shape::Fork(a, b) = self.shape(t) { Some((a, b)) } else { None } }

    /// Numbers are lists of yes and no, the smallest first, with no trailing no.
    pub fn nat(&mut self, n: u64) -> Tree {
        if n == 0 { return LEAF }
        let rest = self.nat(n >> 1);
        let yes = self.stem(LEAF);
        self.fork(if n & 1 == 1 { yes } else { LEAF }, rest)
    }
    pub fn unnat(&self, mut t: Tree) -> Option<u64> {
        let (mut n, mut bit, mut last) = (0, 0, true);
        while t != LEAF {
            let (d, rest) = self.pair(t)?;
            last = match self.shape(d) { Shape::Leaf => false, Shape::Stem(LEAF) => true, _ => return None };
            if bit > 62 { return None }
            n |= (last as u64) << bit;
            bit += 1;
            t = rest;
        }
        last.then_some(n)
    }
    pub fn list(&mut self, of: &[Tree]) -> Tree { of.iter().rev().fold(LEAF, |t, x| self.fork(*x, t)) }
    pub fn unlist(&self, mut t: Tree) -> Option<Vec<Tree>> {
        let mut o = vec![];
        while t != LEAF { let (x, rest) = self.pair(t)?; o.push(x); t = rest }
        Some(o)
    }

    pub fn lines(&self, t: Tree) -> Lines {
        let (mut out, mut line) = (vec![], HashMap::new());
        let mut by_shape: HashMap<(u32, u32), u32> = HashMap::new();
        let mut todo = vec![(t, false)];
        while let Some((t, ready)) = todo.pop() {
            if line.contains_key(&t) { continue }
            let (a, b) = self.node[t as usize];
            if !ready {
                todo.push((t, true));
                if b != NONE { todo.push((b, false)) }
                if a != NONE { todo.push((a, false)) }
                continue;
            }
            let of = |x: u32| if x == NONE { NONE } else { line[&x] };
            let n = (of(a), of(b));
            let at = *by_shape.entry(n).or_insert_with(|| { out.push(n); out.len() as u32 - 1 });
            line.insert(t, at);
        }
        Lines(out)
    }
    /// Keeps the tree that some lines spell. None if the lines aren't the one right way to write it.
    pub fn read(&mut self, l: &Lines) -> Option<Tree> {
        let mut ts: Vec<Tree> = Vec::with_capacity(l.0.len());
        for (i, &(a, b)) in l.0.iter().enumerate() {
            if a == NONE && b != NONE || [a, b].iter().any(|x| *x != NONE && *x >= i as u32) { return None }
            let of = |x: u32| if x == NONE { NONE } else { ts[x as usize] };
            let n = (of(a), of(b));
            ts.push(self.keep(n));
        }
        let t = *ts.last()?;
        (self.lines(t) == *l).then_some(t)
    }

    /// Runs `f` on each input in turn. Steps add up over all of them, and only the last may use no more than `fuel`.
    /// What the run built is forgotten, except its answer.
    pub fn run(&mut self, f: Tree, inputs: &[Tree], fuel: u64) -> (Option<Tree>, u64) {
        let keep = self.node.len();
        let (mut f, mut steps, mut ok) = (f, 0, true);
        for (i, x) in inputs.iter().enumerate() {
            let mut r = Run::new(f, *x, if i + 1 == inputs.len() { fuel } else { u64::MAX });
            r.steps = steps;
            ok = r.go(self, None) == End::Done;
            steps = r.steps;
            let Now::Value(v) = r.now else { break };
            f = v;
        }
        let answer = ok.then(|| self.lines(f));
        self.node.truncate(keep);
        (answer.map(|l| self.read(&l).expect("a tree can be read from its own lines")), steps)
    }
    /// Runs the same run again, and shows every step before it is taken: which of the five rules it is, and the two trees it is about.
    /// Stops early when `see` says no. Nothing is kept.
    pub fn watch(&mut self, f: Tree, inputs: &[Tree], fuel: u64, mut see: impl FnMut(&Trees, u64, Rule, Tree, Tree) -> bool) -> u64 {
        let keep = self.node.len();
        let (mut f, mut steps) = (f, 0);
        'all: for (i, x) in inputs.iter().enumerate() {
            let mut r = Run::new(f, *x, if i + 1 == inputs.len() { fuel } else { u64::MAX });
            r.steps = steps;
            while r.go(self, Some(steps)) == End::Paused {
                let Now::Apply(f, x) = r.now else { unreachable!("a run only stops before a step") };
                let (a, _) = self.node[f as usize];
                let rule = match (self.node[a as usize], self.node[x as usize]) {
                    ((NONE, _), _) => Rule::Keep,
                    ((_, NONE), _) => Rule::Share,
                    (_, (NONE, _)) => Rule::Leaf,
                    (_, (_, NONE)) => Rule::Stem,
                    _ => Rule::Fork,
                };
                if !see(self, steps, rule, f, x) { break 'all }
                steps += 1;
            }
            steps = r.steps;
            match r.answer() { Some(v) => f = v, None => break }
        }
        self.node.truncate(keep);
        steps
    }
}

impl Lines {
    pub fn write(&self, w: &mut Writer) {
        w.list(self.0.len());
        for &(a, b) in &self.0 {
            w.list((a != NONE) as usize + (b != NONE) as usize);
            for x in [a, b] { if x != NONE { w.num(x as u64); } }
        }
    }
    pub fn from(r: &mut Reader) -> Result<Lines, Bad> {
        let mut o = vec![];
        for i in 0..r.list()? {
            let mut n = [NONE; 2];
            let k = r.list()?;
            if k > 2 { return Err(Bad::Wrong) }
            for x in &mut n[..k] { *x = r.num()?.try_into().ok().filter(|x| *x < i as u32).ok_or(Bad::Wrong)? }
            o.push((n[0], n[1]));
        }
        Ok(Lines(o))
    }
    pub fn fingerprint(&self) -> [u8; 32] {
        let mut w = Writer::default();
        self.write(&mut w);
        *blake3::hash(&w.0).as_bytes()
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum End { Done, OutOfFuel, Paused }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Now { Value(Tree), Apply(Tree, Tree) }
/// Unfinished work: apply the answer to (a b), apply f to the answer, or apply the answer to x.
#[derive(Debug, Clone, Copy)]
enum Work { Arg(Tree, Tree), Fun(Tree), Then(Tree) }

/// One run, which can stop between any two steps and go on later.
pub struct Run { now: Now, todo: Vec<Work>, pub steps: u64, fuel: u64 }

impl Run {
    pub fn new(f: Tree, x: Tree, fuel: u64) -> Run { Run { now: Now::Apply(f, x), todo: vec![], steps: 0, fuel } }
    pub fn answer(&self) -> Option<Tree> { if let (Now::Value(v), true) = (self.now, self.todo.is_empty()) { Some(v) } else { None } }

    pub fn go(&mut self, t: &mut Trees, pause_at: Option<u64>) -> End {
        let node = &mut t.node;
        loop {
            let (f, x) = match self.now {
                Now::Apply(f, x) => (f, x),
                Now::Value(v) => {
                    self.now = match self.todo.pop() {
                        None => return End::Done,
                        Some(Work::Arg(a, b)) => { self.todo.push(Work::Fun(v)); Now::Apply(a, b) }
                        Some(Work::Fun(f)) => Now::Apply(f, v),
                        Some(Work::Then(x)) => Now::Apply(v, x),
                    };
                    continue;
                }
            };
            let (a, b) = node[f as usize];
            if b == NONE {
                // a leaf or a stem only grows, which is free
                node.push(if a == NONE { (x, NONE) } else { (a, x) });
                self.now = Now::Value(node.len() as u32 - 1);
                continue;
            }
            if self.steps >= self.fuel { return End::OutOfFuel }
            if pause_at.is_some_and(|p| self.steps >= p) { return End::Paused }
            self.steps += 1;
            self.now = match (node[a as usize], node[x as usize]) {
                ((NONE, _), _) => Now::Value(b),                                              // keep b, drop x
                ((a0, NONE), _) => { self.todo.push(Work::Arg(b, x)); Now::Apply(a0, x) }     // share x between two
                ((a0, _), (NONE, _)) => Now::Value(a0),                                       // look at x: a leaf,
                ((_, a1), (x0, NONE)) => Now::Apply(a1, x0),                                  // a stem,
                (_, (x0, x1)) => { self.todo.push(Work::Then(x1)); Now::Apply(b, x0) }        // or a fork
            };
        }
    }

    /// Everything the run holds, as one tree.
    pub fn look(&self, t: &mut Trees) -> Tree {
        let one = t.stem(LEAF);
        let two = t.stem(one);
        let mut w = LEAF;
        for k in &self.todo {
            let (kind, a, b) = match *k { Work::Arg(a, b) => (LEAF, a, b), Work::Fun(f) => (one, f, LEAF), Work::Then(x) => (two, x, LEAF) };
            let ab = t.fork(a, b);
            let k = t.fork(kind, ab);
            w = t.fork(k, w);
        }
        let n = match self.now { Now::Value(v) => t.fork(LEAF, v), Now::Apply(f, x) => { let p = t.fork(f, x); t.fork(one, p) } };
        t.fork(n, w)
    }
    pub fn back(t: &mut Trees, look: Tree, steps: u64, fuel: u64) -> Option<Run> {
        let (n, work) = t.pair(look)?;
        let now = match t.pair(n)? { (LEAF, v) => Now::Value(v), (_, p) => { let (f, x) = t.pair(p)?; Now::Apply(f, x) } };
        let mut todo = vec![];
        for k in t.unlist(work)? {
            let (kind, ab) = t.pair(k)?;
            let (a, b) = t.pair(ab)?;
            todo.push(match t.shape(kind) { Shape::Leaf => Work::Arg(a, b), Shape::Stem(LEAF) => Work::Fun(a), _ => Work::Then(a) });
        }
        todo.reverse();
        Some(Run { now, todo, steps, fuel })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_come_back_and_have_one_spelling() {
        let mut t = Trees::default();
        for n in (0..300).chain([1 << 40]) { let x = t.nat(n); assert_eq!(t.unnat(x), Some(n)) }
        let trailing = t.fork(LEAF, LEAF);
        assert_eq!(t.unnat(trailing), None);
    }

    #[test]
    fn a_tree_has_one_written_form() {
        let mut t = Trees::default();
        let n = t.nat(1234);
        let l = t.lines(n);
        assert_eq!(t.read(&l), Some(n));
        let mut twice = l.clone();
        twice.0.insert(1, twice.0[0]);                      // the leaf written twice
        assert_eq!(t.read(&twice), None);
        assert_eq!(t.read(&Lines(vec![(NONE, NONE), (1, NONE)])), None);
        assert_eq!(t.read(&Lines(vec![])), None);
        let mut w = Writer::default();
        l.write(&mut w);
        assert_eq!(Lines::from(&mut Reader::new(&w.0)), Ok(l));
    }

    #[test]
    fn a_tree_that_never_ends_runs_out() {
        let mut t = Trees::default();
        // the program that applies its input to itself, given itself
        let k = t.stem(LEAF);
        let kk = t.stem(k);
        let i = t.fork(kk, k);
        let si = t.stem(i);
        let w = t.fork(si, i);
        let size = t.node.len();
        assert_eq!(t.run(w, &[w], 5000), (None, 5000));
        assert_eq!(t.node.len(), size, "a run leaves nothing behind");
    }
}
