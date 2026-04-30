# Step 04：简单 syscall

## 目标

实现 3 个最基本的 Linux syscall：exit、read、write。

## 原理

### 什么是 syscall

syscall（系统调用）是用户态程序请求内核服务的机制：

```
用户程序: write(fd, "Hello", 5)
    ↓ 触发软中断（x86: int 0x80, sysenter / syscall）
内核:    处理 write 请求
    ↓
把 "Hello" 复制到用户缓冲区
    ↓
返回 5（写入的字节数）
```

### Linux syscall 编号（x86_64）

| syscall | 编号 | 参数1 | 参数2 | 参数3 |
|---|---|---|---|---|
| read | 0 | fd | buf | count |
| write | 1 | fd | buf | count |
| exit | 60 | exit_code | — | — |

### 实现内容

1. **系统调用入口**
   - x86_64：`syscall` 指令触发内核态切换
   - aarch64：`svc #0` 指令
   - 从特定寄存器读取 syscall 编号和参数

2. **syscall 分发器**
   ```rust
   match syscall_number {
       0 => sys_read(a, b, c),
       1 => sys_write(a, b, c),
       60 => sys_exit(a),
       _ => -ENOSYS,
   }
   ```

3. **exit 实现**
   ```rust
   fn sys_exit(code: usize) -> ! {
       // 打印退出码，然后 halt
       loop { halt(); }
   }
   ```

4. **read/write 实现**
   - 简单的轮询输入
   - 串口输出

## 代码预览

```rust
// src/syscall/mod.rs
pub fn handle_syscall(nr: usize, a: usize, b: usize, c: usize) -> isize {
    match nr {
        SYS_READ => sys_read(a, b, c),
        SYS_WRITE => sys_write(a, b, c),
        SYS_EXIT => { sys_exit(a); }
        _ => -ENOSYS,
    }
}
```
