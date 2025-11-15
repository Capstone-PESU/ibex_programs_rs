use core::arch::asm;

pub fn reserve_blocks(count: u32, fr: u32, read_mask: u16, write_mask: u16) {
    // fr is 1 bit, count is 10 bits
    // rs1 will be {fr, count, unused bits}
    // rs2 will be {read_mask, write_mask}
    let rs1: u32 = (fr << 31) | (count << 21);
    let rs2 = ((read_mask as u32) << 16) | (write_mask as u32);

    unsafe {
        asm!(
            ".insn r 0x2b, 0x0, 0x0, x0, {rs1}, {rs2}",
            rs1 = in(reg) rs1,
            rs2 = in(reg) rs2,
        );
    }

}