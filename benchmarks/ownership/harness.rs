use std::hint::black_box;
use std::time::Instant;

#[cfg(feature = "alloc-metrics")]
mod allocations {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicU64, Ordering};

    pub static CALLS: AtomicU64 = AtomicU64::new(0);
    pub static BYTES: AtomicU64 = AtomicU64::new(0);

    pub struct Counter;

    unsafe impl GlobalAlloc for Counter {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            CALLS.fetch_add(1, Ordering::Relaxed);
            BYTES.fetch_add(layout.size() as u64, Ordering::Relaxed);
            System.alloc(layout)
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            System.dealloc(ptr, layout);
        }

        unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
            CALLS.fetch_add(1, Ordering::Relaxed);
            BYTES.fetch_add(size as u64, Ordering::Relaxed);
            System.realloc(ptr, layout, size)
        }
    }
}

#[cfg(feature = "alloc-metrics")]
#[global_allocator]
static ALLOCATOR: allocations::Counter = allocations::Counter;

fn main() -> rt::Result<()> {
    let repeats: usize = std::env::args().nth(1).ok_or("repeat count required")?.parse()?;
    generated_entry()?;
    #[cfg(feature = "alloc-metrics")]
    {
        allocations::CALLS.store(0, std::sync::atomic::Ordering::Relaxed);
        allocations::BYTES.store(0, std::sync::atomic::Ordering::Relaxed);
    }
    let started = Instant::now();
    for _ in 0..repeats {
        black_box(generated_entry())?;
    }
    let elapsed = started.elapsed().as_nanos();
    let (mut calls, mut bytes) = (0u64, 0u64);
    #[cfg(feature = "alloc-metrics")]
    {
        calls = allocations::CALLS.load(std::sync::atomic::Ordering::Relaxed);
        bytes = allocations::BYTES.load(std::sync::atomic::Ordering::Relaxed);
    }
    println!("{{\"repeats\":{repeats},\"ns\":{elapsed},\"allocations\":{calls},\"allocated_bytes\":{bytes}}}");
    Ok(())
}
