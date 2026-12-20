# SPDX-License-Identifier: GPL-3.0-only
# KlastOS Build & QEMU Emulation Makefile
#
# Supported boards:
#   - rpi-zero     : Raspberry Pi Zero / Zero W (BCM2835, armv6k-none-eabihf, QEMU -M raspi0)  -> kernel.img
#   - rpi-zero2    : Raspberry Pi Zero 2 W / 3B+ (BCM2837, aarch64-unknown-none, QEMU -M raspi3b) -> kernel8.img
#   - orangepi-rv2 : Orange Pi RV2 (SpacemiT K1 RV64GCV + RVV 1.0, QEMU riscv64 -M virt)      -> klastos-rv2.bin
#   - x86-pc       : Legacy BIOS x86_64 PC (Limine boot protocol, QEMU -M pc)                 -> dist/klastos-x86_64-t61.iso

PROFILE            ?= release
BOARD              ?= rpi-zero2

ifeq ($(PROFILE),release)
    CARGO_PROFILE_FLAG := --release
    PROFILE_DIR        := release
else
    CARGO_PROFILE_FLAG :=
    PROFILE_DIR        := debug
endif

# Target 1: Raspberry Pi Zero / Zero W (32-bit ARMv6K)
RPI_ZERO_TARGET    := targets/armv6k-none-eabihf.json
RPI_ZERO_PKG       := klastos-bsp-rpi-zero
RPI_ZERO_ELF       := target/armv6k-none-eabihf/$(PROFILE_DIR)/klastos-rpi-zero
RPI_ZERO_IMG       := kernel.img
QEMU_ARM           ?= qemu-system-arm

# Target 2: Raspberry Pi Zero 2 W / Pi 3B+ (64-bit AArch64)
RPI_ZERO2_TARGET   := aarch64-unknown-none
RPI_ZERO2_PKG      := klastos-bsp-rpi3
RPI_ZERO2_ELF      := target/aarch64-unknown-none/$(PROFILE_DIR)/klastos-rpi-zero2
RPI_ZERO2_IMG      := kernel8.img
QEMU_AARCH64       ?= qemu-system-aarch64

# Target 3: Orange Pi RV2 (SpacemiT K1 64-bit RISC-V RV64GCV + 256-bit RVV 1.0)
RISCV64_TARGET     := riscv64gc-unknown-none-elf
ORANGEPI_RV2_PKG   := klastos-bsp-orangepi-rv2
ORANGEPI_RV2_ELF   := target/riscv64gc-unknown-none-elf/$(PROFILE_DIR)/klastos-orangepi-rv2
ORANGEPI_RV2_IMG   := klastos-rv2.bin
QEMU_RISCV64       ?= qemu-system-riscv64
QEMU_RV64_CPU      ?= rv64,v=true,vlen=256
QEMU_RV64_ICOUNT   ?= -icount shift=0

# Target 4: Legacy BIOS x86_64 PC (Limine boot protocol, ThinkPad T61 / QEMU `-M pc`)
X86_64_TARGET      := x86_64-unknown-none
X86_64_PKG         := klastos-bsp-x86-pc
X86_64_ELF         := target/x86_64-unknown-none/$(PROFILE_DIR)/klastos-x86-pc
X86_ISO_ROOT       := dist/iso-root-x86_64
X86_ISO            := dist/klastos-x86_64-t61.iso
QEMU_X86_64        ?= qemu-system-x86_64
LIMINE             ?= limine
XORRISO            ?= xorriso
# Directory with Limine's boot binaries (limine-bios-cd.bin, limine-bios.sys), e.g. /opt/homebrew/share/limine
LIMINE_SHARE       := $(dir $(shell command -v $(LIMINE) 2>/dev/null))../share/limine

# Leave QEMU_DISPLAY empty by default so QEMU opens its native GUI window (Cocoa/GTK/SDL)
# showing the VideoCore IV framebuffer alongside `-serial stdio`. Pass `QEMU_DISPLAY="-display none"`
# for headless runs.
QEMU_DISPLAY       ?=
SD_IMG             ?= sd.img
FIRMWARE_DIR       ?= firmware
QEMU_SD_FLAGS      ?= -sd $(SD_IMG)
QEMU_COMMON_FLAGS  ?= -serial stdio $(QEMU_DISPLAY) $(QEMU_SD_FLAGS) -no-reboot

# Detect sysroot and host triple for bundled Rust/LLVM tools and vendored rust-src
SYSROOT            := $(shell rustc --print sysroot)
HOST_TRIPLE        := $(shell rustc -vV | sed -n 's/^host: //p')
RUST_LIB_BIN       := $(SYSROOT)/lib/rustlib/$(HOST_TRIPLE)/bin
RUST_SRC_VENDOR    := $(SYSROOT)/lib/rustlib/src/rust/library/vendor

# Enable unstable build-std / json-target-spec on non-nightly (e.g. Homebrew) rustc automatically
IS_NIGHTLY         := $(findstring nightly,$(shell rustc --version))
ifeq ($(IS_NIGHTLY),)
    CARGO_ENV      += RUSTC_BOOTSTRAP=1
endif

# Auto-detect ELF cross-linker (`rust-lld` or `ld.lld`)
ifneq ($(shell command -v rust-lld 2>/dev/null),)
    LLD_BIN        := rust-lld
else ifneq ($(wildcard $(RUST_LIB_BIN)/rust-lld),)
    LLD_BIN        := $(RUST_LIB_BIN)/rust-lld
else ifneq ($(shell command -v ld.lld 2>/dev/null),)
    LLD_BIN        := $(shell command -v ld.lld)
else ifneq ($(wildcard /opt/homebrew/opt/lld/bin/ld.lld),)
    LLD_BIN        := /opt/homebrew/opt/lld/bin/ld.lld
else
    LLD_BIN        := rust-lld
endif
CARGO_ENV          += CARGO_TARGET_ARMV6K_NONE_EABIHF_LINKER="$(LLD_BIN)"
CARGO_ENV          += CARGO_TARGET_AARCH64_UNKNOWN_NONE_LINKER="$(LLD_BIN)"
CARGO_ENV          += CARGO_TARGET_RISCV64GC_UNKNOWN_NONE_ELF_LINKER="$(LLD_BIN)"
CARGO_ENV          += CARGO_TARGET_X86_64_UNKNOWN_NONE_LINKER="$(LLD_BIN)"

# Auto-detect objcopy (`rust-objcopy` or `llvm-objcopy`)
ifneq ($(shell command -v rust-objcopy 2>/dev/null),)
    OBJCOPY        := rust-objcopy
else ifneq ($(shell command -v llvm-objcopy 2>/dev/null),)
    OBJCOPY        := llvm-objcopy
else ifneq ($(wildcard /opt/homebrew/opt/llvm/bin/llvm-objcopy),)
    OBJCOPY        := /opt/homebrew/opt/llvm/bin/llvm-objcopy
else ifneq ($(wildcard $(RUST_LIB_BIN)/rust-objcopy),)
    OBJCOPY        := $(RUST_LIB_BIN)/rust-objcopy
else
    OBJCOPY        := llvm-objcopy
endif

# Auto-detect objdump for inspection
ifneq ($(shell command -v llvm-objdump 2>/dev/null),)
    OBJDUMP        := llvm-objdump
else ifneq ($(wildcard /opt/homebrew/opt/llvm/bin/llvm-objdump),)
    OBJDUMP        := /opt/homebrew/opt/llvm/bin/llvm-objdump
else
    OBJDUMP        := objdump
endif

# Build offline using local Cargo cache + bundled rust-src library
OFFLINE_FLAG       ?= --offline
VENDOR_FLAGS       := $(OFFLINE_FLAG)

SLIP_PIPE          ?= /tmp/klastos_slip

.PHONY: all build sd-img manual-pdf os-manual-pdf ai-manual-pdf wireo-pdf all-docs verify-pages test-examples test-services test-ai fetch-firmware fetch-firmware-synthetic \
        rpi-zero build-rpi-zero elf-rpi-zero run-rpi-zero run-net-rpi-zero run-elf-rpi-zero run-raspi1ap disasm-rpi-zero \
        rpi-zero2 build-rpi-zero2 elf-rpi-zero2 run-rpi-zero2 run-net-rpi-zero2 run-elf-rpi-zero2 disasm-rpi-zero2 \
        orangepi-rv2 build-orangepi-rv2 elf-orangepi-rv2 run-riscv64 run-orangepi-rv2 run-elf-riscv64 disasm-orangepi-rv2 \
        x86-pc build-x86-pc elf-x86-pc build-t61-iso run-x86_64 run-x86-pc disasm-x86-pc \
        run run-net run-elf disasm check-nostd clean

all: build

build: build-rpi-zero build-rpi-zero2 build-orangepi-rv2 build-x86-pc $(SD_IMG)

$(SD_IMG):
	python3 tools/mkfat32.py $(SD_IMG) --firmware-dir $(FIRMWARE_DIR)

sd-img:
	python3 tools/mkfat32.py $(SD_IMG) --firmware-dir $(FIRMWARE_DIR)

manual-pdf:
	bash tools/build_manual_pdf.sh --kids

os-manual-pdf:
	bash tools/build_manual_pdf.sh --os

ai-manual-pdf:
	bash tools/build_manual_pdf.sh --ai

wireo-pdf:
	bash tools/build_manual_pdf.sh --wireo

all-docs: verify-pages
	bash tools/build_manual_pdf.sh --all
	python3 tools/mkfat32.py $(SD_IMG) --firmware-dir $(FIRMWARE_DIR)

verify-pages:
	python3 tools/verify_pages_site.py

# Host-side check that every examples/en/*.ks and examples/ro/*.ks parses and both sets match.
# Runs cargo from outside the repo so the bare-metal defaults in .cargo/config.toml
# (custom JSON target + build-std) do not apply to this host test.
test-examples:
	cd /tmp && cargo test --manifest-path $(CURDIR)/Cargo.toml -p klastos-klastscript $(VENDOR_FLAGS) \
		--target-dir $(CURDIR)/target/host-tests --test examples_parse

test-services:
	cd /tmp && cargo test --manifest-path $(CURDIR)/Cargo.toml -p klastos-services $(VENDOR_FLAGS) \
		--target-dir $(CURDIR)/target/host-tests --lib --test welcome_and_shutdown

test-ai:
	cd /tmp && cargo test --manifest-path $(CURDIR)/Cargo.toml -p klast-ai $(VENDOR_FLAGS) \
		--target-dir $(CURDIR)/target/host-tests

fetch-firmware:
	python3 tools/fetch_firmware.py --dest-dir $(FIRMWARE_DIR) --sd-img $(SD_IMG)

fetch-firmware-synthetic:
	python3 tools/fetch_firmware.py --synthetic --dest-dir $(FIRMWARE_DIR) --sd-img $(SD_IMG)

# ==============================================================================
# Raspberry Pi Zero / Zero W (ARMv6K, BCM2835, QEMU `-M raspi0`)
# ==============================================================================
elf-rpi-zero:
	$(CARGO_ENV) cargo build -p $(RPI_ZERO_PKG) --target $(RPI_ZERO_TARGET) $(CARGO_PROFILE_FLAG) $(VENDOR_FLAGS)

$(RPI_ZERO_IMG): elf-rpi-zero
	$(OBJCOPY) --strip-all -O binary $(RPI_ZERO_ELF) $(RPI_ZERO_IMG)
	@ls -lh $(RPI_ZERO_ELF) $(RPI_ZERO_IMG)

build-rpi-zero: $(RPI_ZERO_IMG)

rpi-zero: build-rpi-zero

run-rpi-zero: $(RPI_ZERO_IMG) $(SD_IMG)
	@echo "==> Launching KlastOS ARMv6 in QEMU (-M raspi0) with VideoCore FB + FAT32 SD ($(SD_IMG)) + UART0..."
	@echo "==> Tip: Press Ctrl-A then X in terminal (or close QEMU window) to exit."
	$(QEMU_ARM) -M raspi0 $(QEMU_COMMON_FLAGS) -kernel $(RPI_ZERO_IMG)

run-net-rpi-zero: $(RPI_ZERO_IMG) $(SD_IMG)
	@rm -f $(SLIP_PIPE).in $(SLIP_PIPE).out
	@mkfifo $(SLIP_PIPE).in $(SLIP_PIPE).out
	@python3 tools/slip_gateway.py --pipe $(SLIP_PIPE) & GW_PID=$$!; \
	trap "kill $$GW_PID 2>/dev/null || true; rm -f $(SLIP_PIPE).in $(SLIP_PIPE).out" EXIT INT TERM; \
	$(QEMU_ARM) -M raspi0 $(QEMU_COMMON_FLAGS) -serial pipe:$(SLIP_PIPE) -kernel $(RPI_ZERO_IMG)

run-elf-rpi-zero: elf-rpi-zero $(SD_IMG)
	$(QEMU_ARM) -M raspi0 $(QEMU_COMMON_FLAGS) -kernel $(RPI_ZERO_ELF)

run-raspi1ap: $(RPI_ZERO_IMG) $(SD_IMG)
	$(QEMU_ARM) -M raspi1ap $(QEMU_COMMON_FLAGS) -kernel $(RPI_ZERO_IMG)

disasm-rpi-zero: elf-rpi-zero
	$(OBJDUMP) -d -S $(RPI_ZERO_ELF) > kernel-rpi-zero.disasm
	@echo "Wrote disassembly to kernel-rpi-zero.disasm"

# ==============================================================================
# Raspberry Pi Zero 2 W / Pi 3B+ (AArch64, BCM2837, QEMU `-M raspi3b`)
# ==============================================================================
elf-rpi-zero2:
	$(CARGO_ENV) cargo build -p $(RPI_ZERO2_PKG) --target $(RPI_ZERO2_TARGET) $(CARGO_PROFILE_FLAG) $(VENDOR_FLAGS)

$(RPI_ZERO2_IMG): elf-rpi-zero2
	$(OBJCOPY) --strip-all -O binary $(RPI_ZERO2_ELF) $(RPI_ZERO2_IMG)
	@ls -lh $(RPI_ZERO2_ELF) $(RPI_ZERO2_IMG)

build-rpi-zero2: $(RPI_ZERO2_IMG)

rpi-zero2: build-rpi-zero2

run-rpi-zero2: $(RPI_ZERO2_IMG) $(SD_IMG)
	@echo "==> Launching KlastOS AArch64 in QEMU (-M raspi3b) with VideoCore FB + FAT32 SD ($(SD_IMG)) + UART0..."
	@echo "==> Tip: Press Ctrl-A then X in terminal (or close QEMU window) to exit."
	$(QEMU_AARCH64) -M raspi3b $(QEMU_COMMON_FLAGS) -kernel $(RPI_ZERO2_IMG)

run-net-rpi-zero2: $(RPI_ZERO2_IMG) $(SD_IMG)
	@rm -f $(SLIP_PIPE).in $(SLIP_PIPE).out
	@mkfifo $(SLIP_PIPE).in $(SLIP_PIPE).out
	@python3 tools/slip_gateway.py --pipe $(SLIP_PIPE) & GW_PID=$$!; \
	trap "kill $$GW_PID 2>/dev/null || true; rm -f $(SLIP_PIPE).in $(SLIP_PIPE).out" EXIT INT TERM; \
	$(QEMU_AARCH64) -M raspi3b $(QEMU_COMMON_FLAGS) -serial pipe:$(SLIP_PIPE) -kernel $(RPI_ZERO2_IMG)

run-elf-rpi-zero2: elf-rpi-zero2 $(SD_IMG)
	$(QEMU_AARCH64) -M raspi3b $(QEMU_COMMON_FLAGS) -kernel $(RPI_ZERO2_ELF)

disasm-rpi-zero2: elf-rpi-zero2
	$(OBJDUMP) -d -S $(RPI_ZERO2_ELF) > kernel-rpi-zero2.disasm
	@echo "Wrote disassembly to kernel-rpi-zero2.disasm"

# ==============================================================================
# Orange Pi RV2 (SpacemiT K1, RV64GCV + 256-bit RVV 1.0, QEMU `riscv64 -M virt`)
# ==============================================================================
elf-orangepi-rv2:
	$(CARGO_ENV) cargo build -p $(ORANGEPI_RV2_PKG) --target $(RISCV64_TARGET) $(CARGO_PROFILE_FLAG) $(VENDOR_FLAGS)

$(ORANGEPI_RV2_IMG): elf-orangepi-rv2
	$(OBJCOPY) --strip-all -O binary $(ORANGEPI_RV2_ELF) $(ORANGEPI_RV2_IMG)
	@ls -lh $(ORANGEPI_RV2_ELF) $(ORANGEPI_RV2_IMG)
	@echo "==> Orange Pi RV2 SD U-Boot script: crates/bsp-orangepi-rv2/boot/boot.cmd"
	@echo "    Compile boot.scr via: mkimage -C none -A riscv -T script -d crates/bsp-orangepi-rv2/boot/boot.cmd boot.scr"

build-orangepi-rv2: $(ORANGEPI_RV2_IMG)

orangepi-rv2: build-orangepi-rv2

run-riscv64: $(ORANGEPI_RV2_IMG) $(SD_IMG)
	@echo "==> Launching KlastOS RV64GCV (RVV 1.0 VLEN=256) in QEMU (-machine virt) via OpenSBI + ramfb + FAT32 ($(SD_IMG))..."
	@echo "==> Tip: Run 'ai bench' at klastos> to compare Scalar Rust vs. 256-bit RISC-V RVV 1.0! (Ctrl-A then X exits)"
	$(QEMU_RISCV64) -machine virt -cpu $(QEMU_RV64_CPU) $(QEMU_RV64_ICOUNT) -m 256M -bios default \
		-serial stdio $(QEMU_DISPLAY) -no-reboot \
		-device ramfb \
		-drive file=$(SD_IMG),format=raw,if=none,id=hd0 \
		-device virtio-blk-device,drive=hd0 \
		-kernel $(ORANGEPI_RV2_IMG)

run-orangepi-rv2: run-riscv64

run-elf-riscv64: elf-orangepi-rv2 $(SD_IMG)
	$(QEMU_RISCV64) -machine virt -cpu $(QEMU_RV64_CPU) $(QEMU_RV64_ICOUNT) -m 256M -bios default \
		-serial stdio $(QEMU_DISPLAY) -no-reboot \
		-device ramfb \
		-drive file=$(SD_IMG),format=raw,if=none,id=hd0 \
		-device virtio-blk-device,drive=hd0 \
		-kernel $(ORANGEPI_RV2_ELF)

disasm-orangepi-rv2: elf-orangepi-rv2
	$(OBJDUMP) -d -S --mattr=+v $(ORANGEPI_RV2_ELF) > kernel-orangepi-rv2.disasm
	@echo "Wrote disassembly to kernel-orangepi-rv2.disasm"

# ==============================================================================
# Legacy BIOS x86_64 PC (Limine boot protocol, ThinkPad T61 / QEMU `-M pc`)
# ==============================================================================
elf-x86-pc:
	$(CARGO_ENV) cargo build -p $(X86_64_PKG) --target $(X86_64_TARGET) $(CARGO_PROFILE_FLAG) $(VENDOR_FLAGS)
	@ls -lh $(X86_64_ELF)

# The Limine protocol boots the raw ELF directly, so no objcopy step is needed.
build-x86-pc: elf-x86-pc

x86-pc: build-x86-pc

# Bootable hybrid ISO/USB image: xorriso El Torito CD boot + `limine bios-install`
# patched into the image, which also makes it isohybrid (dd-able to a USB stick).
# Flash to a USB stick with:  dd if=$(X86_ISO) of=/dev/sdX bs=4M status=progress
# and boot it on real hardware (e.g. ThinkPad T61) via the F12 boot menu.
build-t61-iso: elf-x86-pc
	@command -v $(LIMINE) >/dev/null 2>&1 || { echo "ERROR: 'limine' not found (e.g. brew install limine)"; exit 1; }
	@command -v $(XORRISO) >/dev/null 2>&1 || { echo "ERROR: 'xorriso' not found (e.g. brew install xorriso)"; exit 1; }
	@test -f $(LIMINE_SHARE)/limine-bios-cd.bin || { echo "ERROR: $(LIMINE_SHARE)/limine-bios-cd.bin not found"; exit 1; }
	rm -rf $(X86_ISO_ROOT)
	mkdir -p $(X86_ISO_ROOT)/boot
	cp crates/bsp-x86-pc/limine.conf $(X86_ISO_ROOT)/boot/limine.conf
	cp $(X86_64_ELF) $(X86_ISO_ROOT)/boot/klastos-x86_64.elf
	cp $(LIMINE_SHARE)/limine-bios-cd.bin $(X86_ISO_ROOT)/boot/limine-bios-cd.bin
	cp $(LIMINE_SHARE)/limine-bios.sys $(X86_ISO_ROOT)/boot/limine-bios.sys
	$(XORRISO) -as mkisofs -R -b boot/limine-bios-cd.bin -no-emul-boot -boot-load-size 4 -boot-info-table \
		-isohybrid-mbr $(LIMINE_SHARE)/limine-bios.sys -o $(X86_ISO) $(X86_ISO_ROOT)
	$(LIMINE) bios-install $(X86_ISO)
	@ls -lh $(X86_ISO)

run-x86_64: build-t61-iso $(SD_IMG)
	@echo "==> Launching KlastOS x86_64 (Limine BIOS) in QEMU (-M pc) with FAT32 disk ($(SD_IMG)) on ATA primary master..."
	@echo "==> Tip: Press Ctrl-A then X in terminal (or close QEMU window) to exit; 'shutdown' powers the VM off."
	$(QEMU_X86_64) -M pc -boot d -m 512M -cdrom $(X86_ISO) \
		-drive file=$(SD_IMG),format=raw,if=ide,index=0,media=disk \
		-serial stdio $(QEMU_DISPLAY) -no-reboot

run-x86-pc: run-x86_64

disasm-x86-pc: elf-x86-pc
	$(OBJDUMP) -d -S $(X86_64_ELF) > klastos-x86-pc.disasm
	@echo "Wrote disassembly to klastos-x86-pc.disasm"

# ==============================================================================
# Board-parameterized aliases (`make run` defaults to BOARD=rpi-zero2)
# ==============================================================================
run: run-$(BOARD)

run-net: run-net-$(BOARD)

run-elf: run-elf-$(BOARD)

disasm: disasm-$(BOARD)

# Fails if the `std` crate appears anywhere in the normal dependency graph of
# either bare-metal target (with build-std, core/alloc are compiled from
# rust-src and do not appear as a `std` package).
check-nostd:
	@for spec in "$(RPI_ZERO_PKG) $(RPI_ZERO_TARGET)" "$(RPI_ZERO2_PKG) $(RPI_ZERO2_TARGET)" "$(ORANGEPI_RV2_PKG) $(RISCV64_TARGET)" "$(X86_64_PKG) $(X86_64_TARGET)"; do \
		set -- $$spec; \
		if $(CARGO_ENV) cargo tree -e normal -p $$1 --target $$2 $(VENDOR_FLAGS) -i std >/dev/null 2>&1; then \
			echo "FAIL: std leaked into the $$1 ($$2) dependency graph"; exit 1; \
		fi; \
		echo "OK: $$1 ($$2) normal dependency graph contains no std crate (100% no_std)"; \
	done

clean:
	cargo clean
	rm -f $(RPI_ZERO_IMG) $(RPI_ZERO2_IMG) $(ORANGEPI_RV2_IMG) kernel.disasm kernel-rpi-zero.disasm kernel-rpi-zero2.disasm kernel-orangepi-rv2.disasm klastos-x86-pc.disasm
	rm -rf $(X86_ISO_ROOT) $(X86_ISO)
