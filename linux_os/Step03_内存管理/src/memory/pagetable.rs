//! # 页表管理
//!
//! 本模块提供简化的页表操作，借鉴 Redox OS 的页表管理设计。
//!
//! ## 为什么需要页表？
//!
//! 操作系统使用页表实现虚拟内存：
//! - **隔离**：每个进程有独立的地址空间
//! - **映射**：虚拟地址 → 物理地址
//! - **保护**：读/写/执行权限控制
//!
//! ## x86_64 分页机制
//!
//! x86_64 使用 4 级页表：
//! ```text
//! 虚拟地址 (48-bit):
//! [ PML4 (9) | PDP (9) | PD (9) | PT (9) | Offset (12) ]
//! ```
//!
//! 每级页表有 512 个条目（PTE），每个 PTE 8 字节。
//! 每个页表大小 = 512 × 8 = 4KB（正好一页）。
//!
//! ## aarch64 分页机制
//!
//! aarch64 使用 4 级页表（4KB granule）：
//! ```text
//! 虚拟地址 (48-bit):
//! [ L0 (9) | L1 (9) | L2 (9) | L3 (9) | Offset (12) ]
//! ```
//!
//! 使用 TTBR0_EL1（用户空间）和 TTBR1_EL1（内核空间）。
//!
//! ## 本步骤简化
//!
//! Step 03 只做最基本的页表操作：
//! 1. 页表条目的读写
//! 2. 提供页表遍历的框架
//! 3. 记录映射信息（用于调试）
//!
//! ## 重要概念
//!
//! ### 页表条目（PTE）格式
//!
//! x86_64 PTE (4KB 页):
//! - bit 0: P (Present) = 1 表示此页存在
//! - bit 1: R/W = 1 表示可写
//! - bit 2: U/S = 1 表示用户可访问（0=仅内核）
//! - bit 5: A (Accessed) = 1 表示已访问
//! - bit 6: D (Dirty) = 1 表示已修改（仅对 writable 页有效）
//! - bit 7: PS (Page Size) = 1 表示是 2MB/1GB 大页
//! - bit[11:63]: 页帧号（物理地址的高位部分）
//!
//! ### aarch64 PTE 格式
//!
//! aarch64 使用以下标志位：
//! - bit 0: Valid
//! - bit 1: Table descriptor (1) or Block/Page descriptor (0 or 3)
//! - bit 5: Access flag (AF)
//! - bit 6: Shareability
//! - bit 7: Access permissions (AP[1])
//! - bit 8: AttrIndex (for memory attributes)
//! - bit[10:47]: 输出物理地址的高位部分

// =============================================================================
// 通用页表定义
// =============================================================================

/// 页大小（4KB）
pub const PAGE_SIZE: usize = 4096;

/// 页内偏移位数
pub const PAGE_SHIFT: usize = 12;

/// 页表条目数量（每级页表 512 个条目）
pub const PT_ENTRIES: usize = 512;

/// 页表大小（4KB，正好一页）
pub const PAGE_TABLE_SIZE: usize = PT_ENTRIES * 8;

/// 虚拟地址掩码（48-bit VA）
pub const VA_MASK: usize = 0x0000FFFFFFFFFFFF;

/// 获取虚拟地址的页表索引（各层级）
/// 
/// vaddr: 虚拟地址（48-bit）
/// level: 0=L0, 1=L1, 2=L2, 3=L3
#[inline(always)]
pub const fn va_to_vpn(vaddr: usize, level: usize) -> usize {
    (vaddr >> (PAGE_SHIFT + 9 * (3 - level))) & 0x1FF
}

/// 获取页内偏移
#[inline(always)]
pub const fn va_to_offset(vaddr: usize) -> usize {
    vaddr & (PAGE_SIZE - 1)
}

/// 标志位定义
pub mod flags {
    // x86_64 标志位
    pub const P: u64 = 1 << 0;    // Present
    pub const W: u64 = 1 << 1;     // Writable
    pub const U: u64 = 1 << 2;     // User accessible
    pub const A: u64 = 1 << 5;    // Accessed
    pub const D: u64 = 1 << 6;     // Dirty
    pub const XD: u64 = 1 << 63;   // Execute Disable

    // aarch64 标志位
    pub const VALID: u64 = 1 << 0;
    pub const TABLE: u64 = 1 << 1;  // 页表描述符
    pub const AF: u64 = 1 << 10;     // Access Flag
    pub const NG: u64 = 1 << 11;    // Not Global
    pub const RO: u64 = 0;
    pub const RW: u64 = 1 << 7;     // Read/Write
    pub const USER: u64 = 1 << 6;   // User accessible

    // 组合标志
    pub const KERNEL_RW: u64 = 0;       // 内核可读写
    pub const KERNEL_RO: u64 = 0;       // 内核只读
    pub const USER_RW: u64 = USER | RW;  // 用户可读写
    pub const USER_RO: u64 = USER;       // 用户只读
}

/// 创建页表条目的物理地址
pub const fn pte(addr: usize, flags: u64) -> u64 {
    (addr as u64 & !0xFFF) | flags
}

// =============================================================================
// x86_64 页表操作
// =============================================================================

#[cfg(target_arch = "x86_64")]
pub mod x86_64 {
    use super::*;

    /// x86_64 页全局目录（PGD）基址
    pub static mut PGD_BASE: usize = 0;

    /// 初始化 x86_64 页表
    /// 
    /// Step 03 简化：假设 bootloader 已经建立好了基本页表
    /// 这里只记录 PGD 基址
    pub fn init() {
        // TODO: 真正的页表初始化
        // 需要从 CR3 寄存器读取当前页表基址
    }

    /// 读取 PTE
    #[inline(always)]
    pub unsafe fn read_pte(pgd_base: usize, vaddr: usize) -> u64 {
        let level = 3; // PML4
        let vpn = va_to_vpn(vaddr, level);
        let pte_ptr = (pgd_base + vpn * 8) as *const u64;
        unsafe { core::ptr::read_volatile(pte_ptr) }
    }

    /// 写入 PTE
    #[inline(always)]
    pub unsafe fn write_pte(pgd_base: usize, vaddr: usize, pte_val: u64) {
        let level = 3; // PML4
        let vpn = va_to_vpn(vaddr, level);
        let pte_ptr = (pgd_base + vpn * 8) as *mut u64;
        unsafe { core::ptr::write_volatile(pte_ptr, pte_val) };
    }

    /// 将虚拟地址映射到物理地址
    /// 
    /// # 参数
    /// - `vaddr`: 虚拟地址（4KB 对齐）
    /// - `paddr`: 物理地址（4KB 对齐）
    /// - `flags`: 页表标志
    pub fn map_page(vaddr: usize, paddr: usize, flags: u64) -> Result<(), &'static str> {
        let pgd = unsafe { PGD_BASE };
        if pgd == 0 {
            return Err("Page table not initialized");
        }
        
        // 简化实现：只记录映射信息
        // 真正的页表遍历和映射需要建立多级页表
        let _ = unsafe { write_pte(pgd, vaddr, pte(paddr, flags | super::flags::P)) };
        
        Ok(())
    }
}

// =============================================================================
// aarch64 页表操作
// =============================================================================

#[cfg(target_arch = "aarch64")]
pub mod aarch64 {
    use super::*;

    /// aarch64 TTBR1_EL1（内核空间页表基址）
    pub static mut TTBR1: usize = 0;

    /// 页表描述符类型
    #[derive(Debug, Clone, Copy)]
    pub enum DescriptorType {
        Invalid,
        Block,      // 块描述符（2MB/1GB）
        Page,       // 页描述符（4KB）
        Table,      // 页表描述符（指向下一级）
    }

    /// 解析 PTE 的类型
    pub fn get_pte_type(pte: u64) -> DescriptorType {
        if pte == 0 {
            DescriptorType::Invalid
        } else if pte & 0x2 != 0 {
            // bit[1] = 1: Table descriptor
            DescriptorType::Table
        } else {
            // bit[1] = 0: Block or Page
            // 根据 level 决定，简化处理
            DescriptorType::Block
        }
    }

    /// 检查 PTE 是否有效
    #[inline(always)]
    pub fn is_valid(pte: u64) -> bool {
        pte & 0x1 != 0
    }

    /// 从 PTE 提取物理地址
    #[inline(always)]
    pub fn pte_to_phys(pte: u64) -> u64 {
        (pte & 0x0000FFFFFFFFF000) & !0xFFF
    }

    /// 获取 PTE 的标志位
    #[inline(always)]
    pub fn pte_flags(pte: u64) -> u64 {
        pte & 0xFFF
    }

    /// 读取当前 TTBR1_EL1 的值
    pub fn get_ttbr1() -> usize {
        unsafe { TTBR1 }
    }

    /// 设置 TTBR1_EL1
    pub fn set_ttbr1(addr: usize) {
        unsafe { TTBR1 = addr };
        // 使用 mrs/msr 指令设置 TTBR1_EL1
        unsafe {
            core::arch::asm!(
                "msr ttbr1_el1, {0}",
                in(reg) addr,
                options(nostack)
            );
        }
    }

    /// 初始化 aarch64 页表
    /// 
    /// Step 03 简化：假设 QEMU 已经建立了基本的页表
    /// 这里只分配一个简单的顶级页表
    pub fn init() {
        // 分配一个页作为 L0 页表
        if let Some(l0_base) = alloc_page() {
            unsafe {
                // 清零页表
                let ptr = l0_base as *mut u64;
                for _i in 0..512 {
                    ptr.write_volatile(0);
                }
                TTBR1 = l0_base;
            }
            
            // 设置 TTBR1_EL1
            set_ttbr1(l0_base);
        }
    }

    /// 分配一个物理页用于页表
    fn alloc_page() -> Option<usize> {
        use core::sync::atomic::{AtomicUsize, Ordering};
        // 从 0x100000 开始分配页表（1MB 处，在堆区域之外）
        static NEXT_PT: AtomicUsize = AtomicUsize::new(0x100000);

        let addr = NEXT_PT.fetch_add(PAGE_SIZE, Ordering::SeqCst);
        if addr < 0x50000000 {
            Some(addr)
        } else {
            None
        }
    }

    /// 读取页表条目
    /// 
    /// # 参数
    /// - `base`: 页表基址（物理地址）
    /// - `index`: 条目索引 (0-511)
    #[inline(always)]
    pub unsafe fn read_pte(base: usize, index: usize) -> u64 {
        let ptr = (base + index * 8) as *const u64;
        core::ptr::read_volatile(ptr)
    }

    /// 写入页表条目
    #[inline(always)]
    pub unsafe fn write_pte(base: usize, index: usize, pte: u64) {
        let ptr = (base + index * 8) as *mut u64;
        core::ptr::write_volatile(ptr, pte);
    }

    /// 将虚拟地址映射到物理地址
    /// 
    /// # 参数
    /// - `vaddr`: 虚拟地址（4KB 对齐）
    /// - `paddr`: 物理地址（4KB 对齐）
    /// - `flags`: 页表标志（使用 super::flags 中的常量）
    /// 
    /// # 实现
    /// 遍历 4 级页表（L0 -> L1 -> L2 -> L3），建立映射。
    /// 如果中间任何页表不存在，分配一个。
    pub fn map_page(vaddr: usize, paddr: usize, flags: u64) -> Result<(), &'static str> {
        let ttbr1 = unsafe { TTBR1 };
        if ttbr1 == 0 {
            return Err("TTBR1 not initialized");
        }

        let vaddr = vaddr & VA_MASK;
        
        // 计算各级的 VPN（虚拟页号）
        let l0_idx = va_to_vpn(vaddr, 0);
        let l1_idx = va_to_vpn(vaddr, 1);
        let l2_idx = va_to_vpn(vaddr, 2);
        let l3_idx = va_to_vpn(vaddr, 3);

        // 读取 L0 PTE
        let mut l0_pte = unsafe { read_pte(ttbr1, l0_idx) };
        
        // 如果 L0 PTE 无效，分配 L1 页表
        if !is_valid(l0_pte) {
            let l1_base = alloc_page().ok_or("Failed to allocate L1 page table")?;
            // 清零
            unsafe {
                let ptr = l1_base as *mut u64;
                for _i in 0..512 {
                    ptr.write_volatile(0);
                }
            }
            // 写入 L0 PTE（Table descriptor）
            l0_pte = (l1_base as u64) | flags::TABLE | flags::AF | (3 << 8); // Inner shareable
            unsafe { write_pte(ttbr1, l0_idx, l0_pte) };
        } else {
            // 获取 L1 页表基址
            l0_pte = pte_to_phys(l0_pte);
        }

        // 读取 L1 PTE
        let l1_base = l0_pte as usize;
        let mut l1_pte = unsafe { read_pte(l1_base, l1_idx) };
        
        // 如果 L1 PTE 无效，分配 L2 页表
        if !is_valid(l1_pte) {
            let l2_base = alloc_page().ok_or("Failed to allocate L2 page table")?;
            unsafe {
                let ptr = l2_base as *mut u64;
                for _i in 0..512 {
                    ptr.write_volatile(0);
                }
            }
            l1_pte = (l2_base as u64) | flags::TABLE | flags::AF | (3 << 8);
            unsafe { write_pte(l1_base, l1_idx, l1_pte) };
        } else {
            l1_pte = pte_to_phys(l1_pte);
        }

        // 读取 L2 PTE
        let l2_base = l1_pte as usize;
        let mut l2_pte = unsafe { read_pte(l2_base, l2_idx) };
        
        // 如果 L2 PTE 无效，分配 L3 页表
        if !is_valid(l2_pte) {
            let l3_base = alloc_page().ok_or("Failed to allocate L3 page table")?;
            unsafe {
                let ptr = l3_base as *mut u64;
                for _i in 0..512 {
                    ptr.write_volatile(0);
                }
            }
            l2_pte = (l3_base as u64) | flags::TABLE | flags::AF | (3 << 8);
            unsafe { write_pte(l2_base, l2_idx, l2_pte) };
        } else {
            l2_pte = pte_to_phys(l2_pte);
        }

        // 写入最终的 L3 PTE（Page descriptor）
        let l3_base = l2_pte as usize;
        let page_pte = (paddr as u64) | flags | flags::AF | flags::VALID | (3 << 8); // Inner shareable, Access flag
        unsafe { write_pte(l3_base, l3_idx, page_pte) };

        Ok(())
    }

    /// 解除虚拟地址的映射
    pub fn unmap_page(vaddr: usize) -> Result<(), &'static str> {
        let ttbr1 = unsafe { TTBR1 };
        if ttbr1 == 0 {
            return Err("TTBR1 not initialized");
        }

        let vaddr = vaddr & VA_MASK;
        let l0_idx = va_to_vpn(vaddr, 0);
        let l1_idx = va_to_vpn(vaddr, 1);
        let l2_idx = va_to_vpn(vaddr, 2);
        let l3_idx = va_to_vpn(vaddr, 3);

        // 遍历到 L3
        let l0_pte = unsafe { read_pte(ttbr1, l0_idx) };
        if !is_valid(l0_pte) { return Err("L0 PTE not valid"); }
        
        let l1_base = pte_to_phys(l0_pte) as usize;
        let l1_pte = unsafe { read_pte(l1_base, l1_idx) };
        if !is_valid(l1_pte) { return Err("L1 PTE not valid"); }
        
        let l2_base = pte_to_phys(l1_pte) as usize;
        let l2_pte = unsafe { read_pte(l2_base, l2_idx) };
        if !is_valid(l2_pte) { return Err("L2 PTE not valid"); }
        
        let l3_base = pte_to_phys(l2_pte) as usize;
        
        // 清除 L3 PTE
        unsafe { write_pte(l3_base, l3_idx, 0) };
        
        // TLBI 操作（后续实现）
        // isb();
        
        Ok(())
    }

    /// 获取 TTBR1_EL1 的值（用于配置）
    pub fn get_ttbr1_value() -> u64 {
        unsafe { TTBR1 as u64 }
    }
}

// =============================================================================
// 通用页表 API（跨架构）
// =============================================================================

/// 初始化页表系统
/// 
/// 由架构特定代码调用。
pub fn init() {
    #[cfg(target_arch = "x86_64")]
    x86_64::init();

    #[cfg(target_arch = "aarch64")]
    aarch64::init();
}

/// 映射一个页面
/// 
/// # 参数
/// - `vaddr`: 虚拟地址（4KB 对齐）
/// - `paddr`: 物理地址（4KB 对齐）
/// - `flags`: 标志位（如 flags::KERNEL_RW）
pub fn map(vaddr: usize, paddr: usize, flags: u64) -> Result<(), &'static str> {
    #[cfg(target_arch = "x86_64")]
    x86_64::map_page(vaddr, paddr, flags)?;

    #[cfg(target_arch = "aarch64")]
    aarch64::map_page(vaddr, paddr, flags)?;

    Ok(())
}

/// 解除页面映射
pub fn unmap(vaddr: usize) -> Result<(), &'static str> {
    #[cfg(target_arch = "x86_64")]
    {
        let _ = vaddr;
        Err("x86_64 unmap not implemented")
    }

    #[cfg(target_arch = "aarch64")]
    aarch64::unmap_page(vaddr)
}

/// 查询虚拟地址是否已映射，返回物理地址
pub fn query(vaddr: usize) -> Option<usize> {
    #[cfg(target_arch = "x86_64")]
    {
        let pgd = unsafe { x86_64::PGD_BASE };
        if pgd == 0 { return None; }
        let pte = unsafe { x86_64::read_pte(pgd, vaddr) };
        if pte & flags::P != 0 {
            Some((pte as usize) & !0xFFF)
        } else {
            None
        }
    }

    #[cfg(target_arch = "aarch64")]
    {
        let ttbr1 = unsafe { aarch64::TTBR1 };
        if ttbr1 == 0 { return None; }
        
        let vaddr = vaddr & VA_MASK;
        let l0_idx = va_to_vpn(vaddr, 0);
        let l1_idx = va_to_vpn(vaddr, 1);
        let l2_idx = va_to_vpn(vaddr, 2);
        let l3_idx = va_to_vpn(vaddr, 3);

        let l0_pte = unsafe { aarch64::read_pte(ttbr1, l0_idx) };
        if !aarch64::is_valid(l0_pte) { return None; }
        
        let l1_base = aarch64::pte_to_phys(l0_pte) as usize;
        let l1_pte = unsafe { aarch64::read_pte(l1_base, l1_idx) };
        if !aarch64::is_valid(l1_pte) { return None; }
        
        let l2_base = aarch64::pte_to_phys(l1_pte) as usize;
        let l2_pte = unsafe { aarch64::read_pte(l2_base, l2_idx) };
        if !aarch64::is_valid(l2_pte) { return None; }
        
        let l3_base = aarch64::pte_to_phys(l2_pte) as usize;
        let l3_pte = unsafe { aarch64::read_pte(l3_base, l3_idx) };
        if !aarch64::is_valid(l3_pte) { return None; }
        
        Some(aarch64::pte_to_phys(l3_pte) as usize)
    }
}
