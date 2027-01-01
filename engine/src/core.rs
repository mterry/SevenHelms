//! The programs that say what songs mean. They are trees, kept as data and named by their fingerprints,
//! so a space can say exactly which ones it was founded on. The engine itself knows no material, creature or law.

use crate::cbor::Reader;
use crate::song::Signs;
use crate::tree::{Lines, Tree, Trees};

const BUILT: &[u8] = include_bytes!("../core/core.cbor");
/// Changes when the machine would count steps differently, or the engine would apply requests differently.
pub const ENGINE: u64 = 10;

#[derive(Clone)]
pub struct Core {
    /// Reads a song and a view, and answers with requests. The second of each pair calls up what a song names and isn't there.
    pub sing: [Tree; 2],
    /// Reads a song that waits, a view, and what happened.
    pub rule: [Tree; 2],
    /// Says what kind of happening a rule waits for.
    pub keyof: Tree,
    /// Says whether what someone faces is as described.
    pub ask: Tree,
    pub signs: Signs,
}

impl Core {
    pub fn load(t: &mut Trees) -> Core {
        let lines = Lines::from(&mut Reader::new(BUILT)).expect("core.cbor is well written");
        let all = t.read(&lines).expect("core.cbor is spelled the one right way");
        let [sing, rule, sing2, rule2, keyof, ask] = t.unlist(all).expect("a list")[..] else { panic!("core.cbor holds six trees") };
        Core { sing: [sing, sing2], rule: [rule, rule2], keyof, ask, signs: Signs::new(t) }
    }
    /// What a space writes down about the programs it runs on.
    pub fn fingerprint(&self, t: &mut Trees, calling: bool) -> [u8; 32] {
        let c = calling as usize;
        let all = t.list(&[self.sing[c], self.rule[c], self.keyof, self.ask]);
        t.lines(all).fingerprint()
    }
}
