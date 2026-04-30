# Step 06：进程调度

## 目标

实现进程管理，支持 fork/exec/wait，实现简单的调度器。

## 原理

### 进程 = 独立的地址空间 + 执行上下文

每个进程有：
- 独立的页表（隔离的虚拟地址空间）
- 独立的寄存器快照（context）
- 独立的文件描述符表

### fork 的语义

fork 创建一个子进程：
- 子进程拥有父进程地址空间的**副本**（Copy-on-Write）
- 子进程的返回值是 0，父进程的返回值是子进程的 PID
- 父子进程从 fork 返回后的下一条指令开始执行

### exec 的语义

exec 用一个新程序替换当前进程的地址空间：
- 保留 PID、文件描述符（除非设置 close-on-exec）
- 加载新程序的 ELF
- 跳转到新程序的入口

### 调度器

最简单的调度器：**轮转调度（Round-Robin）**
- 每个进程运行一个时间片（time slice）
- 时间片用完，切换到下一个进程
- 用定时器中断（Timer IRQ）触发调度

### 实现内容

1. **进程控制块（PCB）**
   ```rust
   pub struct Process {
       pub pid: u64,
       pub state: ProcessState,
       pub context: Context,  // 寄存器快照
       pub page_table: PageTable,
       pub parent: Option<Pid>,
   }
   ```

2. **fork 实现**
   - 复制当前进程的页表（COW）
   - 创建新的 Process 结构
   - 复制上下文，修改返回值

3. **exec 实现**
   - 释放旧地址空间
   - 加载新 ELF
   - 重置寄存器

4. **wait 实现**
   - 父进程等待子进程退出
   - 收集子进程的退出码

5. **调度器**
   - 维护就绪队列
   - 定时器中断触发 schedule()

## 代码预览

```rust
// src/context/mod.rs
pub enum Status {
    Ready,
    Running,
    Sleeping,
    Zombie,
}

pub struct Context {
    pub registers: [usize; 31],  // x86_64: rax, rbx, rcx ...
    pub sp: usize,
    pub pc: usize,
}
```
