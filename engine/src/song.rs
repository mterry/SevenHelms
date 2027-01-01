//! Reading a sung line: runes and words, the act last, into one tree. A word is only the tree it stands for.

use crate::tree::{LEAF, Tree, Trees};
use std::collections::BTreeMap;

pub const RUNES: [&str; 20] = [
    "ma", "la", "pa", "ta", "mo", "lo", "po", "to", "me", "le", "pe", "te", "mu", "lu", "pu", "tu", "mi", "li", "pi", "ti",
];
const DIGITS: [&str; 19] = ["ma", "pa", "ta", "mo", "lo", "po", "to", "me", "le", "pe", "te", "mu", "lu", "pu", "tu", "mi", "li", "pi", "ti"];
/// The words every space starts with, each said in runes or in the words before it.
pub const WORDS: [(&str, &str); 13] = [
    ("mep", "me pe mu"), ("lep", "le pe mu"), ("piel", "pi le mu"), ("piep", "pi pe mu"), ("pial", "pi le la mu"),
    ("leal", "le pi la mu pe la mu"), ("mom", "mo mo mu"), ("peal", "pe le la mu"), ("lial", "le pe li la"),
    ("peil", "pe le la mu le pe li la mu"), ("leip", "le pi mu pe la mu"), ("lom", "lo mo mu"), ("lem", "le me pe mu mu"),
];
/// The words of a space, in the order they were named, because that is the order songs are shown them in.
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct Words(Vec<(String, Tree)>);
impl Words {
    pub fn get(&self, w: &str) -> Option<Tree> { self.0.iter().find(|x| x.0 == w).map(|x| x.1) }
    pub fn insert(&mut self, w: String, t: Tree) { match self.0.iter_mut().find(|x| x.0 == w) { Some(x) => x.1 = t, None => self.0.push((w, t)) } }
    pub fn iter(&self) -> std::slice::Iter<'_, (String, Tree)> { self.0.iter() }
    pub fn len(&self) -> usize { self.0.len() }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub fn clear(&mut self) { self.0.clear() }
}
/// What a phrase says of a thing itself: each quality it names (form, breath, rest, time, song), and whether the thing has it.
pub type Says = Vec<(usize, bool)>;

/// Why a line isn't a song.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fizzle { NotRunes, Missing, NotWhat, NotANumber, NotAShare, Nobody(String), LeftOver }

impl std::fmt::Display for Fizzle {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Fizzle::NotRunes => f.write_str("those aren't runes"),
            Fizzle::Missing => f.write_str("something is missing"),
            Fizzle::NotWhat => f.write_str("not what?"),
            Fizzle::NotANumber => f.write_str("not a number"),
            Fizzle::NotAShare => f.write_str("not a share"),
            Fizzle::Nobody(w) => write!(f, "nobody has named {w}"),
            Fizzle::LeftOver => f.write_str("left over"),
        }
    }
}

/// Where everything small stands: each rune is a stem holding its consonant and its vowel, and each deed is a fork.
#[derive(Clone)]
pub struct Signs { small: [Tree; 6], pa: Tree, name: Tree, share: Tree, pub runes: [Tree; 20], pub refuse: Tree, way: Tree, pub broken: Tree, pub piece: Tree, pub not_as: Tree }

impl Signs {
    pub fn new(t: &mut Trees) -> Signs {
        let k = t.stem(LEAF);
        let small = [LEAF, k, t.stem(k), t.fork(LEAF, LEAF), t.fork(k, LEAF), t.fork(LEAF, k)];
        let kk = t.stem(k);
        let runes = RUNES.map(|r| {
            let of = |set: &str, c: usize| small[set.find(&r[c..=c]).unwrap()];
            let both = t.fork(of("mlpt", 0), of("aoeui", 1));
            t.stem(both)
        });
        let mut s = Signs { small, pa: t.stem(kk), name: t.fork(k, k), share: t.fork(k, kk), runes, refuse: LEAF, way: LEAF, broken: LEAF, piece: t.fork(k, k), not_as: LEAF };
        s.refuse = s.deed(t, "la", s.rune("me").unwrap(), LEAF);
        s.way = s.deed(t, "mu", s.runes[4], s.runes[4]);
        let whole = s.deed(t, "mu", s.rune("le").unwrap(), s.runes[0]);
        s.broken = s.deed(t, "la", whole, LEAF);
        s.not_as = t.fork(k, s.piece);
        s
    }
    /// A deed's own sign and its two parts. None for a rune.
    fn parts(&self, t: &Trees, d: Tree) -> Option<(Tree, Tree, Tree)> { let (g, ab) = t.pair(d)?; let (a, b) = t.pair(ab)?; Some((g, a, b)) }
    pub fn mu(&self, t: &mut Trees, a: Tree, b: Tree) -> Tree { self.deed(t, "mu", a, b) }
    /// Nothing becomes this.
    pub fn comes(&self, t: &mut Trees, d: Tree) -> Tree { let nothing = self.deed(t, "la", self.runes[0], LEAF); self.deed(t, "pu", nothing, d) }
    /// "X is not so", or X itself if that is what it denies.
    pub fn against(&self, t: &mut Trees, d: Tree) -> Tree { match self.parts(t, d) { Some((g, a, _)) if g == self.small[5] => a, _ => self.deed(t, "la", d, LEAF) } }
    fn ends_in(&self, t: &Trees, d: Tree, r: &str) -> Option<Tree> { self.parts(t, d).filter(|(g, _, b)| *g == self.small[0] && Some(*b) == self.rune(r)).map(|p| p.1) }
    /// A claim, "D mi mu": what someone is told. It need not be so.
    pub fn told(&self, t: &Trees, d: Tree) -> Option<Tree> { self.ends_in(t, d, "mi") }
    /// The memory of having seen it, read it or been shown it: "D to mu".
    pub fn saw(&self, t: &mut Trees, d: Tree) -> Tree { self.deed(t, "mu", d, self.rune("to").unwrap()) }
    /// The memory of having seen that it is so: "D mi mu to mu".
    pub fn looked(&self, t: &mut Trees, d: Tree) -> Tree { let c = self.deed(t, "mu", d, self.rune("mi").unwrap()); self.saw(t, c) }
    /// What is being denied, if this says that something isn't so.
    pub fn denied(&self, t: &Trees, d: Tree) -> Option<Tree> { self.parts(t, d).filter(|p| p.0 == self.small[5]).map(|p| p.1) }
    /// Whether a claim is about something done, and not about how things are.
    pub fn about_a_deed(&self, t: &Trees, d: Tree) -> bool { self.a_deed(t, d) || self.denied(t, d).is_some_and(|d| self.about_a_deed(t, d)) }
    /// A song that is felt and not sung, and whether capacity is offered for it.
    pub fn felt(&self, t: &Trees, d: Tree) -> Option<(Tree, bool)> {
        let (g, song, how) = self.parts(t, d)?;
        let way = |r: &str| self.parts(t, how).is_some_and(|(g, a, b)| g == self.small[0] && Some(a) == self.rune("mi") && Some(b) == self.rune(r));
        if g != self.small[0] { None } else if way("to") { Some((song, false)) } else if way("te") { Some((song, true)) } else { None }
    }
    /// The qualities of a thing, as `world` numbers them.
    fn own(&self, d: Tree) -> Option<usize> { ["le", "pe", "te", "pi", "me"].iter().position(|r| self.rune(r) == Some(d)) }
    /// What was said first isn't forgotten: ice is water that lasts, and it is water again when its time is taken. Said twice counts twice.
    pub fn says(&self, t: &Trees, d: Tree) -> Says {
        if let Some(q) = self.own(d) { return vec![(q, true)] }
        let Some((g, a, b)) = self.parts(t, d) else { return vec![] };
        if g == self.pa { return self.says(t, a) }
        if g == self.small[5] {
            if let Some(q) = self.own(a) { return vec![(q, false)] }
            return match self.parts(t, a) { Some((g, x, y)) if g == self.small[4] => match (self.own(x), self.own(y)) { (Some(x), Some(y)) => vec![(x, false), (y, false)], _ => vec![] }, _ => vec![] };
        }
        if g != self.small[0] { return vec![] }
        let mut l = self.says(t, a);
        if self.quality(t, b) { l.extend(self.says(t, b)) }
        l
    }
    fn quality(&self, t: &Trees, d: Tree) -> bool {
        self.own(d).is_some() || self.parts(t, d).is_some_and(|(g, a, b)| if g == self.pa || g == self.small[5] { self.quality(t, a) } else { g == self.small[0] && self.own(a) == Some(4) && self.quality(t, b) })
    }
    /// Whether it can be made by naming it: a thing of form or breath, a way, or a deed. Not a time, a song, a share or a where.
    pub fn a_thing(&self, t: &Trees, d: Tree) -> bool {
        if matches!(self.own(d), Some(0 | 1)) || d == self.way { return true }
        let Some((g, a, b)) = self.parts(t, d) else { return false };
        if self.a_deed(t, d) { return true }
        if g == self.small[0] && (Some(b) == self.rune("ma") || Some(b) == self.rune("ta")) { return false }
        (g == self.small[0] || g == self.pa) && self.a_thing(t, a)
    }
    pub fn a_deed(&self, t: &Trees, d: Tree) -> bool { t.pair(d).is_some_and(|(g, _)| g == self.small[1] || g == self.small[2]) }
    /// Sung alone, the name of a thing calls it.
    pub fn a_name_alone(&self, t: &Trees, d: Tree) -> bool { d != self.way && t.pair(d).is_some_and(|p| p.0 == self.small[0]) && self.a_thing(t, d) }
    pub fn rune(&self, r: &str) -> Option<Tree> { RUNES.iter().position(|x| *x == r).map(|i| self.runes[i]) }
    fn deed(&self, t: &mut Trees, tag: &str, a: Tree, b: Tree) -> Tree {
        let tag = match tag {
            "mu" => self.small[0], "lu" => self.small[1], "pu" => self.small[2], "tu" => self.small[3], "li" => self.small[4], "la" => self.small[5],
            "pa" => self.pa, "name" => self.name, _ => self.share,
        };
        let ab = t.fork(a, b);
        t.fork(tag, ab)
    }
    /// A memory with a watcher, "D to mu": what was seen, read or shown. Never the same as having done it.
    pub fn seen(&self, t: &Trees, memory: Tree) -> Option<Tree> {
        self.ends_in(t, memory, "to")
    }
    /// How many runes it takes to sing this. A song may say the same word many times over, so each part is counted once and remembered.
    pub fn length(&self, t: &Trees, song: Tree) -> u64 {
        let (mut known, mut left) = (BTreeMap::new(), vec![song]);
        while let Some(&x) = left.last() {
            let parts = t.pair(x).filter(|_| !self.runes.contains(&x)).and_then(|(tag, ab)| Some((tag, t.pair(ab)?)));
            let (rest, own) = match parts {
                None => (vec![], 1),
                Some((g, (a, _))) if g == self.small[5] => (vec![a], 1),
                Some((g, (a, n))) if g == self.pa => (vec![a], 2 * std::iter::successors(t.unnat(n), |n| Some(n / 19).filter(|n| *n > 0)).count() as u64),
                Some((g, (a, _))) if g == self.share => (vec![a], 6),
                Some((g, (a, _))) if g == self.name => (vec![], t.unlist(a).map_or(1, |l| l.len() as u64)),
                Some((_, (a, b))) => (vec![a, b], 1),
            };
            let todo: Vec<Tree> = rest.iter().filter(|r| !known.contains_key(*r)).copied().collect();
            if todo.is_empty() {
                known.insert(x, rest.iter().fold(own, |n, r| n.saturating_add(known[r])));
                left.pop();
            } else { left.extend(todo) }
        }
        known[&song]
    }
    /// How much a law says about what has to happen. Every rune of its whens counts one, and the same when counts once.
    /// "ma" and "not" count nothing. "Or" says no more than its shorter side, and so does denying two things at once: both let more through.
    pub fn exact(&self, t: &Trees, mut song: Tree) -> u64 {
        let mut whens: Vec<Tree> = vec![];
        while let Some((when, then)) = self.both(t, song, 0) {
            let Some((pi, w)) = self.both(t, when, 0) else { break };
            if Some(pi) != self.rune("pi") { break }
            if !whens.contains(&w) { whens.push(w) }
            song = then;
        }
        let (mut known, mut left): (BTreeMap<(Tree, bool), u64>, Vec<_>) = (BTreeMap::new(), whens.iter().map(|w| (*w, false)).collect());
        while let Some(&(x, no)) = left.last() {
            // what has to be counted first, and how those make this
            let (rest, sum): (Vec<(Tree, bool)>, fn(&[u64]) -> u64) = match t.pair(x).filter(|_| !self.runes.contains(&x)).and_then(|(g, ab)| Some((g, t.pair(ab)?))) {
                None => (vec![], if self.rune("ma") == Some(x) { |_| 0 } else { |_| 1 }),
                Some((g, (a, _))) if g == self.small[5] => (vec![(a, !no)], |n| n[0]),
                Some((g, _)) if g == self.name => (vec![], |_| 1),
                Some((g, (a, _))) if g == self.pa || g == self.share => (vec![(a, no)], if no { |n| n[0] } else { |n| n[0].saturating_add(1) }),
                Some((g, (a, b))) => (vec![(a, no), (b, no)], if no != (g == self.small[4]) { |n| n[0].min(n[1]) } else { |n| n[0].saturating_add(n[1]).saturating_add(1) }),
            };
            let todo: Vec<_> = rest.iter().filter(|r| !known.contains_key(*r)).copied().collect();
            if todo.is_empty() {
                known.insert((x, no), sum(&rest.iter().map(|r| known[r]).collect::<Vec<_>>()));
                left.pop();
            } else { left.extend(todo) }
        }
        whens.iter().fold(0, |n, w| n.saturating_add(known[&(*w, false)]))
    }
    fn both(&self, t: &Trees, d: Tree, tag: usize) -> Option<(Tree, Tree)> { t.pair(d).filter(|p| p.0 == self.small[tag]).and_then(|p| t.pair(p.1)) }
    /// The words of a space nobody has added to.
    pub fn words(&self, t: &mut Trees) -> Words {
        let mut w = Words::default();
        for (name, runes) in WORDS { let x = self.assemble(t, &w, runes).expect("built-in words are in runes"); w.insert(name.into(), x); }
        w
    }

    pub fn assemble(&self, t: &mut Trees, words: &Words, line: &str) -> Result<Tree, Fizzle> {
        let sung = tokens(line).ok_or(Fizzle::NotRunes)?;
        let said = |i: usize| sung.get(i).map_or("", |s| s.as_str());
        let digit = |i: usize| DIGITS.iter().position(|d| *d == said(i)).map(|d| d as u64);
        let (mut st, mut i) = (vec![], 0);
        while i < sung.len() {
            let w = said(i);
            match w {
                "mu" | "lu" | "pu" | "tu" | "li" => {
                    let (Some(b), Some(a)) = (st.pop(), st.pop()) else { return Err(Fizzle::Missing) };
                    st.push(self.deed(t, w, a, b));
                }
                "la" => { let a = st.pop().ok_or(Fizzle::NotWhat)?; st.push(self.deed(t, "la", a, LEAF)) }
                // a share, more than so many parts in so many: pa ma pa X pa Y
                "pa" if said(i + 1) == "ma" && said(i + 2) == "pa" => {
                    let (Some(a), "pa", Some(n), Some(m)) = (st.pop(), said(i + 4), digit(i + 3), digit(i + 5)) else { return Err(Fizzle::NotAShare) };
                    let (n, m) = (t.nat(n), t.nat(m));
                    let nm = t.fork(n, m);
                    st.push(self.deed(t, "share", a, nm));
                    i += 5;
                }
                // a count, nineteen to a place, each digit after its own pa
                "pa" => {
                    let (mut n, start) = (0u64, i);
                    while let ("pa", Some(d)) = (said(i), digit(i + 1)) {
                        n = n.checked_mul(19).and_then(|n| n.checked_add(d)).filter(|n| *n < 1 << 53).ok_or(Fizzle::NotANumber)?;
                        i += 2;
                    }
                    if i == start { return Err(Fizzle::NotANumber) }
                    i -= 1;
                    let a = st.pop().ok_or(Fizzle::NotANumber)?;
                    let n = t.nat(n);
                    st.push(self.deed(t, "pa", a, n));
                }
                _ => {
                    let named = matches!((said(i + 1), said(i + 2), said(i + 3)), ("mep" | "me", "mu", "mu"));
                    st.push(if let Some(r) = self.rune(w) { r }
                        else if named { let n = spell(t, w); self.deed(t, "name", n, LEAF) }
                        else { words.get(w).ok_or_else(|| Fizzle::Nobody(w.into()))? });
                }
            }
            i += 1;
        }
        match st[..] { [one] => Ok(one), _ => Err(Fizzle::LeftOver) }
    }
}

/// A word's spelling as a list of numbers, a being 1.
fn spell(t: &mut Trees, w: &str) -> Tree {
    let letters: Vec<Tree> = w.bytes().map(|c| t.nat((c - b'a' + 1) as u64)).collect();
    t.list(&letters)
}
pub fn spelled(t: &Trees, name: Tree) -> Option<String> {
    let (_, n) = t.pair(name)?;
    let (n, _) = t.pair(n)?;
    t.unlist(n)?.into_iter().map(|c| t.unnat(c).filter(|c| (1..=26).contains(c)).map(|c| (b'a' + c as u8 - 1) as char)).collect()
}

/// Splits a line into runes and words. Spaces and marks don't matter: a syllable takes a last consonant unless a vowel follows it.
pub fn tokens(line: &str) -> Option<Vec<String>> {
    let s: Vec<char> = line.to_ascii_lowercase().chars().filter(|c| c.is_ascii_lowercase()).collect();
    let is = |set: &str, i: usize| s.get(i).is_some_and(|c| set.contains(*c));
    let (mut o, mut i) = (vec![], 0);
    while i < s.len() {
        if !is("mlpt", i) || !is("aoeui", i + 1) { return None }
        let mut end = i + 2;
        if is("aoeui", end) { end += 1 }
        if is("mlpt", end) && !is("aoeui", end + 1) { end += 1 }
        o.push(s[i..end].iter().collect());
        i = end;
    }
    Some(o)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_read_the_same_without_spaces() {
        for l in ["pi peal leal pu mu leip lial pu mu", "le lom mu peal mu", "ma la mom pu", "le leal mu pi la mu leit mep mu mu"] {
            assert_eq!(tokens(l).unwrap().join(" "), l);
            assert_eq!(tokens(&l.replace(' ', "")), tokens(l));
        }
        assert_eq!(tokens("hello"), None);
        assert_eq!(tokens(""), Some(vec![]));
    }

    #[test]
    fn a_word_is_its_runes() {
        let mut t = Trees::default();
        let s = Signs::new(&mut t);
        let w = s.words(&mut t);
        for (name, runes) in WORDS {
            for tail in ["leal mu", "lo pu", "la"] {
                assert_eq!(s.assemble(&mut t, &w, &format!("{name} {tail}")), s.assemble(&mut t, &w, &format!("{runes} {tail}")), "{name}");
            }
        }
    }

    #[test]
    fn a_song_is_as_long_as_its_runes() {
        let mut t = Trees::default();
        let s = Signs::new(&mut t);
        let mut w = s.words(&mut t);
        for (l, n) in [("le", 1), ("le la", 2), ("le pa ti", 3), ("le pa pa pa ma", 5), ("le pa ma pa pa pa ta", 7), ("lom", 3), ("pi to pi mu mu to lo mu mu", 9)] {
            let x = s.assemble(&mut t, &w, l).unwrap();
            assert_eq!(s.length(&t, x), n, "{l}");
        }
        // a word of words of words is long, and still quick to measure
        for _ in 0..80 { let x = s.assemble(&mut t, &w, "lom lom mu").unwrap(); w.insert("lom".into(), x); }
        assert_eq!(s.length(&t, w.get("lom").unwrap()), u64::MAX);
    }

    #[test]
    fn a_law_that_says_more_is_more_exact() {
        let mut t = Trees::default();
        let s = Signs::new(&mut t);
        let w = s.words(&mut t);
        let mut exact = |when: &str| { let law = s.assemble(&mut t, &w, &format!("{when} me la mu")).unwrap(); s.exact(&t, law) };
        let (anything, one, both) = (exact("pi ma mu"), exact("pi peal mu"), exact("pi peal leip mu mu"));
        assert!(anything == 0 && anything < one && one < both);
        assert_eq!(exact("pi peal leal li mu"), one, "either lets more through");
        assert!(exact("pi le pe li la mu") > exact("pi le pe mu la mu"), "neither says more than not both");
        assert_eq!(exact("pi le la mu"), exact("pi le mu"));
    }
    #[test]
    fn nonsense_fizzles_and_never_hangs() {
        let mut t = Trees::default();
        let s = Signs::new(&mut t);
        let w = s.words(&mut t);
        for (l, why) in [("le pa", Fizzle::NotANumber), ("pa ma", Fizzle::NotANumber), ("le pa ma pa", Fizzle::NotAShare), ("la", Fizzle::NotWhat), ("le mu", Fizzle::Missing),
            ("le lo", Fizzle::LeftOver), ("", Fizzle::LeftOver), ("leit", Fizzle::Nobody("leit".into())), ("dog", Fizzle::NotRunes)] {
            assert_eq!(s.assemble(&mut t, &w, l), Err(why), "{l}");
        }
        assert_eq!(s.assemble(&mut t, &w, &("le ".to_string() + &"pa ti ".repeat(40))), Err(Fizzle::NotANumber));
    }
}
