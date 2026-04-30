# Step 02：串口驱动 + 调试输出

## 目标

实现真正的串口驱动，通过串口输出看到内核日志 "OK"。

## 原理

### 串口是内核的"眼睛"

内核没有图形界面，无法用 `println!` 输出到屏幕。调试内核的唯一方式是**串口**。

串口（UART）是一种简单的字符设备：
- 发送：`outb(COM1_PORT, byte)` 把字节写到串口寄存器（x86_64）
- 发送：写入 MMIO 寄存器（aarch64）
- QEMU 把串口数据转发到宿主机的终端

### 两套 UART 硬件

| 硬件 | 架构 | I/O 方式 | 端口/地址 |
|---|---|---|---|
| 16550 UART | x86_64 | I/O 端口 | 0x3F8 (COM1) |
| PL011 UART | aarch64 | MMIO | 0x09000000 |

### 实现内容

1. **x86_64 串口驱动（16550）**
   - 初始化：设置波特率（115200）、8N1 格式
   - 发送：轮询等待 LSR bit 5 (THRE) = 1，然后写入 THR

2. **aarch64 串口驱动（PL011）**
   - 初始化：设置波特率（IBRD=1, FBRD=0）、8N1 格式、启用 UART
   - 发送：轮询等待 FR bit 7 (TXFE) = 1，然后写入 DR

3. **print! 宏**
   - 把字符串按字节输出到串口
   - 使用 `core::fmt::Arguments` 和 `core::fmt::Write` trait
   - 自动处理 `\n` → `\r\n` 转换

## 验证

运行后应在 QEMU 终端看到：`OK`

## 文件结构

```
Step02_串口输出/
├── src/
│   ├── main.rs          # 内核入口 + print! 宏
│   └── arch/
│       ├── mod.rs       # 架构抽象（putchar 接口）
│       ├── x86_64.rs    # x86_64halt + uart_16550 驱动
│       └── aarch64.rs   # aarch64 halt + uart_pl011 驱动
├── build.sh             # 编译脚本
├── run.sh               # 运行脚本
└── README.md
```
