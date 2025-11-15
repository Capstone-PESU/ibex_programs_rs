#![no_std]
#![no_main]

use core::arch::asm;

use crate::{mpu::reserve_blocks, utils::{halt, print_str}};

mod utils;
mod mpu;

#[unsafe(no_mangle)]
extern "C" fn kmain() { // for now let this be the reset vector
    unsafe {
        print_str("Hello, Ibex from rust!\n");

        reserve_blocks(5, 1, 0xC, 0xA);

        halt();
    }
}



#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    unsafe {
        print_str("PANIC!!!");
        halt();
    }
}

#[unsafe(no_mangle)]
extern "C" fn default_handler() -> ! {
    unsafe {
        print_str("Default interrupt handler invoked!\n");
        halt();
    }
}

#[unsafe(no_mangle)]
extern "C" fn simple_timer_handler() {
    unsafe {
        print_str("Timer interrupt handler invoked!\n");
    }
}