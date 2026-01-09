use crate::kernel::memory::frame::PhysAddr;

pub mod bitmap;
pub mod buddy;

// The Trait that both Bitmap and Buddy allocators must implement
pub trait FrameAllocator {
    fn allocate_frame(&mut self) -> Option<PhysAddr>;
    fn free_frame(&mut self, frame: PhysAddr);
}
