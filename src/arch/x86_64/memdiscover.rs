use core::fmt::Write;

use crate::hal::bootdef::{
    KernelBootInfo, MemoryRange, MemoryRegion, RegionType, MAX_INIT_MEMBLOCKS,
};

use crate::arch::uefi;
use crate::arch::x86_64::console::{self, QemuDebugConsole};

/*
 * Discover and construct the kernel boot memory map from UEFI.
 *
 * This function implements a streaming coalescer pattern to reduce the UEFI memory map
 * (typically 100+ regions on QEMU, 200+ on real hardware) into a compact representation
 * that fits within MAX_INIT_MEMBLOCKS (256 entries).
 *
 * The coalescing happens inline during iteration - adjacent regions of the same type
 * are merged together, avoiding the need for large temporary buffers. For example,
 * consecutive BootServicesCode (3), BootServicesData (4), and ConventionalMemory (7)
 * regions are all mapped to "Usable" and merged if physically adjacent.
 *
 * This typically reduces the memory map by 60-70% (e.g., 103 regions → ~30-40 regions).
 */
pub(crate) fn construct_kboot_memblock(kboot_info: &mut KernelBootInfo) {
    let mut qemu_console = QemuDebugConsole {};

    /* Retrieve the UEFI memory map from firmware */
    match uefi::get_memory_map() {
        Ok((memory_map, map_key)) => {
            writeln!(qemu_console, "UEFI Memory Map (key: {})", map_key).unwrap();

            /* State for the streaming coalescer */
            let mut current: Option<MemoryRegion> = None;
            let mut output_idx = 0;
            let mut raw_count = 0;

            /* Process each UEFI memory descriptor */
            for descriptor in memory_map {
                raw_count += 1;

                /* Convert UEFI memory type to our canonical RegionType */
                let region_type = uefi_type_to_region_type(descriptor.memory_type);

                let incoming = MemoryRegion {
                    range: MemoryRange {
                        start: descriptor.physical_start as usize,
                        end: descriptor.end_address() as usize,
                    },
                    region_type,
                };

                /* Streaming coalescer state machine */
                match current {
                    None => {
                        /* First region - initialize the accumulator */
                        current = Some(incoming);
                    }
                    Some(curr) => {
                        if can_merge(&curr, &incoming) {
                            /* Same type and adjacent - extend the current region's end address */
                            current = Some(MemoryRegion {
                                range: MemoryRange {
                                    start: curr.range.start,
                                    end: incoming.range.end, /* Extend! */
                                },
                                region_type: curr.region_type,
                            });
                        } else {
                            /* Cannot merge - flush current to output and start new accumulator */
                            if output_idx < MAX_INIT_MEMBLOCKS {
                                kboot_info.memblocks[output_idx] = curr;
                                output_idx += 1;
                            } else {
                                console::emit(
                                    "WARNING: Memory map truncated at MAX_INIT_MEMBLOCKS!\n",
                                );
                                break;
                            }
                            current = Some(incoming);
                        }
                    }
                }
            }

            /* Flush the last accumulated region */
            if let Some(curr) = current {
                if output_idx < MAX_INIT_MEMBLOCKS {
                    kboot_info.memblocks[output_idx] = curr;
                    output_idx += 1;
                }
            }

            kboot_info.memblock_count = output_idx;

            writeln!(qemu_console, "Raw UEFI regions: {}", raw_count).unwrap();
            writeln!(
                qemu_console,
                "After coalescing: {} regions (saved {} entries)",
                output_idx,
                (raw_count as usize).saturating_sub(output_idx)
            )
            .unwrap();

            /* Log the final memory map for debugging */
            writeln!(qemu_console, "\nCoalesced Memory Map:").unwrap();
            for i in 0..kboot_info.memblock_count {
                let region = &kboot_info.memblocks[i];
                writeln!(
                    qemu_console,
                    "  [{:3}] {:#018x} - {:#018x} {:?}",
                    i, region.range.start, region.range.end, region.region_type
                )
                .unwrap();
            }
        }
        Err(status) => {
            writeln!(qemu_console, "Failed to get UEFI memory map: {:?}", status).unwrap();
            console::emit("FATAL: Could not retrieve UEFI memory map\n");
            abort();
        }
    }
}

/*
 * Check if two memory regions can be merged.
 *
 * Regions can be merged if they satisfy BOTH conditions:
 * 1. They have the same canonical type (e.g., both are Usable)
 * 2. They are physically adjacent (curr.end == next.start, no gaps)
 *
 * This allows merging of different UEFI types that map to the same RegionType.
 * For example, BootServicesCode (3), BootServicesData (4), and ConventionalMemory (7)
 * all map to "Usable" and can be merged together if adjacent.
 */
#[inline]
fn can_merge(curr: &MemoryRegion, next: &MemoryRegion) -> bool {
    curr.region_type == next.region_type && curr.range.end == next.range.start
}

/*
 * Map UEFI memory types to kernel RegionType.
 *
 * UEFI defines many memory types (0-13 and vendor-specific extensions).
 * We consolidate these into fewer categories that matter to the kernel:
 *
 * - Usable: Memory that can be used by the kernel (types 3, 4, 7)
 * - AcpiReclaimable: ACPI tables that can be reclaimed after parsing (type 9)
 * - Nvs: ACPI NVS memory, must be preserved across sleep states (type 10)
 * - Reserved: Everything else (firmware, MMIO, etc.)
 *
 * Note: BootServicesCode/Data (3, 4) are marked Usable because they become
 * available after ExitBootServices() is called.
 */
fn uefi_type_to_region_type(uefi_type: u32) -> RegionType {
    match uefi_type {
        /* Usable memory - can be allocated by the kernel */
        3 | 4 => RegionType::Bootloader, /* BootServicesCode, BootServicesData */
        7 => RegionType::Usable,         /* ConventionalMemory */

        /* ACPI memory - special handling required */
        9 => RegionType::AcpiReclaimable, /* ACPIReclaimMemory */
        10 => RegionType::Nvs,            /* ACPIMemoryNVS */

        /* Reserved - firmware, MMIO, and other non-usable memory */
        _ => RegionType::Reserved,
    }
}

fn abort() -> ! {
    console::emit("Bootstrap Aborted!\n");
    unsafe { core::arch::asm!("cli;hlt", options(nomem, nostack, preserves_flags)) };
    loop {}
}
