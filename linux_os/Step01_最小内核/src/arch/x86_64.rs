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
///
/// 对于最小内核，我们假设引导加载器已经：
/// - 把 CPU 切换到 64 位长模式
/// - 设置好了 GDT 和基本页表
/// - 设置好了栈指针
///
/// 所以这里什么都不用做，直接返回。
///
/// 如果引导加载器没有做这些工作，内核会在这里之前就已经崩溃了。
pub fn early_init() {
    // Step 01: 假设引导加载器已经做好了所有准备
    // 这里只是一个占位符
}

/// 暂停 CPU（halt）
///
/// `hlt` 指令使 CPU 进入低功耗状态，直到接收到外部中断。
///
/// # 细节
/// - `hlt` 是 Ring 0（特权模式）指令，用户态程序不能执行
/// - 内核态代码执行 `hlt` 后，CPU 会停止执行指令
/// - 当外部中断（如定时器、键盘）发生时，CPU 会被唤醒
/// - 唤醒后继续执行 `hlt` 之后的指令（即 loop {} 中的下一轮）
///
/// # 为什么用 loop {} + hlt？
/// 单独 `hlt` 会让 CPU 停止。如果有任何中断需要处理，
/// 单纯 `hlt` 会在处理完后继续 halt。
/// loop {} 是安全网，防止 `hlt` 出问题时代码跑飞。
pub fn halt() -> ! {
    loop {
        unsafe {
            // `core::arch::asm!` 是 Rust 的内联汇编宏
            // "hlt" 是 x86_64 的暂停指令
            // `options(preserves_flags)` 告诉编译器这个汇编块不改变标志寄存器
            core::arch::asm!("hlt", options(nomangle, preserves_flags));
        }
    }
}

/// 读取指定端口的 I/O 端口值（用于后续步骤的串口驱动）
///
/// x86_64 有特殊的 I/O 端口空间，通过 `in` 和 `out` 指令访问。
/// 串口（16550 UART）使用 I/O 端口寻址。
///
/// # 参数
/// - `port`: I/O 端口号（0-65535）
///
/// # 返回
/// - 读取到的 8 位数据
///
/// # 示例
/// `x86_64::inb(0x3F8)` 读取 COM1 串口的接收缓冲区
#[inline(always)]
pub fn inb(port: u16) -> u8 {
    let value: u8;
    unsafe {
        core::arch::asm!(
            "inb {0}, {1}",
            // 输出：{1} 是输出操作数，这里是 value 变量
            out(reg_byte) value,
            // 输入：{0} 是输入操作数，这里是 port 变量
            in(reg_byte) port,
            // 告诉编译器我们修改了 flags（out 指令会影响 EFLAGS）
            options(nomangle, preserves_flags)
        );
    }
    value
}

/// 向指定端口写入数据
///
/// # 参数
/// - `port`: I/O 端口号
/// - `value`: 要发送的 8 位数据
#[inline(always)]
pub fn outb(port: u16, value: u8) {
    unsafe {
        core::arch::asm!(
            "outb {1}, {0}",
            // 输入：{0} 是 port，{1} 是 value
            in(reg_byte) port,
            in(reg_byte) value,
            options(nomangle, preserves_flags)
        );
    }
}
