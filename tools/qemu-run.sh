#!/bin/bash
set -e

# 1. Build kernel in release mode
cargo build --release

# 2. Create directory structure
mkdir -p build/isofiles/boot/grub

# 3. Copy compiled kernel
cp target/x86_64-unknown-none/release/kestrel-kernel build/isofiles/boot/kestrel.elf

# 4. Generate GRUB config
cat > build/isofiles/boot/grub/grub.cfg << EOF
insmod efi_gop
insmod efi_uga
set gfxmode=auto
set gfxpayload=keep
set timeout=15

menuentry "kestrel" {
    multiboot2 /boot/kestrel.elf
    boot
}
EOF

# 5. Create ISO
x86_64-elf-grub-mkrescue -o build/kestrel.iso build/isofiles

# 6. Clean up
rm -rf build/isofiles

# 7. Launch QEMU
qemu-system-x86_64 -m 2G -s -debugcon stdio -drive if=pflash,format=raw,readonly=on,file=/opt/homebrew/share/qemu/edk2-x86_64-code.fd -cdrom build/kestrel.iso
