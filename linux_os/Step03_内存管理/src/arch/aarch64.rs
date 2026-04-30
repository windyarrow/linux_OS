//! # aarch64（ARM64）架构特定实现
//!
//! ## aarch64 启动流程
//!
//! aarch64 有 4 个异常等级（EL0-EL3）：
//! - EL0: 用户态应用程序
//! - EL1: 操作系统内核
//! - EL2: 虚拟机管理器（Hypervisor，可选）
//! - EL3: 安全 monitor（TrustZone，可选）
//!
//! QEMU virt 平台：CPU 从 EL2 开始，内核运行在 EL1。

/// 早期初始化
pub fn early_init() {
    // QEMU virt 平台已经把我们放到 EL1
    // 这里不需要额外操作
}

/// 暂停 CPU（Wait For Interrupt）
pub fn halt() -> ! {
    loop {
        unsafe {
            core::arch::asm!(
                "wfi",
                "isb",
                options(preserves_flags)
            );
        }
    }
}

/// 读取 32 位 MMIO 寄存器
#[inline(always)]
pub fn mmio_read(addr: usize) -> u32 {
    let value: u32;
    unsafe {
        core::arch::asm!(
            "ldr {0:w}, [{1}]",
            out(reg) value,
            in(reg) addr,
            options()
        );
    }
    value
}

/// 写入 32 位 MMIO 寄存器
#[inline(always)]
pub fn mmio_write(addr: usize, value: u32) {
    unsafe {
        core::arch::asm!(
            "str {1:w}, [{0}]",
            in(reg) addr,
            in(reg) value,
            options()
        );
    }
}

// =============================================================================
// PL011 UART 驱动
// =============================================================================
pub mod uart_pl011 {
    const PL011_BASE: usize = 0x09000000;
    const DR:   usize = 0x00;
    const FR:   usize = 0x18;
    const IBRD: usize = 0x24;
    const FBRD: usize = 0x28;
    const LCRH: usize = 0x2C;
    const CR:   usize = 0x30;
    const FR_TXFE: u32 = 1 << 7;
    const LCRH_8N1: u32 = 0x60;
    const CR_ENABLE: u32 = 0x301;

    /// 初始化 PL011 UART
    pub fn init() {
        super::mmio_write(PL011_BASE + CR, 0);
        super::mmio_write(PL011_BASE + IBRD, 1);
        super::mmio_write(PL011_BASE + FBRD, 0);
        super::mmio_write(PL011_BASE + LCRH, LCRH_8N1);
        super::mmio_write(PL011_BASE + CR, CR_ENABLE);
    }

    /// 发送字符
    pub fn putchar(c: u8) {
        while (super::mmio_read(PL011_BASE + FR) & FR_TXFE) == 0 {}
        super::mmio_write(PL011_BASE + DR, c as u32);
    }
}

/// 发送 IPI（单核实现为空操作）
pub fn send_ipi(_cpu: usize) {}
