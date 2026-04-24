ARCH ?= x86_64

ifeq ($(ARCH),x86_64)
  TARGET   := x86_64-unknown-none
  USER_TARGET := x86_64-unknown-none
  QEMU     := qemu-system-x86_64
  NEED_ISO := 1
else ifeq ($(ARCH),riscv64)
  TARGET   := riscv64gc-unknown-none-elf
  USER_TARGET := riscv64gc-unknown-none-elf
  QEMU     := qemu-system-riscv64
  NEED_ISO := 0
else ifeq ($(ARCH),aarch64)
  TARGET   := aarch64-unknown-none
  USER_TARGET := aarch64-unknown-none
  QEMU     := qemu-system-aarch64
  NEED_ISO := 0
else
  $(error Unknown ARCH=$(ARCH). Use x86_64, riscv64, or aarch64)
endif

KERNEL   := target/$(TARGET)/debug/kernel
KERNEL_BIN:= target/kernel.bin
USER_ELF := user/target/$(USER_TARGET)/debug/user
USER_BIN := target/user.bin
ISO      := rl4.iso

.PHONY: all build run clean user-bin iso

all: build
	rust-objcopy --binary-architecture=$(ARCH) -O binary $(KERNEL) $(KERNEL_BIN) 2>/dev/null || \
		objcopy -O binary $(KERNEL) $(KERNEL_BIN)
	scp $(KERNEL) yfblock@gmk.alexbd.cn:/srv/tftp/kernel.bin

user-bin:
	@mkdir -p target
	cd user && cargo build --target $(USER_TARGET)
	rust-objcopy --binary-architecture=$(ARCH) -O binary $(USER_ELF) $(USER_BIN) 2>/dev/null || \
		objcopy -O binary $(USER_ELF) $(USER_BIN)

build: user-bin
	cargo build -p kernel --target $(TARGET)

ifeq ($(NEED_ISO),1)
iso: build
	@mkdir -p isodir/boot/grub
	@cp $(KERNEL) isodir/boot/kernel.elf
	@echo 'set timeout=0'                      >  isodir/boot/grub/grub.cfg
	@echo 'set default=0'                      >> isodir/boot/grub/grub.cfg
	@echo 'menuentry "rl4" {'                  >> isodir/boot/grub/grub.cfg
	@echo '    multiboot2 /boot/kernel.elf'    >> isodir/boot/grub/grub.cfg
	@echo '    boot'                            >> isodir/boot/grub/grub.cfg
	@echo '}'                                   >> isodir/boot/grub/grub.cfg
	grub2-mkrescue -o $(ISO) isodir/ 2>/dev/null

run: iso
	$(QEMU) -cdrom $(ISO) -nographic -no-reboot
else ifeq ($(ARCH),riscv64)
run: build
	$(QEMU) -machine virt -bios default -kernel $(KERNEL) -nographic -no-reboot
else ifeq ($(ARCH),aarch64)
run: build
	$(QEMU) -machine virt -cpu cortex-a57 -kernel $(KERNEL) -nographic -no-reboot
endif

restart:
	cd ../auto-restart/ && .venv/bin/python mijia_plug.py off --name "yutai_socket"
	sleep 0.2
	cd ../auto-restart/ && .venv/bin/python mijia_plug.py on --name "yutai_socket"

monitor:
	ssh -t yfblock@gmk.alexbd.cn minicom -D /dev/ttyUSB0
	cd ../auto-restart/ && .venv/bin/python mijia_plug.py off --name "yutai_socket"

clean:
	cargo clean
	cd user && cargo clean
	rm -rf isodir $(ISO) $(USER_BIN)
