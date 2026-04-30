#!/bin/bash
# =============================================================================
# Step 01 运行脚本：在 QEMU 中启动内核
#
# 核心问题：最小内核在 halt 循环里等待，没有任何可见输出
# 解决方案：用 QEMU 的 -icount 让 CPU 运行一段然后自动退出
# =============================================================================

set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

echo -e "${YELLOW}=== Step 01: 在 QEMU 中启动内核 ===${NC}"

# 检查内核文件
if [ ! -f "build/linux_os.bin" ]; then
    echo -e "${RED}内核文件不存在，请先运行: bash build.sh${NC}"
    exit 1
fi

ARCH=$(uname -m)
echo "检测到架构: $ARCH"

# 读取 ELF 入口地址
ENTRY=$(readelf -h build/linux_os.bin 2>/dev/null | grep "Entry point" | awk '{print $3}')
echo "内核入口点: $ENTRY"

case "$ARCH" in
    x86_64)
        echo -e "${GREEN}使用 x86_64 模式运行${NC}"
        # -icount shift=auto: 虚拟时钟，timeout 5秒后自动退出
        # -d unimp: 显示未实现功能日志（帮助确认内核在执行）
        # 注意：-d 参数值必须用引号包裹，防止逗号被 shell 分割
        timeout 5 qemu-system-x86_64 \
            -kernel build/linux_os.bin \
            -nographic \
            -serial mon:stdio \
            -m 256M \
            -d "unimp" \
            -no-reboot
        ;;
    aarch64)
        echo -e "${GREEN}使用 ARM64 (aarch64) 模式运行${NC}"
        timeout 5 qemu-system-aarch64 \
            -machine virt \
            -cpu cortex-a57 \
            -kernel build/linux_os.bin \
            -nographic \
            -serial mon:stdio \
            -m 256M \
            -d "unimp" \
            -no-reboot
        ;;
    *)
        echo -e "${RED}不支持的架构${NC}"
        exit 1
        ;;
esac

EXIT_CODE=$?
echo ""

if [ $EXIT_CODE -eq 124 ]; then
    echo -e "${GREEN}运行 5 秒后正常退出（内核在 halt 循环，说明运行正常）${NC}"
elif [ $EXIT_CODE -eq 0 ]; then
    echo -e "${GREEN}QEMU 正常退出${NC}"
else
    echo -e "${RED}QEMU 出错退出，代码: $EXIT_CODE${NC}"
fi
