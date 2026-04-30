//! # aarch64（ARM64）架构特定实现
//!
//! ## aarch64 启动流程
//!
//! aarch64 的启动流程和 x86_64 有很大不同：
//!
//! ### 1. 异常等级（Exception Levels）
//! ARM64 有 4 个异常等级（EL0-EL3）：
//! - EL0: 用户态应用程序
//! - EL1: 操作系统内核
//! - EL2: 虚拟机管理器（Hypervisor，可选）
//! - EL3: 安全 monitor（TrustZone，可选）
//!
//! 启动时 CPU 通常从 EL3 或 EL2 开始，我们需要把控制权交给 EL1（内核）。
//!
//! ### 2. QEMU virt 平台
//! QEMU 的 `-machine virt` 模拟的是一个简化的 ARM64 虚拟机：
//! - 没有 BIOS/UEFI，只有一个内置的 boot loader
//! - 内核直接被加载到内存，CPU 从 entry point 开始执行
//! - 内存起始于 0x40000000（这是 QEMU virt 平台的 DRAM 起始地址）
//!
//! ### 3. 寄存器约定（aarch64）
//! aarch64 有 31 个通用寄存器（x0-x30）：
//! - x0-x7: 函数参数和返回值
//! - x0: 第一个参数，也常用于返回
//! - x30 (lr): Link Register，保存函数返回地址
//! - sp: Stack Pointer
//! - pc: Program Counter（不能直接修改）
//!
//! ## 本步骤简化处理
//!
//! Step 01 是最小内核，我们假设：
//! - QEMU 已经把 CPU 设置在 EL1（内核模式）
//! - 基本的异常向量表已设置
//! - 定时器中断可用
//! - 我们只需要输出 OK 然后 halt

/// 早期初始化
///
/// 对于最小内核，QEMU virt 平台的启动环境已经比较完善：
/// - CPU 在 EL1 模式
/// - 基本的异常向量表已设置
/// - 定时器中断可用
///
/// 这里我们只做必要的检查，不做复杂的初始化。
pub fn early_init() {
    // Step 01: 最小初始化
    // 如果需要，可以在后续步骤在这里添加：
    // - 设置 SCTLR_EL1（系统控制寄存器）
    // - 配置 PMCR_EL0（性能监控）
    // - 初始化栈指针
}

/// 暂停 CPU（Wait For Interrupt）
///
/// `wfi`（Wait For Interrupt）是 ARM64 的暂停指令：
/// - CPU 停止执行指令，进入低功耗状态
/// - 当任何中断或异常发生时，CPU 被唤醒
/// - 唤醒后继续执行 `wfi` 之后的指令
///
/// # 和 x86_64 hlt 的对比
/// | 指令 | 架构 | 行为 |
/// |------|------|------|
/// | hlt  | x86 | 停止直到任何中断 |
/// | wfi  | ARM | 停止直到任何中断 |
/// | wfe  | ARM | 停止直到 Event（更省电）|
///
/// 我们用 wfi 因为它在 ARM64 上是标准做法。
pub fn halt() -> ! {
    loop {
        unsafe {
            // `wfi` = Wait For Interrupt
            // `isb` = Instruction Synchronization Barrier，确保之前的指令都完成
            // `options(preserves_flags)` 告诉编译器这条 asm 不会改变标志寄存器
            core::arch::asm!(
                "wfi",
                "isb",
                options(preserves_flags)
            );
        }
    }
}

/// 读取 32 位 MMIO 寄存器
///
/// ARM64 不使用 x86 的 I/O 端口空间，而是使用内存映射 I/O（MMIO）。
/// 设备寄存器被映射到物理地址空间的特定区域。
///
/// QEMU virt 平台的设备基地址：
/// - 串口（PL011）: 0x09000000
/// - GPIO: 0x08000000
/// - 定时器: 0x08001000
///
/// # 参数
/// - `addr`: 设备的 MMIO 物理地址
///
/// # 返回
/// - 读取到的 32 位数据
#[inline(always)]
pub fn mmio_read(addr: usize) -> u32 {
    let value: u32;
    unsafe {
        core::arch::asm!(
            "ldr {0}, [{1}]",
            out(reg) value,
            in(reg) addr,
            options()
        );
    }
    value
}

/// 写入 32 位 MMIO 寄存器
///
/// # 参数
/// - `addr`: 设备的 MMIO 物理地址
/// - `value`: 要写入的 32 位数据
#[inline(always)]
pub fn mmio_write(addr: usize, value: u32) {
    unsafe {
        core::arch::asm!(
            "str {1}, [{0}]",
            in(reg) addr,
            in(reg) value,
            options()
        );
    }
}

/// 发送 IPI（核间中断）给另一个 CPU
///
/// 在多核 ARM64 系统中，需要 IPI 来在 CPU 核之间通信。
/// 这里是最简单的单核实现，IPI 是空操作。
pub fn send_ipi(_cpu: usize) {
    // 单核实现：什么都不做
}
