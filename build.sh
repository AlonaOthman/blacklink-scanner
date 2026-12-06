#!/bin/bash

# BlackLink Scanner 构建脚本
# Resources & latency (GUI F1 / src/resource.rs): ~4FPS · ~500ms · ~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence — platform quality default, not peel treadmill.

set -e

echo "🔗 BlackLink Scanner 构建脚本"
echo "=============================="

# 检查 Rust 环境
if ! command -v cargo &> /dev/null; then
    echo "❌ 错误: 未找到 cargo，请先安装 Rust"
    echo "   安装命令: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
fi

echo "✅ Rust 环境检查通过"
echo ""

# 构建选项
BUILD_MODE=${1:-release}

if [ "$BUILD_MODE" = "debug" ]; then
    echo "📦 构建 Debug 版本..."
    cargo build
    echo ""
    echo "✅ 构建完成: target/debug/blacklink-scanner"
else
    echo "📦 构建 Release 版本..."
    cargo build --release
    echo ""
    echo "✅ 构建完成: target/release/blacklink-scanner"
fi

# 显示文件大小
if [ -f "target/release/blacklink-scanner" ]; then
    SIZE=$(du -h target/release/blacklink-scanner | cut -f1)
    echo "📊 文件大小: $SIZE"
fi

echo ""
echo "🚀 使用方法:"
echo "   CLI: ./target/release/blacklink-scanner scan https://example.com"
echo "   GUI: 双击运行 target/release/blacklink-scanner"
echo ""
echo "📚 更多信息请查看 README.md"
