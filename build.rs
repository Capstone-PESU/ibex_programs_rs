
fn main() {
    let out = std::env::var("OUT_DIR").unwrap();
    let startup_asm = "src/crt0.S";

    let status = std::process::Command::new("riscv32-unknown-elf-gcc")
    .args(&["-c", "-march=rv32imc_zicsr_zifencei", "-mabi=ilp32", "-static", 
            "-mcmodel=medany", "-Wall", "-g", "-nostdlib", "-nostartfiles", "-ffreestanding", "-o", &format!("{}/crt0.o", out), startup_asm])
    .status()
    .expect("Failed to compile startup assembly");

    assert!(status.success(), "Assembly compilation failed");

    println!("cargo:rerun-if-changed={}", startup_asm);

    println!("cargo:rustc-link-search={}", out);
    println!("cargo:rustc-link-arg={}/crt0.o", out);
}