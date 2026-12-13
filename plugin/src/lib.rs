#![no_std]

use core::sync::atomic::{AtomicU32, Ordering};
use forge::log::prelude::*;

const Z: AtomicU32 = AtomicU32::new(0);
static COUNTS: [AtomicU32; 11] = [Z; 11];

fn tick(i: usize) {
    let n = COUNTS[i].fetch_add(1, Ordering::Relaxed) + 1;
    if n & (n - 1) == 0 {
        info!("[PROBE] h{} n={}", i, n);
    }
}

macro_rules! probe {
    ($name:ident, $off:literal, $idx:literal) => {
        #[forge::hook(offset = $off)]
        fn $name(a: u32, b: u32, c: u32, d: u32) -> u32 {
            tick($idx);
            original!(a, b, c, d)
        }
    };
}

probe!(h0, 0x170968, 0);
probe!(h1, 0x176ad0, 1);
probe!(h2, 0x9dd40, 2);
probe!(h3, 0x9d6f8, 3);
probe!(h4, 0x9dbf8, 4);
probe!(h5, 0x9dc98, 5);
probe!(h6, 0x11bde84, 6);
probe!(h7, 0x898ac0, 7);
probe!(h8, 0xb8909c, 8);
probe!(h9, 0xb8af04, 9);
probe!(h10, 0x18a48, 10);

#[forge::entry]
fn main() {
    let _ = forge::log::init();
    let base = forge::mem::text_addr();
    info!("[PROBE] mulai, text_addr={:#x}", base as usize);
    forge::install_hook!(base, h0);
    forge::install_hook!(base, h1);
    forge::install_hook!(base, h2);
    forge::install_hook!(base, h3);
    forge::install_hook!(base, h4);
    forge::install_hook!(base, h5);
    forge::install_hook!(base, h6);
    forge::install_hook!(base, h7);
    forge::install_hook!(base, h8);
    forge::install_hook!(base, h9);
    forge::install_hook!(base, h10);
}
