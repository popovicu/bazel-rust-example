//! Minimal bump allocator backing Rust's `#[global_allocator]`.
//!
//! Hands out memory in increasing addresses from a per-platform heap region.
//! `dealloc` is a no-op — once allocated, memory is never reclaimed. Fine for
//! one-shot demos; not so fine for anything long-lived.
//!
//! Single-threaded only: the interior mutability through `UnsafeCell` assumes
//! nothing else (another core, an interrupt handler) can be inside `alloc`
//! concurrently. Holds for our riscv64 QEMU `virt` (one hart, interrupts off)
//! and for wasm32 in a browser (one execution thread per module instance).

use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::ptr;

// Returns `(start, end)` of the heap region in linear address space.
#[cfg(target_arch = "riscv64")]
fn heap_bounds() -> (usize, usize) {
    // Symbols defined by linker.ld. Their *addresses* are the bounds — don't
    // dereference them as bytes.
    unsafe extern "C" {
        static _heap_start: u8;
        static _heap_end: u8;
    }
    unsafe {
        (
            &_heap_start as *const u8 as usize,
            &_heap_end as *const u8 as usize,
        )
    }
}

#[cfg(target_arch = "wasm32")]
fn heap_bounds() -> (usize, usize) {
    // No linker script under wasm — just reserve a static buffer. wasm-ld
    // puts zero-initialized statics in .bss, so the 64 KiB does not bloat
    // the .wasm file; only the linear-memory reservation grows.
    const HEAP_SIZE: usize = 64 * 1024;
    static mut HEAP: [u8; HEAP_SIZE] = [0; HEAP_SIZE];
    // `&raw const` (stable since 1.82) takes the address without forming a
    // reference, which keeps us clear of the `static_mut_refs` lint.
    let start = &raw const HEAP as usize;
    (start, start + HEAP_SIZE)
}

struct Bump {
    next: UnsafeCell<usize>,
}

// SAFETY: see module docs — single-threaded use only.
unsafe impl Sync for Bump {}

unsafe impl GlobalAlloc for Bump {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let (heap_start, heap_end) = heap_bounds();
        let next = unsafe { &mut *self.next.get() };
        if *next == 0 {
            *next = heap_start;
        }
        let aligned = (*next + layout.align() - 1) & !(layout.align() - 1);
        let end = aligned + layout.size();
        if end > heap_end {
            return ptr::null_mut();
        }
        *next = end;
        aligned as *mut u8
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // intentionally empty
    }
}

#[global_allocator]
static ALLOC: Bump = Bump { next: UnsafeCell::new(0) };
