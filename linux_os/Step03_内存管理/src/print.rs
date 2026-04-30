//! # 打印宏
//!
//! 提供 `print!` 和 `println!` 宏，用于串口输出

/// 向串口发送一个字符（处理 \n → \r\n 转换）
fn putchar(c: u8) {
    crate::arch::putchar(c);
}

/// 格式化并打印字符串（极简版，不依赖 std/fmt）
#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {
        $print::_print(format_args!($($arg)*));
    };
}

/// 打印字符串并换行
#[macro_export]
macro_rules! println {
    () => { $print::putchar(b'\r'); $print::putchar(b'\n'); };
    ($($arg:tt)*) => {
        $print::_print(format_args!($($arg)*));
        $print::putchar(b'\r');
        $print::putchar(b'\n');
    };
}

/// 内部打印函数（使用 format_args! 的简化实现）
#[doc(hidden)]
pub mod _print {
    use super::putchar;

    /// 将 format_args 的内容打印到串口
    pub fn _print(args: core::fmt::Arguments) {
        // 简化实现：只处理字符串字面量和基本格式
        // 完整实现需要实现 core::fmt::Write trait
        let s = match args.as_str() {
            Some(s) => s,
            None => {
                // 尝试获取 debug 格式
                return;
            }
        };
        for byte in s.bytes() {
            putchar(byte);
        }
    }
}
