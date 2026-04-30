# Step 05：ELF 加载

## 目标

实现 ELF 文件解析，加载并执行用户态程序。

## 原理

### ELF 是什么

ELF（Executable and Linkable Format）是 Linux/Unix 的标准可执行文件格式：

```
+------------------+
| ELF Header       |  ← 程序入口地址（e_entry）
+------------------+
| Program Header 1 |  ← PT_LOAD: 描述需要加载到内存的段
+------------------+
| Program Header 2 |
+------------------+
| ...              |
+------------------+
| .text (代码)      | ← 加载到内存
+------------------+
| .rodata (常量)    |
+------------------+
| .data (数据)      |
+------------------+
| .bss (零)        |
+------------------+
```

### ELF 加载过程

1. **读取 ELF Header** 验证魔数（0x7F + "ELF"）
2. **读取 Program Headers** 找到所有 PT_LOAD 段
3. **为每个段分配内存**（mmap）
4. **复制段内容** 到用户空间
5. **设置栈**（argc, argv, envp）
6. **跳转到入口**（usr_mode_jump(e_entry)）

### 实现内容

1. **ELF 解析**
   - 解析 ELF Header（64位/32位）
   - 解析 Program Header 表
   - 提取段类型（PT_LOAD）

2. **用户内存映射**
   - `mmap` syscall：映射物理页到用户虚拟地址
   - 用户地址空间：从 0x400000 开始（x86_64）

3. **用户程序跳转**
   - 设置用户态栈
   - 切换到用户态（修改 CS/SS 等寄存器）
   - 跳转到程序入口

4. **initramfs 加载**
   - 内核打包一个初始 ramfs（包含 init 程序）
   - 引导时从 initramfs 加载第一个程序

## 代码预览

```rust
// src/elf.rs
pub fn load_elf(data: &[u8]) -> Result<ElfBinary> {
    // 1. 验证 ELF 魔数
    let magic = &data[0..4];
    if magic != b"\x7fELF" { return Err("Not ELF"); }
    
    // 2. 读取入口地址
    let entry = read_elf_header::<Elf64_Ehdr>(data).e_entry;
    
    // 3. 遍历 program headers，找 PT_LOAD
    // 4. 映射内存并复制数据
    // 5. 返回 { entry, stack }
}
```
