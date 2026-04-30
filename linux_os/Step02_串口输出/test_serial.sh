#!/bin/bash
# 最小化测试：直接运行 QEMU，不使用 timeout wrapper
# 如果串口驱动工作，应该立即看到 "OK"

cd "$(dirname "$0")"

echo "内核文件: build/linux_os.bin"
ls -la build/linux_os.bin

echo ""
echo "ELF 信息:"
readelf -h build/linux_os.bin | grep -E "Entry|Machine|Type"

echo ""
echo "开始运行 QEMU（5秒后自动结束）..."
echo "--- QEMU 输出开始 ---"

# 使用 script 命令捕获所有输出（包括串口）
# 或者直接用 -serialstdio
timeout 5 qemu-system-aarch64 \
    -machine virt \
    -cpu cortex-a57 \
    -kernel build/linux_os.bin \
    -nographic \
    -serial stdio \
    -m 256M \
    -d unimp \
    -no-reboot

EXIT=$?
echo "--- QEMU 输出结束 ---"
echo "Exit code: $EXIT"
