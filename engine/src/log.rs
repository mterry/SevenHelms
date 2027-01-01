//! The log as it is kept: the founding, then each turn, one after another, only ever added to.
//! Each record is its length, a check on that length, and its bytes. So a write that was cut short can be told from damage.

use crate::space::{No, Space, fingerprint};

/// One record, ready to be added at the end.
pub fn record(body: &[u8]) -> Vec<u8> {
    let n = (body.len() as u32).to_be_bytes();
    [&n, &fingerprint(&n)[..4], body].concat()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Broken { Empty, Damaged { at: usize }, Turn { at: usize, no: No } }

/// The records, and how many of the bytes they take. What comes after was never finished and can go.
pub fn records(log: &[u8]) -> Result<(Vec<(usize, &[u8])>, usize), Broken> {
    let (mut out, mut at) = (vec![], 0);
    while at < log.len() {
        let rest = &log[at..];
        // some disks fill a write that was cut short with zeros
        if rest.len() < 8 || rest.iter().all(|b| *b == 0) { break }
        if rest[4..8] != fingerprint(&rest[..4])[..4] { return Err(Broken::Damaged { at }) }
        let n = u32::from_be_bytes(rest[..4].try_into().unwrap()) as usize;
        let Some(body) = rest.get(8..8 + n) else { break };
        out.push((at, body));
        at += 8 + n;
    }
    Ok((out, at))
}

/// Lives the whole log again from its founding, checking every signature, every turn and every state.
pub fn replay(log: &[u8]) -> Result<(Space, usize), Broken> {
    let (all, end) = records(log)?;
    let ((at, founding), turns) = all.split_first().ok_or(Broken::Empty)?;
    let mut space = Space::found(founding).map_err(|no| Broken::Turn { at: *at, no })?;
    for (at, t) in turns { space.live(t).map_err(|no| Broken::Turn { at: *at, no })?; }
    Ok((space, end))
}

#[cfg(not(target_arch = "wasm32"))]
pub use file::Book;
#[cfg(not(target_arch = "wasm32"))]
mod file {
    use super::*;
    use std::fs::{File, OpenOptions};
    use std::io::{Error, ErrorKind, Read, Result, Seek, SeekFrom, Write};
    use std::path::Path;

    /// A log in a file. Each turn is on the disk before anyone is told it happened.
    pub struct Book { file: File }

    impl Book {
        /// Begins a new one. It won't write over a file that is there.
        pub fn begin(path: &Path, founding: &[u8]) -> Result<Book> {
            let mut b = Book { file: OpenOptions::new().write(true).create_new(true).open(path)? };
            b.add(founding)?;
            Ok(b)
        }
        /// Opens one, lives it again, and clears away a last write that was never finished.
        pub fn open(path: &Path) -> Result<(Book, Space)> {
            let mut file = OpenOptions::new().read(true).write(true).open(path)?;
            let mut log = vec![];
            file.read_to_end(&mut log)?;
            let (space, end) = replay(&log).map_err(|e| Error::new(ErrorKind::InvalidData, format!("{e:?}")))?;
            if end < log.len() { file.set_len(end as u64)?; file.sync_all()? }
            file.seek(SeekFrom::Start(end as u64))?;
            Ok((Book { file }, space))
        }
        pub fn add(&mut self, body: &[u8]) -> Result<()> {
            self.file.write_all(&record(body))?;
            self.file.sync_data()
        }
    }
}
