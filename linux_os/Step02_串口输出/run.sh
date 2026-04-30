#!/bin/bash
# =============================================================================
# Step 02 运行脚本：在 QEMU 中启动内核
#
# 使用 script -qec 强制分配 PTY，这是跨平台最可靠的串口输出方案
# =============================================================================

set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

echo -e "${YELLOW}=== Step 02: 在 QEMU 中启动内核 ===${NC}"

# 检查内核文件
if [ ! -f "build/linux_os.bin" ]; then
    echo -e "${RED}错误：build/linux_os.bin 不存在${NC}"
    echo -e "${RED}请先运行: bash build.sh${NC}"
    exit 1
fi

# 检查 script 命令
if ! command -v script &> /dev/null; then
    echo -e "${RED}错误：script 命令不可用${NC}"
    echo "请安装 util-linux 包"
    exit 1
fi

ARCH=$(uname -m)
echo "检测到架构: $ARCH"

# 读取 ELF 入口地址
ENTRY=$(readelf -h build/linux_os.bin 2>/dev/null | grep -i "entry" | awk '{print $3}')
echo "内核入口点: $ENTRY"

# 清理旧的串口日志
rm -f serial.log

case "$ARCH" in
    x86_64)
        echo -e "${GREEN}使用 x86_64 模式运行${NC}"
        script -qec \
            "timeout 5 qemu-system-x86_64 \
                -kernel build/linux_os.bin \
                -display none \
                -serial stdio \
                -m 256M \
                -no-reboot" \
            /dev/null
        ;;
    aarch64)
        echo -e "${GREEN}使用 ARM64 (aarch64) 模式运行${NC}"
        script -qec \
            "timeout 5 qemu-system-aarch64 \
                -machine virt \
                -cpu cortex-a57 \
                -kernel build/linux_os.bin \
                -display none \
                -serial stdio \
                -m 256M \
                -no-reboot" \
            /dev/null
        ;;
    *)
        echo -e "${RED}不支持的架构${NC}"
        exit 1
        ;;
esac

EXIT_CODE=$?
echo ""

if [ $EXIT_CODE -eq 124 ]; then
    echo -e "${GREEN}✓ 运行 5 秒后正常退出（内核在 halt 循环）${NC}"
elif [ $EXIT_CODE -eq 0 ]; then
    echo -e "${GREEN}✓ QEMU 正常退出${NC}"
else
    echo -e "${RED}✗ QEMU 出错退出，代码: $EXIT_CODE${NC}"
fi
