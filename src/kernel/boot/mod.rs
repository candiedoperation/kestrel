/* Re-export Required Memory Discovery Modules  */
mod memdiscover;
pub use memdiscover::discover_memory;
pub use memdiscover::get_init_memblocks;
