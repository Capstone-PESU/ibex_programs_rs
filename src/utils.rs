use core::arch::asm;

const SIM_CTRL_BASE: *mut u32 = 0x20000 as *mut u32;
pub const SIM_CTRL_OUT: usize = 0x0; // Offset for output register
pub const SIM_CTRL_CTRL: usize = 0x8; // Offset for control register

pub unsafe fn put_char(c: u8) {
    unsafe { SIM_CTRL_BASE.add(SIM_CTRL_OUT).write_volatile(c as u32) };
}

pub unsafe fn print_str(s: &str) {
    for &b in s.as_bytes() {
        // same-module call: no `crate::` needed
        unsafe { put_char(b) };
    }
}

pub unsafe fn halt() -> ! {
    unsafe { (0x20008 as *mut u32).write_volatile(1) };
    loop {}
}

pub unsafe fn pcount_enable() {
    // Reset performance counters / event counters to zero via CSRs
    unsafe {
        asm!(
            "csrw minstret,       x0",
            "csrw mcycle,         x0",
            "csrw mhpmcounter3,   x0",
            "csrw mhpmcounter4,   x0",
            "csrw mhpmcounter5,   x0",
            "csrw mhpmcounter6,   x0",
            "csrw mhpmcounter7,   x0",
            "csrw mhpmcounter8,   x0",
            "csrw mhpmcounter9,   x0",
            "csrw mhpmcounter10,  x0",
            "csrw mhpmcounter11,  x0",
            "csrw mhpmcounter12,  x0",
            "csrw mhpmcounter13,  x0",
            "csrw mhpmcounter14,  x0",
            "csrw mhpmcounter15,  x0",
            "csrw mhpmcounter16,  x0",
            "csrw mhpmcounter17,  x0",
            "csrw mhpmcounter18,  x0",
            "csrw mhpmcounter19,  x0",
            "csrw mhpmcounter20,  x0",
            "csrw mhpmcounter21,  x0",
            "csrw mhpmcounter22,  x0",
            "csrw mhpmcounter23,  x0",
            "csrw mhpmcounter24,  x0",
            "csrw mhpmcounter25,  x0",
            "csrw mhpmcounter26,  x0",
            "csrw mhpmcounter27,  x0",
            "csrw mhpmcounter28,  x0",
            "csrw mhpmcounter29,  x0",
            "csrw mhpmcounter30,  x0",
            "csrw mhpmcounter31,  x0",
            "csrw minstreth,      x0",
            "csrw mcycleh,        x0",
            "csrw mhpmcounter3h,  x0",
            "csrw mhpmcounter4h,  x0",
            "csrw mhpmcounter5h,  x0",
            "csrw mhpmcounter6h,  x0",
            "csrw mhpmcounter7h,  x0",
            "csrw mhpmcounter8h,  x0",
            "csrw mhpmcounter9h,  x0",
            "csrw mhpmcounter10h, x0",
            "csrw mhpmcounter11h, x0",
            "csrw mhpmcounter12h, x0",
            "csrw mhpmcounter13h, x0",
            "csrw mhpmcounter14h, x0",
            "csrw mhpmcounter15h, x0",
            "csrw mhpmcounter16h, x0",
            "csrw mhpmcounter17h, x0",
            "csrw mhpmcounter18h, x0",
            "csrw mhpmcounter19h, x0",
            "csrw mhpmcounter20h, x0",
            "csrw mhpmcounter21h, x0",
            "csrw mhpmcounter22h, x0",
            "csrw mhpmcounter23h, x0",
            "csrw mhpmcounter24h, x0",
            "csrw mhpmcounter25h, x0",
            "csrw mhpmcounter26h, x0",
            "csrw mhpmcounter27h, x0",
            "csrw mhpmcounter28h, x0",
            "csrw mhpmcounter29h, x0",
            "csrw mhpmcounter30h, x0",
            "csrw mhpmcounter31h, x0",
            options(nostack, nomem, preserves_flags)
        );
    }
}
