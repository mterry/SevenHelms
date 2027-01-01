//! The door a browser uses: bytes in, bytes out. No other tools are needed to build it.

use crate::solo::{Solo, answer};

/// Room for a request of `n` bytes. The next call to `ask` takes it back.
#[unsafe(no_mangle)]
pub extern "C" fn room(n: usize) -> *mut u8 { Box::into_raw(vec![0u8; n].into_boxed_slice()) as *mut u8 }

/// Answers the request at `p`. The answer starts with its length in four bytes, and stays until the next one.
/// # Safety
/// `p` has to come from `room(n)`, and may be used once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ask(p: *mut u8, n: usize) -> *const u8 {
    static mut HERE: (Option<Solo>, Vec<u8>) = (None, Vec::new());
    let asked = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(p, n)) };
    let here = unsafe { &mut *std::ptr::addr_of_mut!(HERE) };      // a browser page has one thread
    let said = answer(&mut here.0, std::str::from_utf8(&asked).unwrap_or(""));
    here.1.clear();
    here.1.extend((said.len() as u32).to_le_bytes());
    here.1.extend(said.as_bytes());
    here.1.as_ptr()
}
