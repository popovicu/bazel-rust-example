//! Platform-specific I/O. Each cfg branch defines the same `print(&str)`
//! function with a different mechanism for actually emitting bytes.

#[cfg(target_arch = "riscv64")]
pub fn print(s: &str) {
    // NS16550A UART, MMIO-mapped by QEMU's `virt` machine. Writing to THR
    // (offset 0) transmits a byte. `write_volatile` so the compiler doesn't
    // coalesce or reorder these stores.
    const UART0: *mut u8 = 0x1000_0000 as *mut u8;
    for &b in s.as_bytes() {
        unsafe { core::ptr::write_volatile(UART0, b) };
    }
}

#[cfg(target_arch = "wasm32")]
pub fn print(s: &str) {
    // Imported from the JS host. WASM modules can't do I/O on their own —
    // they can only call functions provided by the embedder. The default
    // import module name for an unannotated `extern "C"` block is `env`, so
    // JS must supply `imports.env.host_print`.
    unsafe extern "C" {
        fn host_print(ptr: *const u8, len: usize);
    }
    unsafe { host_print(s.as_ptr(), s.len()) };
}
