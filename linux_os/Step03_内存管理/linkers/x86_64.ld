/* x86_64 链接脚本 */

ENTRY(_start)
OUTPUT_FORMAT("elf64-x86-64")
OUTPUT_ARCH(i386:x86-64)

MEMORY {
    DRAM (0x0): ORIGIN = 0x0, LENGTH = 0x10000000  /* 256MB */
}

SECTIONS
{
    /* 内核起始地址：0x200000，2MB 对齐 */
    . = 0x200000;

    .text : {
        _start = .;
        *(.text .text.*)
    }

    .rodata : {
        *(.rodata .rodata.*)
    }

    .data : {
        *(.data .data.*)
    }

    /* BSS 段 */
    .bss : {
        __bss_start = .;
        *(.bss .bss.*)
        __bss_end = .;
        . = ALIGN(8);
    }

    _end = .;
}
