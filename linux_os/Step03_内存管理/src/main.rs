//! # Step 03: 内存管理

#![no_std]
#![no_main]

mod arch;
mod memory;

#[no_mangle]
pub extern "C" fn _start() {
    arch::early_init();
    print_str(b"\r\n=== Step 03: Memory ===\r\n\0");
    memory::init();
    
    let heap_start = memory::heap::get_start();
    print_str(b"Heap start: 0x\0");
    print_hex(heap_start);
    print_str(b"\r\n\0");
    
    let heap_used = unsafe { memory::heap::get_used() };
    print_str(b"Heap used: \0");
    print_hex(heap_used);
    print_str(b" bytes\r\n\0");

    // 堆分配测试
    test_heap();

    print_str(b"=== Halted ===\r\n\0");
    arch::halt();
}

fn test_heap() {
    use core::alloc::Layout;
    print_str(b"Heap test: \0");
    let layout = Layout::from_size_align(64, 8).unwrap();
    let ptr = unsafe { memory::heap::allocate(layout) };
    if ptr.is_some() {
        print_str(b"OK\r\n\0");
    } else {
        print_str(b"FAILED\r\n\0");
    }
}

fn print_str(s: &[u8]) {
    let mut i = 0usize;
    while s[i] != 0 {
        arch::putchar(s[i]);
        i += 1;
    }
}

fn print_hex(n: usize) {
    let chars = b"0123456789abcdef";
    print_char(b'0');
    print_char(b'x');
    let mut found = false;
    let mut shift = 28isize;
    while shift >= 0 {
        let nibble = (n >> (shift as usize)) & 0xf;
        if nibble != 0 || found || shift == 0 {
            found = true;
            print_char(chars[nibble]);
        }
        shift -= 4;
    }
}

fn print_char(c: u8) {
    arch::putchar(c);
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
