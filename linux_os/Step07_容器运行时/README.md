# Step 07：容器运行时

## 目标

实现 Linux 命名空间和 chroot，实现容器的基本隔离机制。

## 原理

### 容器 vs 虚拟机

```
虚拟机：完全虚拟化硬件
  宿主机 → Hypervisor → VM1, VM2, VM3...
  每个 VM 有自己的内核

容器：操作系统级虚拟化（共享内核）
  宿主机 Linux 内核 → Container1, Container2, Container3...
  容器共享同一个内核，只是"看起来"有独立的文件系统/PID等
```

### Linux 命名空间（Namespaces）

Linux 提供了 8 种命名空间隔离：

| 命名空间 | 隔离内容 | clone flag |
|---|---|---|
| PID | 进程 ID | CLONE_NEWPID |
| Mount | 挂载点/文件系统 | CLONE_NEWNS |
| Network | 网络设备/端口 | CLONE_NEWNET |
| UTS | 主机名/域名 | CLONE_NEWUTS |
| IPC | 信号量/消息队列 | CLONE_NEWIPC |
| User | 用户 ID/组 ID | CLONE_NEWUSER |
| Cgroup | Cgroup 根目录 | CLONE_NEWCGROUP |
| Time | 时钟 | CLONE_NEWTIME |

### chroot / pivot_root

- `chroot`：改变进程的根目录（/ 不再是真正的 /）
- `pivot_root`：更彻底地切换根文件系统
- 容器用它来提供"独立的文件系统视图"

### 实现内容

1. **namespace syscall**
   - 实现 `clone(CLONE_NEWNS | CLONE_NEWPID | ...)`
   - 创建新的 namespace

2. **procfs 完整实现**
   - /proc/self/*（pid/stat/mem/cmdline）
   - 容器内看到的是自己的 PID 命名空间

3. **chroot / pivot_root**
   - 实现根文件系统切换
   - 挂载 /dev, /proc, /sys 等必要目录

4. **容器 init 进程**
   - PID 1 在容器内必须有一个 init 进程
   - 处理僵尸进程回收、信号转发

## 代码预览

```rust
// src/container/mod.rs
pub struct Container {
    pub pid_ns: Arc<PidNamespace>,
    pub mount_ns: Arc<MountNamespace>,
    pub cgroup: Option<Arc<Cgroup>>,
    pub rootfs: PathBuf,
}

impl Container {
    pub fn spawn<F>(&self, func: F) -> Result<Pid>
    where F: FnOnce()
    {
        // 1. 创建新的 PID namespace
        // 2. 设置新的 mount namespace
        // 3. chroot 到 rootfs
        // 4. 创建 init 进程
        // 5. 执行用户程序
    }
}
```
