@echo off
REM BlackLink Scanner 构建脚本 (Windows)
REM Resources & latency (GUI F1 / src/resource.rs): ~4FPS · ~500ms · ~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence — platform quality default, not peel treadmill.

echo 🔗 BlackLink Scanner 构建脚本
echo ==============================

REM 检查 Rust 环境
where cargo >nul 2>nul
if %errorlevel% neq 0 (
    echo ❌ 错误: 未找到 cargo，请先安装 Rust
    echo    下载地址: https://rustup.rs/
    pause
    exit /b 1
)

echo ✅ Rust 环境检查通过
echo.

REM 构建选项
if "%1"=="debug" (
    echo 📦 构建 Debug 版本...
    cargo build
    echo.
    echo ✅ 构建完成: target\debug\blacklink-scanner.exe
) else (
    echo 📦 构建 Release 版本...
    cargo build --release
    echo.
    echo ✅ 构建完成: target\release\blacklink-scanner.exe
)

echo.
echo 🚀 使用方法:
echo    CLI: target\release\blacklink-scanner.exe scan https://example.com
echo    GUI: 双击运行 target\release\blacklink-scanner.exe
echo.
echo 📚 更多信息请查看 README.md
pause
