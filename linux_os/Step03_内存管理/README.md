# Step 03：内存管理

## 目标

实现物理内存探测和堆分配器，为后续步骤提供内存管理能力。

## 原理

### 为什么需要内存管理

Step 01-02 的代码：
- 没有动态内存分配
- 所有变量都是编译时已知大小的静态变量
- 无法处理"运行才知道大小"的数据结构（如 Vec）

### 物理内存探测

内核需要知道物理内存有多大：
- x86_64：使用 UEFI 的 E820 表，或 BIOS 的 `int 0x15, ah=0xe820`
- aarch64：使用设备树（DTB）的 `memory` 节点

### 物理内存分配器

Buddy System（伙伴系统）：
- 按 2 的幂次分配内存块（4KB, 8KB, 16KB...）
- 合并时检查"伙伴"是否可以合并
- 简单高效，内核常用

Slab 分配器（后续步骤）：
- 基于 buddy system
- 针对小对象优化（kmalloc）
- Linux 内核使用

### 实现内容

1. **物理内存探测**
   - 读取可用物理内存范围
   - 建立物理页帧管理器

2. **堆分配器**
   - 实现 `alloc::alloc::GlobalAlloc`
   - 提供 `alloc()` 和 `dealloc()`
   - 基于 bump allocator（简单，适合内核）

3. **页表管理（简化版）**
   - 建立内核空间的页表映射
   - 提供 `map_page()` / `unmap_page()`

## 代码预览

```rust
// src/memory/mod.rs
pub struct PhysicalFrame {
    pub addr: usize,
}

pub fn alloc_frame() -> Option<PhysicalFrame> {
    // buddy system 分配
}

pub fn free_frame(frame: PhysicalFrame) {
    // 归还到 buddy system
}
```
