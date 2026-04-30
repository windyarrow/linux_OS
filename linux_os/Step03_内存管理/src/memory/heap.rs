//! # 堆分配器（裸指针版本）
//!
//! ## 设计
//! - 堆地址硬编码为固定值
//! - bump pointer 方案：只增不减
//! - 单核内核：手动 impl Send + Sync

use core::alloc::{GlobalAlloc, Layout};

// =============================================================================
// 固定堆配置
// =============================================================================

#[cfg(target_arch = "aarch64")]
const HEAP_START: usize = 0x48000000;

#[cfg(target_arch = "x86_64")]
const HEAP_START: usize = 0x0800000;

const HEAP_SIZE: usize = 128 * 1024 * 1024;
const HEAP_END: usize = HEAP_START + HEAP_SIZE;

// =============================================================================
// 全局 bump 指针（裸指针，手动实现 Send + Sync）
// =============================================================================

/// 全局 bump 指针包装器
/// 手动 impl Send + Sync：单核内核下无需同步
struct GlobalBump {
    ptr: *mut usize,
}

// SAFETY: 单核内核不存在数据竞争，bump 只增不减
unsafe impl Send for GlobalBump {}
unsafe impl Sync for GlobalBump {}

static HEAP_BUMP: GlobalBump = GlobalBump {
    ptr: HEAP_START as *mut usize,
};

// =============================================================================
// 公开 API
// =============================================================================

/// 初始化堆分配器
pub fn init(_heap_start: usize, _heap_size: usize) {
    unsafe {
        HEAP_BUMP.ptr.write(HEAP_START);
    }
}

/// 分配内存
pub unsafe fn allocate(layout: Layout) -> Option<*mut u8> {
    let align = layout.align();
    let size = layout.size();

    let current = HEAP_BUMP.ptr.read();
    let aligned = (current + align - 1) & !(align - 1);

    if aligned + size > HEAP_END {
        return None;
    }

    HEAP_BUMP.ptr.write(aligned + size);
    Some(aligned as *mut u8)
}

pub fn get_start() -> usize {
    HEAP_START
}

pub unsafe fn get_used() -> usize {
    HEAP_BUMP.ptr.read() - HEAP_START
}

// =============================================================================
// GlobalAlloc
// =============================================================================

pub struct BumpAllocator;

unsafe impl GlobalAlloc for BumpAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        allocate(layout).unwrap_or(core::ptr::null_mut())
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {}
}
