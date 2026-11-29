#![no_std]
#![no_main]
#![feature(unboxed_closures)]

use xunil::print;

extern crate alloc;

pub mod desktop;
pub mod framebuffer;
pub mod input;

use crate::{desktop::main_loop, framebuffer::map_framebuffer};

#[unsafe(no_mangle)]
extern "C" fn main(_argc: i32, _argv: *const *const u8) -> i32 {
    print("Starting XunilOS...\n");

    print("Mapping Framebuffer...\n");
    unsafe { map_framebuffer() };

    main_loop();
}
