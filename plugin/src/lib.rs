#![no_std]

use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use forge::log::prelude::*;

const N: usize = 0x500;
const Z: AtomicU32 = AtomicU32::new(0);
static SNAP: [AtomicU32; N] = [Z; N];
static NOISY: [AtomicU32; N] = [Z; N];
static CH: [AtomicU32; N] = [Z; N];
static FRAME: AtomicU32 = AtomicU32::new(0);
static PLAYER: AtomicU32 = AtomicU32::new(0);
static BUDGET: AtomicU32 = AtomicU32::new(2000);

fn find_player() -> u32 {
    unsafe {
        let sp = forge::sys::singleton::forge_singleton_getInstanceByName(b"sPlayer\0".as_ptr()) as usize;
        if sp < 0x10000 {
            return 0;
        }
        for i in 0..4usize {
            let p = core::ptr::read_volatile((sp + 0x1c + i * 4) as *const u32) as usize;
            if p >= 0x10000 {
                let f = core::ptr::read_volatile((p + 0x13cc) as *const u8);
                if f & 1 != 0 {
                    return p as u32;
                }
            }
        }
    }
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onUpdate() {
    let p = find_player();
    if p == 0 {
        PLAYER.store(0, Relaxed);
        FRAME.store(0, Relaxed);
        return;
    }
    if PLAYER.load(Relaxed) != p {
        PLAYER.store(p, Relaxed);
        FRAME.store(0, Relaxed);
        for i in 0..N {
            NOISY[i].store(0, Relaxed);
            CH[i].store(0, Relaxed);
        }
        info!("[INSP] pemain lokal ketemu: {:#x}", p);
    }
    let f = FRAME.fetch_add(1, Relaxed) + 1;
    let base = p as usize;
    for i in 0..N {
        let v = unsafe { core::ptr::read_volatile((base + i * 4) as *const u32) };
        if f == 1 {
            SNAP[i].store(v, Relaxed);
            continue;
        }
        let old = SNAP[i].load(Relaxed);
        if v == old {
            continue;
        }
        SNAP[i].store(v, Relaxed);
        if f < 600 {
            NOISY[i].store(1, Relaxed);
        } else if NOISY[i].load(Relaxed) == 0 {
            let c = CH[i].fetch_add(1, Relaxed);
            if c < 12 && BUDGET.load(Relaxed) > 0 {
                BUDGET.fetch_sub(1, Relaxed);
                info!("[INSP] f={} +{:#x} {:#x} -> {:#x}", f, i * 4, old, v);
            }
        }
    }
    if f == 600 {
        info!("[INSP] siap, mulai catat perubahan");
    }
    if f % 300 == 0 {
        info!("[INSP] alive f={} player={:#x} budget={}", f, p, BUDGET.load(Relaxed));
    }
}

#[forge::entry]
fn main() {
    let _ = forge::log::init();
    info!("[INSP] pengamat pemain mulai (tanpa hook)");
}
