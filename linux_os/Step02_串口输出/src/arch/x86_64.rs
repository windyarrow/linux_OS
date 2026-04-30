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
//! 本步骤是"最小内核"，我们假设：
//! - 引导加载器（QEMU 的 -kernel 或 UEFI）已经把我们切换到了长模式
//! - 栈已经设置好了
//! - 我们只需要"活着"，输出 OK，然后 halt
//!
//! 后续步骤（Step 03 内存管理）会完整实现分页和栈设置。

/// 早期初始化
pub fn early_init() {
    // 假设引导加载器已经做好了所有准备
}

/// 暂停 CPU（halt）
pub fn halt() -> ! {
    loop {
        unsafe {
            core::arch::asm!("hlt", options(preserves_flags));
        }
    }
}

/// 读取 I/O 端口（x86_64 使用 in/out 指令）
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
//
// 16550 UART 是 x86_64 平台的标准串口芯片：
// - QEMU 默认将 COM1 映射到 I/O 端口 0x3F8
// - 通过 inb/outb 读写串口寄存器
// - 只需要发送时轮询检测，无需中断
// =============================================================================
pub mod uart_16550 {
    //! # 16550 UART 驱动
    //!
    //! ## 寄存器布局（I/O 端口 0x3F8 为基址）
    //!
    //! | 偏移 | 读写 | 功能              |
    //! |------|------|-------------------|
    //! | 0    | RW   | THR/RBR（发送保持寄存器/接收缓冲寄存器）|
    //! | 1    | RW   | IER（中断使能寄存器）|
    //! | 2    | W    | FCR（ FIFO 控制寄存器）|
    //! | 2    | R    | IIR（中断识别寄存器，只读）|
    //! | 3    | RW   | LCR（线路控制寄存器）|
    //! | 4    | RW   | MCR（调制解调器控制寄存器）|
    //! | 5    | R    | LSR（线路状态寄存器）|
    //! | 6    | R    | MSR（调制解调器状态寄存器）|
    //! | 7    | RW   | SCR（临时寄存器）|
    //!
    //! ## LCR 寄存器位
    //! - bit 7: DLAB（Divisor Latch Access Bit）=1 时访问波特率除数寄存器
    //! - bit[6:5]: 停止位数（0=1位，1=2位）
    //! - bit[3:1]: 校验位（000=无，011=奇，111=偶）
    //! - bit[1:0]: 字长（00=5位，01=6位，10=7位，11=8位）
    //!
    //! ## LSR 寄存器位
    //! - bit 5: THRE（Transmitter Holding Register Empty）=1 表示可以发送

    /// COM1 串口基址（标准 PC 串口）
    const COM1: u16 = 0x3F8;

    /// LCR: 线路控制寄存器
    const LCR_DATA: u16 = 0;   // 数据寄存器偏移（读写 RBR/THR）
    const LCR_BAUD: u16 = 1;   // 波特率除数寄存器（DLAB=1 时访问）
    const LCR_CTRL: u16 = 3;  // LCR 寄存器偏移

    /// LSR: 线路状态寄存器
    const LSR: u16 = 5;

    /// LCR 值：8位数据位、1位停止位、无校验、D LAB=0
    const LCR_8N1: u8 = 0x03;

    /// LCR 值：D LAB=1（访问波特率除数）
    const LCR_DLAB: u8 = 0x80;

    /// LSR bit 5: THRE=1 表示发送保持寄存器空，可以发送新字节
    const LSR_THRE: u8 = 0x20;

    /// 初始化 16550 UART，波特率 115200，8N1 格式
    ///
    /// ## 波特率设置原理
    /// 16550 内部有一个"除数锁存器"（Divisor Latch），用于分频：
    ///   波特率 = 主时钟 / (除数 × 16)
    ///   除数 = 主时钟 / (波特率 × 16)
    ///
    /// 标准主时钟 = 1.8432 MHz
    ///   115200 = 1843200 / (16 × 1)
    ///   所以除数 = 1
    ///
    /// LCR 的 DLAB 位（bit 7）= 1 时，访问 IER[7:0] 和 RBR/THR[7:0] 变成访问除数寄存器
    pub fn init() {
        // ----- 步骤 1：设置 DLAB=1，进入波特率配置模式 -----
        // LCR 的 bit 7 = DLAB。
        // 先读出现有 LCR 值，加上 DLAB 位，再写回。
        let lcr = super::inb(COM1 + LCR_CTRL);
        super::outb(COM1 + LCR_CTRL, lcr | LCR_DLAB);

        // ----- 步骤 2：设置除数 = 1（115200 波特）-----
        // 写入除数低字节（DLAB=1 时，偏移 0 是除数低字节）
        super::outb(COM1 + LCR_DATA, 1);
        // 写入除数高字节（DLAB=1 时，偏移 1 是除数高字节）
        super::outb(COM1 + LCR_BAUD, 0);

        // ----- 步骤 3：恢复 DLAB=0，设置 8N1 -----
        super::outb(COM1 + LCR_CTRL, LCR_8N1);

        // ----- 步骤 4：禁用 FIFO（简化处理）-----
        super::outb(COM1 + 2, 0);

        // ----- 步骤 5：启用 Modem（流控相关）-----
        super::outb(COM1 + 4, 0x0B);  // OUT2 + RTS + DTR
    }

    /// 向串口发送一个字符（轮询等待发送就绪）
    ///
    /// # 参数
    /// - `c`: 要发送的 8 位字符
    ///
    /// # 实现细节
    /// 1. 读取 LSR（线路状态寄存器）
    /// 2. 检查 bit 5 (THRE) 是否为 1
    /// 3. 如果 THRE=0，说明上次发送还没完成，循环等待
    /// 4. THRE=1 时，写入 THR（发送保持寄存器），字节自动发送
    pub fn putchar(c: u8) {
        // 等待 THRE=1（发送就绪）
        // 注意：这是 i/o 端口 0x3F8 + 5 = 0x3FD（LSR 寄存器）
        while (super::inb(COM1 + LSR) & LSR_THRE) == 0 {}
        // 写入数据到 THR（发送保持寄存器）
        super::outb(COM1 + LCR_DATA, c);
    }
}
