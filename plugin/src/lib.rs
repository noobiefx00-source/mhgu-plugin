#![no_std]

use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use forge::log::prelude::*;

const Z: AtomicU32 = AtomicU32::new(0);
static COUNT: [AtomicU32; 4] = [Z; 4];
static SEEN: [AtomicU32; 4] = [Z; 4];
static LAST: [AtomicU32; 16] = [Z; 16];
static BUDGET: AtomicU32 = AtomicU32::new(200);

fn rec(i: usize, a: u32, b: u32, c: u32, d: u32) {
    COUNT[i].fetch_add(1, Relaxed);
    LAST[i * 4].store(a, Relaxed);
    LAST[i * 4 + 1].store(b, Relaxed);
    LAST[i * 4 + 2].store(c, Relaxed);
    LAST[i * 4 + 3].store(d, Relaxed);
}

macro_rules! probe {
    ($name:ident, $off:literal, $idx:literal) => {
        #[forge::hook(offset = $off)]
        fn $name(a: u32, b: u32, c: u32, d: u32) -> u32 {
            rec($idx, a, b, c, d);
            original!(a, b, c, d)
        }
    };
}

probe!(h0, 0x170968, 0);
probe!(h1, 0x176ad0, 1);
probe!(h2, 0x9dd40, 2);
probe!(h3, 0x9d6f8, 3);

#[unsafe(no_mangle)]
pub extern "C" fn forge_onUpdate() {
    for i in 0..4 {
        let n = COUNT[i].load(Relaxed);
        if n != SEEN[i].load(Relaxed) && BUDGET.load(Relaxed) > 0 {
            SEEN[i].store(n, Relaxed);
            BUDGET.fetch_sub(1, Relaxed);
            info!(
                "[PROBE] h{} total={} a={:#x} b={:#x} c={:#x} d={:#x}",
                i, n,
                LAST[i * 4].load(Relaxed),
                LAST[i * 4 + 1].load(Relaxed),
                LAST[i * 4 + 2].load(Relaxed),
                LAST[i * 4 + 3].load(Relaxed)
            );
        }
    }
}

#[forge::entry]
fn main() {
    let _ = forge::log::init();
    let base = forge::mem::text_addr();
    info!("[PROBE] mulai v3 senyap, text_addr={:#x}", base as usize);
    forge::install_hook!(base, h0);
    forge::install_hook!(base, h1);
    forge::install_hook!(base, h2);
    forge::install_hook!(base, h3);
}
