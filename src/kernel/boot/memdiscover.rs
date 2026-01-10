use crate::firmware;
use crate::hal::bootdef::{MemoryRange, MemoryRegion, MAX_INIT_MEMBLOCKS};
use core::fmt::Write;

/*
 * Note: We rely on this being available (made public) by the arch layer.
 * The user has guaranteed they will handle visibility/compilation errors outside this folder.
 */
use crate::arch::x86_64::console::{self, QemuDebugConsole};

/*
 * Static storage for the early boot memory map.
 * This is effective because it provides a globally accessible, zero-allocation
 * source of truth for physical memory, decoupled from the boot info struct passed by the loader.
 */
static mut INIT_MEMBLOCKS: [MemoryRegion; MAX_INIT_MEMBLOCKS] =
    [MemoryRegion::empty(); MAX_INIT_MEMBLOCKS];

static mut INIT_MEMBLOCKS_COUNT: usize = 0;

/// Get the immutable slice of initialized memory blocks.
/// This provides safe access to the memory map initialized during boot.
pub fn get_init_memblocks() -> &'static [MemoryRegion] {
    unsafe { &INIT_MEMBLOCKS[0..INIT_MEMBLOCKS_COUNT] }
}

pub fn discover_memory() {
    let mut qemu_console = QemuDebugConsole {};

    writeln!(qemu_console, "Discovering system memory map...").unwrap();

    let discovery = firmware::handle().get_memory();

    let mut current: Option<MemoryRegion> = None;
    let mut output_idx = 0;
    let mut raw_count = 0;

    /*
     * Streaming Coalescer:
     * Processes regions as they are yielded by firmware, merging compatible ones
     * and storing results directly in the final static array. O(1) memory (except buffer).
     */
    discovery.discover(&mut |region| {
        raw_count += 1;

        match current {
            None => {
                current = Some(region);
            }
            Some(curr) => {
                if can_merge(&curr, &region) {
                    /* Merge adjacent regions */
                    current = Some(MemoryRegion {
                        range: MemoryRange {
                            start: curr.range.start,
                            end: region.range.end,
                        },
                        region_type: curr.region_type,
                    });
                } else {
                    /* Flush current */
                    if output_idx < MAX_INIT_MEMBLOCKS {
                        unsafe {
                            INIT_MEMBLOCKS[output_idx] = curr;
                        }
                        output_idx += 1;
                    }
                    /* Note: Overflow warning handled at end to avoid spam/interleaving */
                    current = Some(region);
                }
            }
        }
    });

    /* Flush final region */
    if let Some(curr) = current {
        if output_idx < MAX_INIT_MEMBLOCKS {
            unsafe {
                INIT_MEMBLOCKS[output_idx] = curr;
            }
            output_idx += 1;
        }
    }

    unsafe {
        INIT_MEMBLOCKS_COUNT = output_idx;
    }

    if output_idx >= MAX_INIT_MEMBLOCKS {
        console::emit("WARNING: Memory map truncated! (MAX_INIT_MEMBLOCKS reached)\n");
    }

    /* Report Statistics */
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
    for i in 0..output_idx {
        let region = unsafe { &INIT_MEMBLOCKS[i] };
        writeln!(
            qemu_console,
            "  [{:3}] {:#018x} - {:#018x} {:?}",
            i, region.range.start, region.range.end, region.region_type
        )
        .unwrap();
    }
}

#[inline]
fn can_merge(curr: &MemoryRegion, next: &MemoryRegion) -> bool {
    curr.region_type == next.region_type && curr.range.end == next.range.start
}
