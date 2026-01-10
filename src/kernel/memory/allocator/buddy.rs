use crate::{
    bootcon_write, firmware,
    hal::bootdef::{KernelBootInfo, RegionType},
    kernel::boot,
};
use core::ptr::NonNull;

use crate::kernel::memory::{
    allocator::FrameAllocator,
    frame::{PhysAddr, PAGE_SIZE},
};

/* Maximum order: 2^10 pages = 4 MB blocks */
const MAX_ORDER: usize = 10;

/**
 * Free block header stored in the first bytes of each free block.
 */
#[repr(C)]
struct FreeBlock {
    next: Option<NonNull<FreeBlock>>,
}

/**
 * Buddy allocator for physical memory management.
 * Manages memory in power-of-2 sized blocks from 4 KB to 4 MB.
 */
pub struct BuddyAllocator {
    /* Free lists for each order (0 = 4 KB, 1 = 8 KB, ..., 10 = 4 MB) */
    free_lists: [Option<NonNull<FreeBlock>>; MAX_ORDER + 1],
}

impl BuddyAllocator {
    /**
     * Initialize buddy allocator from boot information.
     *
     * Strategy:
     * 1. Find space for buddy struct itself
     * 2. Add all usable regions to free lists
     * 3. Skip regions that overlap kernel or buddy struct
     */
    pub fn init(kboot_info: &KernelBootInfo) -> &'static mut Self {
        bootcon_write!("Buddy: Finding memory for struct\n");

        /* Find first usable region for buddy struct */
        let buddy_size = core::mem::size_of::<BuddyAllocator>();
        let buddy_pages = (buddy_size + PAGE_SIZE - 1) / PAGE_SIZE;

        let memblocks = boot::get_init_memblocks();
        let buddy_addr = memblocks
            .iter()
            .find(|r| {
                r.region_type == RegionType::Usable
                    && (r.range.end - r.range.start) >= buddy_pages * PAGE_SIZE
            })
            .expect("No memory for buddy allocator")
            .range
            .start;

        bootcon_write!("Buddy: Initializing struct\n");

        /* Initialize buddy struct */
        let buddy = unsafe { &mut *(buddy_addr as *mut BuddyAllocator) };
        *buddy = Self {
            free_lists: [None; MAX_ORDER + 1],
        };

        bootcon_write!("Buddy: Adding free regions\n");

        /* Add usable regions, skipping kernel and buddy */
        let kernel_start = kboot_info.kernel_range.start;
        let kernel_end = kboot_info.kernel_range.end;
        let buddy_end = buddy_addr + buddy_pages * PAGE_SIZE;

        for region in memblocks {
            if region.region_type != RegionType::Usable {
                continue;
            }

            let start = region.range.start;
            let end = region.range.end;

            /* Skip if overlaps kernel */
            if !(end <= kernel_start || start >= kernel_end) {
                continue;
            }

            /* Skip if overlaps buddy */
            if !(end <= buddy_addr || start >= buddy_end) {
                continue;
            }

            /* Add this region */
            buddy.add_free_region(start, end - start);
        }

        bootcon_write!("Buddy: Init complete\n");
        buddy
    }

    /**
     * Add a memory region to free lists.
     * Breaks region into largest power-of-2 blocks.
     */
    fn add_free_region(&mut self, start: usize, size: usize) {
        if size == 0 {
            return;
        }

        let mut addr = start;
        let end = start + size;

        while addr < end {
            /* Find largest aligned block that fits */
            let mut order = 0;

            /* Start from order 0 and go up */
            while order <= MAX_ORDER {
                let block_size = PAGE_SIZE << order;

                /* Check if block fits and is aligned */
                if addr + block_size > end || addr % block_size != 0 {
                    break;
                }

                order += 1;
            }

            /* Use the largest order that worked */
            if order > 0 {
                order -= 1;
            }

            let block_size = PAGE_SIZE << order;
            self.push_to_free_list(addr, order);
            addr += block_size;
        }
    }

    /**
     * Push block to free list.
     */
    fn push_to_free_list(&mut self, addr: usize, order: usize) {
        let block = unsafe { &mut *(addr as *mut FreeBlock) };
        block.next = self.free_lists[order];
        self.free_lists[order] = NonNull::new(block);
    }

    /**
     * Pop block from free list.
     */
    fn pop_from_free_list(&mut self, order: usize) -> Option<usize> {
        let node_ptr = self.free_lists[order]?;
        let addr = node_ptr.as_ptr() as usize;

        unsafe {
            self.free_lists[order] = (*node_ptr.as_ptr()).next;
        }

        Some(addr)
    }

    /**
     * Allocate 2^order contiguous pages.
     */
    pub fn allocate_frames(&mut self, order: usize) -> Option<PhysAddr> {
        if order > MAX_ORDER {
            return None;
        }

        /* Try to find block at this order */
        if let Some(addr) = self.pop_from_free_list(order) {
            return Some(PhysAddr(addr));
        }

        /* No block, try splitting larger block */
        let addr = self.allocate_frames(order + 1)?;

        /* Split: keep first half, return second half to free list */
        let buddy = addr.0 + (PAGE_SIZE << order);
        self.push_to_free_list(buddy, order);

        Some(addr)
    }

    /**
     * Free 2^order contiguous pages with buddy merging.
     *
     * Algorithm:
     * 1. Calculate buddy address using XOR
     * 2. Check if buddy is free in the free list
     * 3. If free, remove buddy and merge (recursively try next order)
     * 4. If not free, add block to free list at current order
     */
    pub fn free_frames(&mut self, addr: PhysAddr, order: usize) {
        if order > MAX_ORDER {
            return;
        }

        let mut current_addr = addr.0;
        let mut current_order = order;

        /* Try to merge with buddy recursively */
        while current_order < MAX_ORDER {
            /* Calculate buddy address using XOR */
            let buddy_addr = current_addr ^ (PAGE_SIZE << current_order);

            /* Try to find and remove buddy from free list */
            if self.remove_from_free_list(buddy_addr, current_order) {
                /* Buddy was free! Merge them */
                /* The merged block starts at the lower address */
                current_addr = current_addr.min(buddy_addr);
                current_order += 1;
                /* Continue trying to merge at next order */
            } else {
                /* Buddy not free, stop merging */
                break;
            }
        }

        /* Add the (possibly merged) block to free list */
        self.push_to_free_list(current_addr, current_order);
    }

    /**
     * Remove a specific block from a free list.
     * Returns true if the block was found and removed.
     */
    fn remove_from_free_list(&mut self, addr: usize, order: usize) -> bool {
        let mut current = self.free_lists[order];
        let mut prev: Option<NonNull<FreeBlock>> = None;

        while let Some(node_ptr) = current {
            if node_ptr.as_ptr() as usize == addr {
                /* Found it! Remove from list */
                unsafe {
                    let next = (*node_ptr.as_ptr()).next;
                    if let Some(prev_ptr) = prev {
                        /* Remove from middle of list */
                        (*prev_ptr.as_ptr()).next = next;
                    } else {
                        /* Remove from head of list */
                        self.free_lists[order] = next;
                    }
                }
                return true;
            }

            /* Move to next node */
            unsafe {
                prev = current;
                current = (*node_ptr.as_ptr()).next;
            }
        }

        false
    }
}

impl FrameAllocator for BuddyAllocator {
    fn allocate_frame(&mut self) -> Option<PhysAddr> {
        self.allocate_frames(0)
    }

    fn free_frame(&mut self, frame: PhysAddr) {
        self.free_frames(frame, 0)
    }
}
