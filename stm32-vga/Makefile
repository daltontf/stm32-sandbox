name = stm32_vga

openocd = /mnt/c/Products/OpenOCD-20190828-0.10.0/bin/openocd.exe

build-release:
	cargo build --release

build-debug:
	cargo build

bin-release:	build-release
	arm-none-eabi-objcopy -O binary   target/thumbv7m-none-eabi/release/$(name) $(name).bin

bin-debug:		build-debug
	arm-none-eabi-objcopy -O binary   target/thumbv7m-none-eabi/debug/$(name) $(name).bin
	
flash:	$(name).bin
	# ${openocd} -f openocd.cfg -c init -c "reset halt" -c "flash write_image erase ${name}.bin 0x08000000" -c "verify_image ${name}.bin" -c reset -c shutdown
	cp  $(name).bin /mnt/c/temp
	echo "init; reset halt; flash write_image erase C:/temp/${name}.bin  0x08000000; reset" | netcat -q1 localhost 4444

debug:
	gdb-multiarch --eval-command="target remote localhost:3333" target/thumbv7m-none-eabi/debug/$(name)
