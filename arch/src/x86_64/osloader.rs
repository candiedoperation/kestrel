use hal::bootdef::{KernelBootInfo, MemoryRegion, RegionType, MAX_INIT_MEMBLOCKS};
use multiboot2::{BootInformation, BootInformationHeader};

use crate::x86_64::console;

extern "Rust" {
    fn exec_kernel_core(kboot_info: &KernelBootInfo) -> !;
}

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

    if let Some(name_tag) = mbi.boot_loader_name_tag() {
        console::emit("Bootloader: ");
        console::emit(name_tag.name().unwrap_or("Unknown"));
        console::emit("\n");
    }

    /* Construct the Boot Provider */
    let mut boot_info = KernelBootInfo {
        memblocks: [MemoryRegion::empty(); MAX_INIT_MEMBLOCKS],
        memblock_count: 0,
    };

    construct_kboot_memblock(&mut boot_info, &mbi);

    unsafe {
        /* Call the Core Kernel Entrypoint */
        exec_kernel_core(&boot_info);
    }
}

fn construct_kboot_memblock(kboot_info: &mut KernelBootInfo, mbi: &BootInformation) {
    if let Some(tag) = mbi.memory_map_tag() {
        for (i, area) in tag.memory_areas().into_iter().enumerate() {
            if i >= MAX_INIT_MEMBLOCKS {
                console::emit("WARNING: Firmware Memory Map truncated!\n");
                break;
            }

            kboot_info.memblock_count += 1;
            kboot_info.memblocks[i] = MemoryRegion {
                start: area.start_address() as usize,
                end: area.end_address() as usize,
                region_type: RegionType::BadMemory,
            }
        }
    }
}

fn abort() -> ! {
    console::emit("Bootstrap Aborted!\n");
    unsafe { core::arch::asm!("cli;hlt", options(nomem, nostack, preserves_flags)) };
    loop {}
}
