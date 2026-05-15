// Cross-target "hello, heap" demo. The same source compiles to:
//   - a bare-metal RISC-V firmware that QEMU runs as `-bios`, and
//   - a browser-loadable WASM module.
// Platform-specific code lives in `platform.rs` (I/O) and `allocator.rs`
// (heap backing); this file holds only the shared logic plus each target's
// entry point.

#![no_std]
#![no_main]

// `core` is always available in `no_std`. `alloc` is a *separate* crate that
// also ships in the precompiled `rust-std` for both `*-none-elf` and `wasm32`
// targets; pulling it in gives us `Vec`, `Box`, `String` etc., but only if
// a `#[global_allocator]` is provided (see `allocator.rs`).
extern crate alloc;

mod allocator;
mod platform;

use alloc::string::String;
use core::panic::PanicInfo;

// Shared logic. Building the greeting on the heap is the whole point of the
// demo — it exercises the bump allocator on whichever target we built for.
fn greet() -> String {
    let mut s = String::from("hello\n");
    s.push_str("hello from the heap\n");
    s
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// ---------------------------------------------------------------------------
// RISC-V entry point: hand-rolled `_start` that sets the stack pointer, then
// tail-calls `kmain`. `kmain` never returns — there's nothing to return to.
// ---------------------------------------------------------------------------

#[cfg(target_arch = "riscv64")]
core::arch::global_asm!(
    ".section .text._start",
    ".globl _start",
    "_start:",
    "    la sp, _stack_top",
    "    call kmain",
    "1:  j 1b",
);

#[cfg(target_arch = "riscv64")]
#[unsafe(no_mangle)]
pub extern "C" fn kmain() -> ! {
    platform::print(&greet());
    loop {}
}

// ---------------------------------------------------------------------------
// WASM entry point: a function the JS host calls. No `_start` needed — wasm
// modules are libraries from the embedder's perspective, not executables.
// rustc auto-exports `pub` `#[no_mangle]` `extern "C"` functions, so calling
// `instance.exports.run()` from JS works.
// ---------------------------------------------------------------------------

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn run() {
    platform::print(&greet());
}
