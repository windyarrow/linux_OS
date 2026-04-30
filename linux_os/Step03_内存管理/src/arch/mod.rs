//! # 架构抽象层
//!
//! 本模块通过 Rust 的条件编译（`#[cfg]`）选择当前目标架构的实现。

// 当目标是 x86_64 时，编译 x86_64 模块
#[cfg(target_arch = "x86_64")]
mod x86_64;

// 当目标是 aarch64（ARM64）时，编译 aarch64 模块
#[cfg(target_arch = "aarch64")]
mod aarch64;

/// 早期初始化函数
///
/// # 初始化内容
/// 1. 初始化串口驱动（16550 / PL011）
/// 2. 初始化内存管理（物理探测、堆分配器、页表）
pub fn early_init() {
    #[cfg(target_arch = "x86_64")]
    {
        x86_64::early_init();          // 串口 16550
        x86_64::uart_16550::init();    // 确保串口就绪
    }

    #[cfg(target_arch = "aarch64")]
    {
        aarch64::early_init();          // 基本初始化
        aarch64::uart_pl011::init();   // 串口 PL011
    }

    // 初始化内存管理系统
    // 这在串口之后调用，所以可以用串口输出调试信息
    crate::memory::init();
}

/// 暂停 CPU
pub fn halt() -> ! {
    #[cfg(target_arch = "x86_64")]
    x86_64::halt();

    #[cfg(target_arch = "aarch64")]
    aarch64::halt();
}

/// 获取当前栈指针
pub fn get_sp() -> usize {
    #[cfg(target_arch = "x86_64")]
    {
        let sp: usize;
        unsafe { core::arch::asm!("mov {0}, sp", out(reg) sp) }
        sp
    }

    #[cfg(target_arch = "aarch64")]
    {
        let sp: usize;
        unsafe { core::arch::asm!("mov {0}, sp", out(reg) sp) }
        sp
    }
}

/// 向串口发送一个字符（跨架构统一接口）
pub fn putchar(c: u8) {
    #[cfg(target_arch = "x86_64")]
    x86_64::uart_16550::putchar(c);

    #[cfg(target_arch = "aarch64")]
    aarch64::uart_pl011::putchar(c);
}
