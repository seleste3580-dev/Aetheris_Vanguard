# Aetheris Vanguard - Root Build System
# This Makefile acts as a convenient wrapper for compiling the Rust, C, and Assembly components.

.PHONY: all build release run-defensive run-offensive clean check

all: release

build:
	@echo "[*] Compiling Aetheris Vanguard (Debug)..."
	cargo build

release:
	@echo "[*] Compiling Aetheris Vanguard (Release - Optimized)..."
	cargo build --release

run-defensive: release
	@echo "[*] Launching Defensive Engine (EDR Mode)..."
	sudo target/release/aetheris_vanguard defensive

run-offensive: release
	@echo "[*] Launching Offensive Engine (Scanner Mode)..."
	target/release/aetheris_vanguard offensive --target 127.0.0.1

clean:
	@echo "[*] Cleaning build artifacts..."
	cargo clean

check:
	@echo "[*] Running static analysis..."
	cargo check
	cargo clippy
