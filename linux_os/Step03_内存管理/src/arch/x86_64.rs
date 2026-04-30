//! # x86_64 架构特定实现
//!
//! ## x86_64 启动流程
//!
//! x86_64 的启动比 ARM 更复杂，原因：
//! 1. CPU 上电后处于"实模式"（16位），需要切换到"长模式"（64位）
//! 2. 需要建立页表，启用分页
//! 3. 需要设置 GDT（全局描述符表）、IDT（中断描述符表）等
//! 4. 需要设置栈指针才能调用 Rust 函数
//!
//! ## 简化处理
//!
//! Step 03 仍然假设引导加载器（QEMU 的 -kernel）已经做好了大部分准备工作：
//! - CPU 在长模式（64位）
//! - 基本页表已建立
//! - 栈已设置
//!
//! 我们只负责：串口初始化 + 内存管理初始化

/// 早期初始化
pub fn early_init() {
    // QEMU -kernel 已经把我们切换到长模式
    // 这里不需要额外操作
}

/// 暂停 CPU（halt）
pub fn halt() -> ! {
    loop {
        unsafe {
            core::arch::asm!("hlt", options(preserves_flags));
        }
    }
}

/// 读取 I/O 端口
#[inline(always)]
pub fn inb(port: u16) -> u8 {
    let value: u8;
    unsafe {
        core::arch::asm!(
            "inb {0}, {1}",
            out(reg_byte) value,
            in(reg_byte) port,
            options(preserves_flags)
        );
    }
    value
}

/// 写入 I/O 端口
#[inline(always)]
pub fn outb(port: u16, value: u8) {
    unsafe {
        core::arch::asm!(
            "outb {1}, {0}",
            in(reg_byte) port,
            in(reg_byte) value,
            options(preserves_flags)
        );
    }
}

// =============================================================================
// UART 16550 驱动模块
// =============================================================================
pub mod uart_16550 {
    /// COM1 串口基址
    const COM1: u16 = 0x3F8;
    const LCR_DATA: u16 = 0;
    const LCR_BAUD: u16 = 1;
    const LCR_CTRL: u16 = 3;
    const LSR: u16 = 5;
    const LCR_8N1: u8 = 0x03;
    const LCR_DLAB: u8 = 0x80;
    const LSR_THRE: u8 = 0x20;

    /// 初始化 16550 UART
    pub fn init() {
        let lcr = super::inb(COM1 + LCR_CTRL);
        super::outb(COM1 + LCR_CTRL, lcr | LCR_DLAB);
        super::outb(COM1 + LCR_DATA, 1);
        super::outb(COM1 + LCR_BAUD, 0);
        super::outb(COM1 + LCR_CTRL, LCR_8N1);
        super::outb(COM1 + 2, 0);
        super::outb(COM1 + 4, 0x0B);
    }

    /// 发送字符
    pub fn putchar(c: u8) {
        while (super::inb(COM1 + LSR) & LSR_THRE) == 0 {}
        super::outb(COM1 + LCR_DATA, c);
    }
}

/// 发送 IPI（核间中断）
pub fn send_ipi(_cpu: usize) {
    // 单核实现：空操作
}
