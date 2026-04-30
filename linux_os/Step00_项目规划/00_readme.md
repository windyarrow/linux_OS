# Step 00：项目规划与学习方法

## 项目目标

用 Rust 编写一个操作系统内核，支持 **x86_64** 和 **aarch64**（ARM64）双架构，通过 Linux syscall 兼容层 + Linux rootfs 容器方案，实现运行任意 Linux 程序的能力。

## 双架构设计

```
linux_os/
├── src/
│   ├── arch/
│   │   ├── common/          # 架构通用代码（所有架构共享）
│   │   │   ├── mod.rs      # 通用接口定义
│   │   │   └── types.rs    # 公共类型
│   │   ├── x86_64/         # x86_64 特定实现
│   │   │   ├── start.rs    # 启动入口
│   │   │   ├── interrupt.rs # 中断处理
│   │   │   ├── gdt.rs      # 全局描述符表
│   │   │   └── paging.rs   # 页表管理
│   │   └── aarch64/        # ARM64 特定实现
│   │       ├── start.rs    # 启动入口
│   │       ├── interrupt.rs # 中断处理
│   │       └── paging.rs   # 页表管理
│   ├── syscall/            # 系统调用层
│   │   ├── mod.rs          # syscall 分发
│   │   ├── fs.rs           # 文件 syscall
│   │   ├── process.rs      # 进程 syscall
│   │   ├── memory.rs       # 内存 syscall
│   │   └── linux_compat/   # ★ Linux syscall 兼容层
│   │       ├── mod.rs      # Linux syscall 编号定义
│   │       └── numbers.rs   # Linux syscall 号（write=1, read=0 等）
│   ├── memory/             # 内存管理
│   │   ├── mod.rs          # 物理内存分配器
│   │   └── heap.rs         # 堆分配器
│   ├── vfs/                # 虚拟文件系统
│   │   ├── mod.rs          # VFS 主模块
│   │   ├── tmpfs.rs        # 临时文件系统
│   │   └── devfs.rs        # 设备文件系统
│   └── container/          # ★ 容器运行时
│       ├── mod.rs          # 容器管理
│       ├── namespace.rs    # Linux 命名空间
│       └── cgroup.rs       # cgroups 资源限制
├── build/                  # 构建输出
└── rootfs/                 # Linux rootfs 镜像
```

## 架构通用接口设计

所有架构共享同一个内核 API，通过 trait 抽象硬件差异：

```rust
// src/arch/common/mod.rs
// 所有架构必须实现的trait，内核其余代码通过这些接口与硬件交互

/// 架构特定的启动入口
pub trait Arch {
    /// 早期串口初始化
    fn early_serial_init();
    /// 启用中断
    fn enable_interrupts();
    /// 禁用中断
    fn disable_interrupts();
    /// 暂停 CPU（halt）
    fn halt();
    /// 获取当前栈指针
    fn get_sp() -> usize;
}

/// 物理内存布局
pub trait MemoryLayout {
    /// 内核加载基地址
    const KERNEL_BASE: usize;
    /// 物理内存起始地址
    const DRAM_BASE: usize;
    /// 初始栈大小
    const STACK_SIZE: usize;
    /// 物理内存结束地址（由引导加载器填充）
    fn dram_end() -> usize;
}
```

## 实现步骤总览

| 步骤 | 内容 | 目标 |
|---|---|---|
| Step 01 | 最小可运行内核 | QEMU 启动并输出 "OK" |
| Step 02 | 串口驱动 + 调试输出 | 通过串口看到内核日志 |
| Step 03 | 内存管理 | 实现物理内存分配 |
| Step 04 | 简单 syscall | 实现 exit/read/write |
| Step 05 | ELF 加载 | 运行静态链接程序 |
| Step 06 | 进程调度 | 支持 fork/exec/wait |
| Step 07 | 容器运行时 | 命名空间 + chroot |
| Step 08 | 运行 rootfs | 启动完整 Linux 环境 |

## 学习方法

### 每一步的结构

每个 Step 目录包含：

```
Step0X_名称/
├── README.md        # 本步骤的目标、原理、代码说明
├── 代码/
│   └── *.rs         # 对应模块的代码文件
└── 验证/
    └── run.sh       # 编译并用 QEMU 运行
```

### 验证流程

每一步完成后，运行：

```bash
cd linux_os/Step0X_名称/验证
bash run.sh
```

应该在 QEMU 中看到预期结果，然后阅读代码和 README 理解原理。

## 关键参考资源

### Redox 内核源码（直接参考）

```
redoxkernel/kernel/src/
├── main.rs              # 内核入口，kmain() 函数
├── startup/mod.rs        # 启动初始化，了解 Bootstrap 结构
├── syscall/mod.rs        # syscall 分发，match a { SYS_WRITE => ... }
├── context/mod.rs        # 进程上下文管理
├── context/switch.rs    # 上下文切换实现
├── memory/mod.rs        # 内存管理主模块
└── arch/
    ├── x86_64/start.rs  # x86_64 启动代码
    └── aarch64/start.rs # aarch64 启动代码
```

### Linux 源码（syscall 参考）

Linux syscall 编号定义在：
```
arch/x86/entry/syscalls/syscall_64.tbl   # x86_64 syscall 表
include/uapi/asm-generic/unistd.h         # 通用 syscall 号
```

### rCore-Tutorial（教学参考）

清华 rCore-Tutorial 是用 Rust 写 OS 的最佳学习资源：
- https://github.com/rcore-os/rCore-Tutorial
- 适合作为每一步的具体实现参考

## 下一章：Step 01 — 最小可运行内核

Step 01 将创建项目的骨架代码：
- Cargo.toml 配置（no_std + 目标平台）
- x86_64 和 aarch64 的启动入口
- 链接脚本（决定内存布局）
- 在 QEMU 上验证内核能启动
