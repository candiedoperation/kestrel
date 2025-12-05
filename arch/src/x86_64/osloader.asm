.section .multiboot
.align 8
header_start:
    .long 0xE85250D6                /* magic number */
    .long 0                         /* architecture 0 (i386) */
    .long header_end - header_start /* header length */
    .long 0x100000000 - (0xE85250D6 + 0 + (header_end - header_start))

    /* Tag 9: EFI amd64 entry address (Forces Long Mode) */
    .align 8
    .short 9                        /* type: 9 */
    .short 0                        /* flags: 0 */
    .long 12                        /* size: 12 bytes */
    .long _arch_start               /* Entry point address */

    /* Tag 7: EFI boot services (Optional, but good for UEFI) */
    .align 8
    .short 7                        /* type: 7 */
    .short 0                        /* flags: 0 */
    .long 8                         /* size: 8 bytes */

    /* Tag 5: Framebuffer */
    .align 8
    .short 5                        /* type: 5 */
    .short 0                        /* flags: 0 */
    .long 20                        /* size */
    .long 0                         /* width */
    .long 0                         /* height */
    .long 0                         /* depth */

    /* Tag 0: End Tag */
    .align 8
    .short 0                        /* type: 0 */
    .short 0                        /* flags: 0 */
    .long 8                         /* size */
header_end:

.section .text
.global _arch_start
.extern bootstrap_x86_64

_arch_start:
    /* RBX contains the Multiboot2 info structure address (per Multiboot2 spec) */
    /* In x86-64 calling convention, first argument goes in RDI */
    mov rdi, rbx
    mov rsi, rax

    /* Stack pointer is usually not set up safely by GRUB in EFI mode.
       Setting up a valid stack here before calling Rust. */
    lea rsp, stack_top
    call bootstrap_x86_64

    /* If bootstrap_x86_64 ever returns, halt forever */
    cli
    hlt

.section .bss
.align 16
stack_bottom:
    .skip 16384 /* 16KB stack */
stack_top:
