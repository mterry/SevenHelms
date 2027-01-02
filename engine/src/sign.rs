//! Signed messages, in the standard form for them: COSE (RFC 9052) with Ed25519 (RFC 8032, algorithm -19 in RFC 9864).
//! Any other program that reads COSE can check who sang what, without this engine.

use crate::cbor::{Bad, Reader, Writer};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};

pub type Key = [u8; 32];
/// The map {1: -19}, which names the algorithm.
const ALGORITHM: [u8; 3] = [0xa1, 0x01, 0x32];
const EMPTY_MAP: [u8; 1] = [0xa0];
/// The map {4: ...}, which says whose key it is.
const WHOSE: [u8; 2] = [0xa1, 0x04];

fn sealed(purpose: &str, many: bool, payload: &[u8]) -> Vec<u8> {
    let mut w = Writer::default();
    if many { w.list(5).text("Signature").bytes(&[]) } else { w.list(4).text("Signature1") }.bytes(&ALGORITHM).bytes(purpose.as_bytes()).bytes(payload);
    w.0
}
fn good(key: &Key, message: &[u8], signature: &[u8; 64]) -> bool {
    VerifyingKey::from_bytes(key).is_ok_and(|k| k.verify_strict(message, &Signature::from_bytes(signature)).is_ok())
}
fn whose(w: &mut Writer, key: &SigningKey) { w.bytes(&ALGORITHM).raw(&WHOSE).bytes(key.verifying_key().as_bytes()); }
fn read_whose(r: &mut Reader) -> Result<Key, Bad> {
    if r.bytes()? != ALGORITHM { return Err(Bad::Wrong) }
    r.expect(&WHOSE)?;
    r.fixed()
}

/// One message with one signature.
pub fn sign(key: &SigningKey, purpose: &str, payload: &[u8]) -> Vec<u8> {
    let mut w = Writer::default();
    w.list(4);
    whose(&mut w, key);
    w.bytes(payload).bytes(&key.sign(&sealed(purpose, false, payload)).to_bytes());
    w.0
}
/// Who signed a message, and what it says, if the signature is good.
pub fn open<'a>(purpose: &str, message: &'a [u8]) -> Result<(Key, &'a [u8]), Bad> {
    let mut r = Reader::new(message);
    r.exactly(4)?;
    let key = read_whose(&mut r)?;
    let payload = r.bytes()?;
    if good(&key, &sealed(purpose, false, payload), &r.fixed()?) && r.done() { Ok((key, payload)) } else { Err(Bad::Wrong) }
}

/// One message with the signatures of several.
pub fn sign_together(keys: &[&SigningKey], purpose: &str, payload: &[u8]) -> Vec<u8> {
    let mut w = Writer::default();
    w.list(4).bytes(&[]).raw(&EMPTY_MAP).bytes(payload).list(keys.len());
    let m = sealed(purpose, true, payload);
    for key in keys { w.list(3); whose(&mut w, key); w.bytes(&key.sign(&m).to_bytes()); }
    w.0
}
/// What a message says, and everyone who signed it. One bad signature, or one person twice, spoils it all.
pub fn open_together<'a>(purpose: &str, message: &'a [u8]) -> Result<(Vec<Key>, &'a [u8]), Bad> {
    let mut r = Reader::new(message);
    r.exactly(4)?;
    if !r.bytes()?.is_empty() { return Err(Bad::Wrong) }
    r.expect(&EMPTY_MAP)?;
    let payload = r.bytes()?;
    let (m, mut keys) = (sealed(purpose, true, payload), vec![]);
    for _ in 0..r.list()? {
        r.exactly(3)?;
        let key = read_whose(&mut r)?;
        if keys.contains(&key) || !good(&key, &m, &r.fixed()?) { return Err(Bad::Wrong) }
        keys.push(key);
    }
    if r.done() { Ok((keys, payload)) } else { Err(Bad::Wrong) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key(n: u8) -> SigningKey { SigningKey::from_bytes(&[n; 32]) }

    #[test]
    fn a_changed_byte_spoils_a_signature() {
        let m = sign(&key(1), "a song", b"lo");
        assert_eq!(open("a song", &m), Ok((*key(1).verifying_key().as_bytes(), &b"lo"[..])));
        assert!(open("a turn", &m).is_err(), "signed for something else");
        for i in 0..m.len() { let mut x = m.clone(); x[i] ^= 1; assert!(open("a song", &x).is_err(), "byte {i}") }
    }
    #[test]
    fn nobody_signs_twice() {
        let (a, b) = (key(1), key(2));
        assert_eq!(open_together("t", &sign_together(&[&a, &b], "t", b"x")).unwrap().0.len(), 2);
        assert!(open_together("t", &sign_together(&[&a, &a], "t", b"x")).is_err());
    }
}
