//! # 物理内存探测
//!
//! QEMU virt 环境下内存布局是确定的，直接返回固定值。
//! 不依赖任何 static 变量。

#[derive(Debug, Clone, Copy)]
pub struct MemoryRegion {
    pub base: usize,
    pub size: usize,
}

impl MemoryRegion {
    pub const fn new(base: usize, size: usize) -> Self {
        MemoryRegion { base, size }
    }
}

/// 获取第一个可用内存区域
///
/// QEMU virt aarch64 -m 256M：
/// - 物理 RAM: 0x40000000 ~ 0x50000000 (256MB)
/// - 内核加载: 0x40080000
/// - 堆区域: 0x48000000 ~ 0x50000000 (128MB)
pub fn get_first_available() -> Option<MemoryRegion> {
    #[cfg(target_arch = "aarch64")]
    {
        Some(MemoryRegion::new(0x48000000, 128 * 1024 * 1024))
    }

    #[cfg(target_arch = "x86_64")]
    {
        Some(MemoryRegion::new(0x800000, 128 * 1024 * 1024))
    }
}
