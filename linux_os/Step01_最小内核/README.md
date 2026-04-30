# Step 01：最小可运行内核

## 目标

创建项目骨架，让内核在 QEMU 上启动并进入 halt 循环。

## 原理

### no_std：内核没有标准库

标准库（std）依赖操作系统提供文件、网络、线程等抽象。
内核是"最底层的软件"，没有任何 OS API 可用，所以不能用 std。

解决方案：`#![no_std]` 告诉 Rust 不要链接标准库。

### no_main：不用 main 入口

普通程序用 `main()` 作为入口点。
裸机内核没有 main 函数——CPU 上电后直接跳转到 `_start` 标签。

解决方案：`#![no_main]` 告诉 Rust 不要生成 main 入口代码。

### #[no_mangle]：导出内核符号

Rust 编译器默认会"修饰"（mangle）函数名以支持重载。
链接器需要找到 `_start` 符号，所以必须禁止名称修饰。

解决方案：`#[no_mangle]` 告诉 Rust 保持函数名不变。

### #[panic_handler]：处理 panic

`no_std` 环境没有 `std::panic::panic_handler`，
所以必须自己定义一个 panic 处理函数。

## 代码结构

### src/main.rs

- `#[panic_handler]`: panic 时进入无限循环
- `_start`: 内核入口点，调用 `arch::early_init()` 然后 halt

### src/arch/mod.rs

- 条件编译选择 x86_64 或 aarch64 实现
- `early_init()`: 架构特定早期初始化
- `halt()`: 暂停 CPU

### src/arch/x86_64.rs

- `early_init()`: 空操作（假设引导加载器已完成）
- `halt()`: `hlt` 指令无限循环
- `inb()`/`outb()`: x86 I/O 端口读写（供后续步骤使用）

### src/arch/aarch64.rs

- `early_init()`: 空操作
- `halt()`: `wfi`（Wait For Interrupt）指令无限循环
- `mmio_read()`/`mmio_write()`: ARM MMIO 读写（供后续步骤使用）

## 构建和运行

```bash
bash build.sh   # 编译内核
bash run.sh     # 在 QEMU 中运行
```

## 验证

运行后：
- QEMU 超时退出（5 秒后）
- 无 `unimp` 日志（说明 CPU 没有跑飞）
- 终端无输出（正常，因为 Step 01 还没有串口驱动）

## 下一步

[Step 02：串口驱动 + 调试输出](../Step02_串口输出/) — 实现真正的 UART 驱动和 print! 宏

## 文件结构

```
Step01_最小内核/
├── src/
│   ├── main.rs          # 内核入口 + print! 宏占位
│   └── arch/
│       ├── mod.rs       # 架构抽象
│       ├── x86_64.rs    # x86_64 实现
│       └── aarch64.rs   # aarch64 实现
├── linkers/             # 链接脚本
│   ├── x86_64.ld
│   └── aarch64.ld
├── targets/             # 目标 JSON
│   ├── x86_64-unknown-none.json
│   └── aarch64-unknown-none.json
├── build.sh             # 编译脚本
├── run.sh               # 运行脚本
└── README.md
```
