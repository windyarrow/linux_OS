//! # 内存管理模块
//!
//! ## 设计
//! - physical: 物理内存探测（纯函数，无状态）
//! - heap: Bump Allocator（使用 .bss 段存储状态）
//! - pagetable: 简易页表（暂时 no-op）
pub mod physical;
pub mod heap;
pub mod pagetable;

/// 初始化内存管理
pub fn init() {
    // 获取第一个可用内存区域
    if let Some(region) = physical::get_first_available() {
        // 初始化堆分配器
        heap::init(region.base, region.size);
    }
}
