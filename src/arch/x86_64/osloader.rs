use core::fmt::Write;

use crate::firmware::{self, FirmwareOptions};
use crate::hal::bootdef::{
    KernelBootInfo, MemoryRange, MemoryRegion, MAX_ARCH_RESERVED_RANGES, MAX_INIT_MEMBLOCKS,
};

use multiboot2::{BootInformation, BootInformationHeader};
use r_efi::efi;

use crate::arch::uefi;
use crate::arch::x86_64::console::{self, QemuDebugConsole};
use crate::arch::x86_64::memdiscover;

// Direct import - no extern needed!
use crate::kernel::exec_kernel_core;

#[no_mangle]
pub extern "C" fn bootstrap_x86_64(mbi_addr: u64, mboot_magic: u32) -> ! {
    console::emit("Entered x86_64 bootstrap stage\n");

    if mboot_magic != multiboot2::MAGIC {
        console::emit("Multiboot2 Magic Check Failed\n");
        abort();
    }

    let mbi = unsafe { BootInformation::load(mbi_addr as *const BootInformationHeader) };
    let mbi = match mbi {
        Ok(info) => {
            console::emit("Multiboot2 Boot Information Loaded\n");
            info
        }

        Err(_) => {
            console::emit("Multiboot2 Boot Information Load Failure\n");
            abort();
        }
    };

    // Debug: Print all available tags
    let mut qemu_console = QemuDebugConsole {};
    if let Some(name_tag) = mbi.boot_loader_name_tag() {
        writeln!(
            qemu_console,
            "UEFI Bootloader: {}",
            name_tag.name().unwrap_or("Unknown")
        )
        .unwrap();
    }

    writeln!(qemu_console, "Available Multiboot2 Tags:").unwrap();
    for tag in mbi.tags() {
        writeln!(qemu_console, "  Tag type: {:#?}", tag.header().typ).unwrap();
    }

    /* Get the EFI System Table Address and Initialize UEFI Module */
    let efi_sdtaddr = mbi
        .efi_sdt64_tag()
        .expect("EFI System Table tag required")
        .sdt_address();

    // Initialize the UEFI abstraction layer with the system table
    unsafe {
        firmware::init(FirmwareOptions {
            efi_system_table: Some(efi_sdtaddr as *mut efi::SystemTable),
        });

        uefi::init(efi_sdtaddr as *mut efi::SystemTable);
    }

    writeln!(qemu_console, "UEFI module initialized").unwrap();

    /* Obtain Kernel ELF Sections and Caluclate Start/End */
    let elf_sections_tag = mbi.elf_sections_tag().expect("Elf-sections tag required");
    let kernel_start = elf_sections_tag
        .sections()
        .map(|s| s.start_address())
        .min()
        .unwrap();

    let kernel_end = elf_sections_tag
        .sections()
        .map(|s| s.end_address())
        .max()
        .unwrap();

    /* Define the Arch Reserved Ranges */
    let mut arch_reserved_ranges = [MemoryRange { start: 0, end: 0 }; MAX_ARCH_RESERVED_RANGES];
    arch_reserved_ranges[0] = MemoryRange {
        start: mbi.start_address(),
        end: mbi.end_address(),
    };

    /* Construct the Boot Provider */
    let mut boot_info = KernelBootInfo {
        memblocks: [MemoryRegion::empty(); MAX_INIT_MEMBLOCKS],
        memblock_count: 0,

        arch_reserved_ranges,
        arch_reserved_ranges_count: 1,

        kernel_range: MemoryRange {
            start: kernel_start as usize,
            end: kernel_end as usize,
        },
    };

    writeln!(
        QemuDebugConsole {},
        "Kernel: {:#x} - {:#x}",
        kernel_start,
        kernel_end
    )
    .unwrap();

    /* Construct memory map using the memdiscover module with coalescing */
    memdiscover::construct_kboot_memblock(&mut boot_info);

    /* Call the Core Kernel Entrypoint */
    exec_kernel_core(&boot_info);
}

fn abort() -> ! {
    console::emit("Bootstrap Aborted!\n");
    unsafe { core::arch::asm!("cli;hlt", options(nomem, nostack, preserves_flags)) };
    loop {}
}
