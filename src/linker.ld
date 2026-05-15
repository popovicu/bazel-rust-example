/* Linker script for QEMU `virt` machine, used as the `-bios` payload.
 *
 * QEMU loads `-bios` ELFs at the machine's reset vector. For `virt` that's
 * 0x80000000 — the start of DRAM, where our single RAM region lives.
 * Execution begins at ENTRY(), which the loader uses to set PC.
 */

ENTRY(_start)

MEMORY {
    RAM (rwx) : ORIGIN = 0x80000000, LENGTH = 128M
}

SECTIONS {
    . = ORIGIN(RAM);

    /* KEEP + the explicit .text._start glob ensures the entry stub lands
     * first, so PC = 0x80000000 actually points at `_start`. */
    .text : {
        KEEP(*(.text._start))
        *(.text*)
    } > RAM

    .rodata : { *(.rodata*) } > RAM
    .data   : { *(.data*) }   > RAM
    .bss    : { *(.bss*) *(COMMON) } > RAM

    /* Heap region for the bump allocator (see src/allocator.rs). The
     * location counter just advances — no bytes are emitted into the ELF;
     * the region simply exists in DRAM at runtime. */
    . = ALIGN(16);
    _heap_start = .;
    . += 1M;
    _heap_end = .;

    /* Carve out a stack region after the heap. `_stack_top` is the symbol
     * the assembly entry stub loads into `sp` (RISC-V stacks grow down, so
     * we point at the high end of this 64K block). */
    . = ALIGN(16);
    _stack_bottom = .;
    . += 64K;
    _stack_top = .;
}
