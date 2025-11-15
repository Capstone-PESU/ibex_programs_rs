final.elf: src/main.rs src/utils.rs src/crt0.S
	cargo build --release
	cp target/riscv32imc-unknown-none-elf/release/ibex_program final.elf
	riscv32-unknown-elf-objcopy -O binary final.elf final.bin
	srec_cat final.bin -binary -offset 0x0000 -byte-swap 4 -o final.vmem -vmem
	cp final.elf ../ibex
	cp final.vmem ../ibex
	cp final.bin ../ibex


clean:
	cargo clean
	rm final.elf final.bin final.vmem