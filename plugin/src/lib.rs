#![no_std]

use forge::log::prelude::*;

#[forge::entry]
fn main() {
    let _ = forge::log::init();
    info!("[HELLO] plugin buatan HP jalan!");
}
