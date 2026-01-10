use crate::hal::bootdef::{KernelBootInfo, RegionType};

use crate::kernel::boot;
use crate::kernel::memory::{
    allocator::FrameAllocator,
    frame::{PhysAddr, BITS_PER_WORD, PAGE_SIZE},
};

pub struct BitmapAllocator {
    bitmap: &'static mut [u64],
    start_addr: usize,
    total_frames: usize,
    next_free_cursor: usize,
    used_frames: usize,
    free_frames: usize,
}

impl BitmapAllocator {
    pub fn init(kboot_info: &KernelBootInfo) -> Self {
        let memblocks = boot::get_init_memblocks();
        let max_phys_addr = memblocks
            .iter()
            .map(|region| region.range.end)
            .max()
            .unwrap_or(0);
        let total_frames = (max_phys_addr as usize) / PAGE_SIZE;

        // Calculate number of u64s needed: ceil(total_frames / 64)
        let bitmap_u64_len = (total_frames + BITS_PER_WORD - 1) / BITS_PER_WORD;
        let bitmap_bytes = bitmap_u64_len * 8; // 8 bytes per u64

        // We look for a Usable region large enough to hold it
        let bitmap_start_addr = memblocks
            .iter()
            .find(|r| {
                r.region_type == RegionType::Usable && (r.range.end - r.range.start) >= bitmap_bytes
            })
            .expect("Fatal: Not enough RAM for PMM bitmap")
            .range
            .start;

        let bitmap = unsafe {
            core::slice::from_raw_parts_mut(bitmap_start_addr as *mut u64, bitmap_u64_len)
        };

        // Default to USED (0) for safety (covers gaps/reserved/unknown)
        bitmap.fill(0);

        /* Mark Usable Regions from FW as FREE(1) */
        for region in memblocks {
            if region.region_type == RegionType::Usable {
                let start_frame = region.range.start / PAGE_SIZE;
                let end_frame = region.range.end / PAGE_SIZE;
                mark_range_free(bitmap, start_frame, end_frame);
            }
        }

        /* Mark Arch Reserved Regions as USED */
        for region in &kboot_info.arch_reserved_ranges {
            let start_frame = region.start / PAGE_SIZE;
            let end_frame = region.end / PAGE_SIZE;
            mark_range_used(bitmap, start_frame, end_frame);
        }

        /* Mark Kernel Region as USED */
        let kernel_start_frame = kboot_info.kernel_range.start / PAGE_SIZE;
        let kernel_end_frame = kboot_info.kernel_range.end / PAGE_SIZE;
        mark_range_used(bitmap, kernel_start_frame, kernel_end_frame);

        /* Mark Bitmap's Memory Region as USED */
        let bitmap_start_frame = bitmap_start_addr / PAGE_SIZE;
        let bitmap_end_frame = (bitmap_start_addr + bitmap_bytes + PAGE_SIZE - 1) / PAGE_SIZE;
        mark_range_used(bitmap, bitmap_start_frame, bitmap_end_frame);

        Self {
            bitmap,
            total_frames,
            start_addr: bitmap_start_addr,
            next_free_cursor: 0,
            used_frames: 0,
            free_frames: 0,
        }
    }
}

impl FrameAllocator for BitmapAllocator {
    fn allocate_frame(&mut self) -> Option<PhysAddr> {
        // Scan from cursor forward
        for i in self.next_free_cursor..self.bitmap.len() {
            let word = self.bitmap[i];
            if word != 0 {
                // Found a word with at least one free bit
                let bit_idx = word.trailing_zeros(); // 0..63

                // Mark Used (0)
                self.bitmap[i] &= !(1 << bit_idx);

                // Update State
                self.next_free_cursor = i;
                self.free_frames -= 1;
                self.used_frames += 1;

                let frame_idx = i * 64 + (bit_idx as usize);
                return Some(PhysAddr(frame_idx * PAGE_SIZE));
            }
        }

        // Optional: Wrap around and search from 0 to `next_free_cursor`
        // if you want to reclaim fragmented holes at the start.

        None // OOM
    }

    fn free_frame(&mut self, frame: PhysAddr) {
        let frame_idx = (frame.0 as usize) / PAGE_SIZE;

        if frame_idx < self.total_frames {
            let word_idx = frame_idx / 64;
            let bit_idx = frame_idx % 64;

            // Safety check: was it actually used?
            if (self.bitmap[word_idx] & (1 << bit_idx)) == 0 {
                // Mark Free (1)
                self.bitmap[word_idx] |= 1 << bit_idx;

                self.free_frames += 1;
                self.used_frames -= 1;

                // Move cursor back so we can reuse this spot efficiently
                if word_idx < self.next_free_cursor {
                    self.next_free_cursor = word_idx;
                }
            } else {
                // Double-free detected! You might want to panic or log warning.
            }
        }
    }
}

/// Marks a range of frames [start, end) as Free (1)
fn mark_range_free(bitmap: &mut [u64], start: usize, end: usize) {
    for i in start..end {
        let word_idx = i / 64;
        let bit_idx = i % 64;
        if word_idx < bitmap.len() {
            bitmap[word_idx] |= 1 << bit_idx;
        }
    }
}

/// Marks a range of frames [start, end) as Used (0)
fn mark_range_used(bitmap: &mut [u64], start: usize, end: usize) {
    for i in start..end {
        let word_idx = i / 64;
        let bit_idx = i % 64;
        if word_idx < bitmap.len() {
            bitmap[word_idx] &= !(1 << bit_idx);
        }
    }
}
