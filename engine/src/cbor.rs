//! The few shapes of CBOR (RFC 8949) the engine writes: whole numbers, bytes, text, lists, and yes or no.
//! There is exactly one spelling for each value, and reading refuses any other, because fingerprints and signatures
//! are taken over these bytes.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bad {
    /// The bytes stop in the middle of a value. This is what a write that was cut short leaves behind.
    Short,
    /// The bytes say something the engine never writes.
    Wrong,
}

#[derive(Default)]
pub struct Writer(pub Vec<u8>);

impl Writer {
    fn head(&mut self, major: u8, n: u64) -> &mut Self {
        let m = major << 5;
        match n {
            0..=23 => self.0.push(m | n as u8),
            24..=0xff => self.0.extend([m | 24, n as u8]),
            0x100..=0xffff => { self.0.push(m | 25); self.0.extend((n as u16).to_be_bytes()) }
            0x1_0000..=0xffff_ffff => { self.0.push(m | 26); self.0.extend((n as u32).to_be_bytes()) }
            _ => { self.0.push(m | 27); self.0.extend(n.to_be_bytes()) }
        }
        self
    }
    pub fn num(&mut self, n: u64) -> &mut Self { self.head(0, n) }
    pub fn bytes(&mut self, b: &[u8]) -> &mut Self { self.head(2, b.len() as u64); self.0.extend(b); self }
    pub fn text(&mut self, s: &str) -> &mut Self { self.head(3, s.len() as u64); self.0.extend(s.as_bytes()); self }
    /// A list of `n` values, which the caller writes next.
    pub fn list(&mut self, n: usize) -> &mut Self { self.head(4, n as u64) }
    pub fn yes(&mut self, b: bool) -> &mut Self { self.0.push(if b { 0xf5 } else { 0xf4 }); self }
    /// Bytes that are already one finished value.
    pub fn raw(&mut self, b: &[u8]) -> &mut Self { self.0.extend(b); self }
}

pub struct Reader<'a> { all: &'a [u8], pub at: usize }

impl<'a> Reader<'a> {
    pub fn new(all: &'a [u8]) -> Self { Reader { all, at: 0 } }
    pub fn done(&self) -> bool { self.at == self.all.len() }
    /// What was read since `from`.
    pub fn since(&self, from: usize) -> &'a [u8] { &self.all[from..self.at] }
    fn take(&mut self, n: usize) -> Result<&'a [u8], Bad> {
        let end = self.at.checked_add(n).filter(|e| *e <= self.all.len()).ok_or(Bad::Short)?;
        let b = &self.all[self.at..end];
        self.at = end;
        Ok(b)
    }
    fn head(&mut self, major: u8) -> Result<u64, Bad> {
        let first = self.take(1)?[0];
        if first >> 5 != major { return Err(Bad::Wrong) }
        let (size, least) = match first & 31 {
            n @ 0..=23 => return Ok(n as u64),
            24 => (1, 24),
            25 => (2, 0x100),
            26 => (4, 0x1_0000),
            27 => (8, 0x1_0000_0000),
            _ => return Err(Bad::Wrong),
        };
        let n = self.take(size)?.iter().fold(0u64, |n, b| n << 8 | *b as u64);
        if n < least { Err(Bad::Wrong) } else { Ok(n) }
    }
    pub fn num(&mut self) -> Result<u64, Bad> { self.head(0) }
    pub fn bytes(&mut self) -> Result<&'a [u8], Bad> {
        let n = self.head(2)?;
        self.take(usize::try_from(n).map_err(|_| Bad::Wrong)?)
    }
    pub fn fixed<const N: usize>(&mut self) -> Result<[u8; N], Bad> { self.bytes()?.try_into().map_err(|_| Bad::Wrong) }
    pub fn text(&mut self) -> Result<&'a str, Bad> {
        let n = self.head(3)?;
        std::str::from_utf8(self.take(usize::try_from(n).map_err(|_| Bad::Wrong)?)?).map_err(|_| Bad::Wrong)
    }
    /// How many values follow. Each takes at least a byte, so a list can't claim to be longer than what is left.
    pub fn list(&mut self) -> Result<usize, Bad> {
        let n = self.head(4)?;
        if n > (self.all.len() - self.at) as u64 { Err(Bad::Short) } else { Ok(n as usize) }
    }
    pub fn exactly(&mut self, n: usize) -> Result<(), Bad> { if self.head(4)? == n as u64 { Ok(()) } else { Err(Bad::Wrong) } }
    /// Exactly these bytes, for the few fixed parts that other standards ask for.
    pub fn expect(&mut self, b: &[u8]) -> Result<(), Bad> { if self.take(b.len())? == b { Ok(()) } else { Err(Bad::Wrong) } }
    pub fn yes(&mut self) -> Result<bool, Bad> { match self.take(1)?[0] { 0xf5 => Ok(true), 0xf4 => Ok(false), _ => Err(Bad::Wrong) } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_have_one_spelling() {
        for n in [0, 23, 24, 255, 256, 65535, 65536, u32::MAX as u64, 1 << 32, u64::MAX] {
            let mut w = Writer::default();
            w.num(n);
            assert_eq!(Reader::new(&w.0).num(), Ok(n));
        }
        for long in [&[0x18u8, 5][..], &[0x19, 0, 200], &[0x1a, 0, 0, 1, 0], &[0x1b, 0, 0, 0, 0, 1, 0, 0, 0]] {
            assert_eq!(Reader::new(long).num(), Err(Bad::Wrong));
        }
    }

    #[test]
    fn a_cut_write_reads_as_short() {
        let mut w = Writer::default();
        w.list(3).num(70000).text("leip").bytes(&[1, 2, 3]);
        let read = |b: &[u8]| { let mut r = Reader::new(b); r.exactly(3)?; r.num()?; r.text()?; r.bytes().map(|_| ()) };
        assert_eq!(read(&w.0), Ok(()));
        for n in 0..w.0.len() { assert_eq!(read(&w.0[..n]), Err(Bad::Short), "{n}") }
    }

    #[test]
    fn a_list_cannot_claim_more_than_there_is() {
        assert_eq!(Reader::new(&[0x9b, 255, 255, 255, 255, 255, 255, 255, 255]).list(), Err(Bad::Short));
        assert_eq!(Reader::new(&[0x5b, 255, 255, 255, 255, 255, 255, 255, 255]).bytes(), Err(Bad::Short));
    }
}
