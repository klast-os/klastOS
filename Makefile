# SPDX-License-Identifier: GPL-3.0-only
# KlastOS Build & QEMU Emulation Makefile
#
# Supported boards:
#   - rpi-zero  : Raspberry Pi Zero / Zero W (BCM2835, armv6k-none-eabihf, QEMU -M raspi0)  -> kernel.img
#   - rpi-zero2 : Raspberry Pi Zero 2 W / 3B+ (BCM2837, aarch64-unknown-none, QEMU -M raspi3b) -> kernel8.img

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

# Leave QEMU_DISPLAY empty by default so QEMU opens its native GUI window (Cocoa/GTK/SDL)
# showing the VideoCore IV framebuffer alongside `-serial stdio`. Pass `QEMU_DISPLAY="-display none"`
# for headless runs.
QEMU_DISPLAY       ?=
QEMU_COMMON_FLAGS  ?= -serial stdio $(QEMU_DISPLAY) -no-reboot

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

# Use bundled rust-src vendor directory if present so builds succeed 100% offline
ifneq ($(wildcard $(RUST_SRC_VENDOR)),)
    VENDOR_FLAGS   := --offline \
        --config 'source.crates-io.replace-with="rust-src-vendor"' \
        --config 'source.rust-src-vendor.directory="$(RUST_SRC_VENDOR)"'
else
    VENDOR_FLAGS   :=
endif

.PHONY: all build \
        rpi-zero build-rpi-zero elf-rpi-zero run-rpi-zero run-elf-rpi-zero run-raspi1ap disasm-rpi-zero \
        rpi-zero2 build-rpi-zero2 elf-rpi-zero2 run-rpi-zero2 run-elf-rpi-zero2 disasm-rpi-zero2 \
        run run-elf disasm check-nostd clean

all: build

build: build-rpi-zero build-rpi-zero2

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

run-rpi-zero: $(RPI_ZERO_IMG)
	@echo "==> Launching KlastOS ARMv6 in QEMU (-M raspi0) with VideoCore FB + UART0 (-serial stdio)..."
	@echo "==> Tip: Press Ctrl-A then X in terminal (or close QEMU window) to exit."
	$(QEMU_ARM) -M raspi0 $(QEMU_COMMON_FLAGS) -kernel $(RPI_ZERO_IMG)

run-elf-rpi-zero: elf-rpi-zero
	$(QEMU_ARM) -M raspi0 $(QEMU_COMMON_FLAGS) -kernel $(RPI_ZERO_ELF)

run-raspi1ap: $(RPI_ZERO_IMG)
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

run-rpi-zero2: $(RPI_ZERO2_IMG)
	@echo "==> Launching KlastOS AArch64 in QEMU (-M raspi3b) with VideoCore FB + UART0 (-serial stdio)..."
	@echo "==> Tip: Press Ctrl-A then X in terminal (or close QEMU window) to exit."
	$(QEMU_AARCH64) -M raspi3b $(QEMU_COMMON_FLAGS) -kernel $(RPI_ZERO2_IMG)

run-elf-rpi-zero2: elf-rpi-zero2
	$(QEMU_AARCH64) -M raspi3b $(QEMU_COMMON_FLAGS) -kernel $(RPI_ZERO2_ELF)

disasm-rpi-zero2: elf-rpi-zero2
	$(OBJDUMP) -d -S $(RPI_ZERO2_ELF) > kernel-rpi-zero2.disasm
	@echo "Wrote disassembly to kernel-rpi-zero2.disasm"

# ==============================================================================
# Board-parameterized aliases (`make run` defaults to BOARD=rpi-zero2)
# ==============================================================================
run: run-$(BOARD)

run-elf: run-elf-$(BOARD)

disasm: disasm-$(BOARD)

check-nostd:
	$(CARGO_ENV) cargo tree -e normal -p $(RPI_ZERO_PKG) --target $(RPI_ZERO_TARGET) $(VENDOR_FLAGS)
	$(CARGO_ENV) cargo tree -e normal -p $(RPI_ZERO2_PKG) --target $(RPI_ZERO2_TARGET) $(VENDOR_FLAGS)

clean:
	cargo clean
	rm -f $(RPI_ZERO_IMG) $(RPI_ZERO2_IMG) kernel.disasm kernel-rpi-zero.disasm kernel-rpi-zero2.disasm
