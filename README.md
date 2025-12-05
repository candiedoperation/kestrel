# Kestrel OS

A minimal bootable x86-64 operating system kernel in Rust.

## Prerequisites
- Rust nightly
- `rust-src` component: `rustup component add rust-src`
- `grub-mkrescue` (part of GRUB)
- `qemu-system-x86_64`
- `xorriso`

## Running
Run `./tools/qemu-run.sh` to build and run in QEMU.
