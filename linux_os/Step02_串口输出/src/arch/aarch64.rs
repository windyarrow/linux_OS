//! # aarch64（ARM64）架构特定实现

/// 早期初始化
pub fn early_init() {
    // QEMU virt 平台启动环境已完善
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
    //! # PL011 UART 驱动
    //!
    //! QEMU virt 平台的 PL011 UART：
    //! - 基址：0x09000000
    //! - 通过 MMIO 访问
    //! - 轮询发送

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

    /// 初始化 PL011 UART，波特率 115200
    pub fn init() {
        // 关闭 UART
        super::mmio_write(PL011_BASE + CR, 0);

        // 设置波特率：IBRD=1, FBRD=0 → 115200
        super::mmio_write(PL011_BASE + IBRD, 1);
        super::mmio_write(PL011_BASE + FBRD, 0);

        // 设置 8N1，禁用 FIFO
        super::mmio_write(PL011_BASE + LCRH, LCRH_8N1);

        // 启用 UART：TXE=1, RXE=1, ENABLE=1
        super::mmio_write(PL011_BASE + CR, CR_ENABLE);
    }

    /// 发送一个字符（轮询等待 TXFE）
    pub fn putchar(c: u8) {
        // 等待 TXFE=1（发送 FIFO 为空）
        while (super::mmio_read(PL011_BASE + FR) & FR_TXFE) == 0 {}
        // 写入数据寄存器
        super::mmio_write(PL011_BASE + DR, c as u32);
    }
}

/// 发送 IPI（单核实现为空操作）
pub fn send_ipi(_cpu: usize) {}
