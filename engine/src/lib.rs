//! The Seven Helms engine, step 1: one space, one keeper, no network.
//!
//! `tree` runs programs, `core` holds the programs that say what songs mean, `song` reads a sung line,
//! `world` keeps the things in a space, `sign` says who sang it, `space` takes turns in order and checks them,
//! `log` keeps the turns in a file, `solo` is one person playing alone, `watch` shows how a song was sung, and `web` is the door a browser uses.

pub mod cbor;
pub mod core;
pub mod log;
pub mod sign;
pub mod solo;
pub mod song;
pub mod space;
pub mod tree;
pub mod watch;
#[cfg(target_arch = "wasm32")]
mod web;
pub mod world;
