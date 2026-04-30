#!/bin/bash
# =============================================================================
# Step 01 编译脚本：构建最小可运行内核
#
# 流程：
# 1. 用 cargo build --target 编译 Rust 代码
# 2. 从 target/ 目录复制内核文件到 build/
#
# 学习要点：
# - cargo build 会自动找出所有 .rs 文件并编译
# - --target aarch64-unknown-none 指定裸机目标（no_std）
# =============================================================================

set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

echo -e "${YELLOW}=== Step 01: 构建最小内核 ===${NC}"

# 检测架构
ARCH=$(uname -m)
echo "检测到架构: $ARCH"

case "$ARCH" in
    x86_64)
        TARGET="x86_64-unknown-none"
        ;;
    aarch64)
        TARGET="aarch64-unknown-none"
        ;;
    *)
        echo -e "${RED}不支持的架构: $ARCH${NC}"
        exit 1
        ;;
esac

echo "目标平台: $TARGET"

# 创建输出目录
mkdir -p build

# =============================================================================
# 步骤 1：cargo build
#
# --target $TARGET    指定裸机编译目标
# --release           优化编译
# =============================================================================
echo -e "${GREEN}[1/3] cargo build...${NC}"

cargo build \
    --target "$TARGET" \
    --release \
    -p linux_os

echo "  编译完成"

# =============================================================================
# 步骤 2：复制内核文件
# =============================================================================
echo -e "${GREEN}[2/3] 提取内核文件...${NC}"

# cargo 输出的可执行文件路径（没有 crate-type = staticlib 时生成的是 bin）
BINARY="target/$TARGET/release/linux_os"

if [ -f "$BINARY" ]; then
    echo "  找到内核: $BINARY"
    cp "$BINARY" build/linux_os.bin
    echo "  已复制到 build/linux_os.bin"
else
    echo -e "${RED}错误：未找到内核文件${NC}"
    ls -la "target/$TARGET/release/" 2>/dev/null || echo "release 目录不存在"
    exit 1
fi

# =============================================================================
# 步骤 3：验证 ELF 文件
# =============================================================================
echo -e "${GREEN}[3/3] 验证 ELF...${NC}"

if command -v file &> /dev/null; then
    file build/linux_os.bin
fi

if command -v readelf &> /dev/null; then
    echo "入口点:"
    readelf -h build/linux_os.bin | grep Entry
fi

echo ""
echo -e "${GREEN}=== 构建完成 ===${NC}"
echo "内核文件: build/linux_os.bin"
echo ""
echo "下一步：运行 'bash run.sh' 启动 QEMU"
