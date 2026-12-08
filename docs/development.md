# 开发与构建说明

## Windows x64 开发

1. 安装 [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)，选择「使用 C++ 的桌面开发」，保留 x64 MSVC 和 Windows SDK，并确认已安装 WebView2 Runtime。[WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) · [Tauri 前置条件](https://v2.tauri.app/start/prerequisites/#windows)
2. 安装 Rustup，使用 `x86_64-pc-windows-msvc`。进入项目目录运行 `rustup show`。`rust-toolchain.toml` 选择 Rust 1.95.0 和所需组件。[Rustup](https://rustup.rs/)
3. 安装 Node.js 24.13.1 和 npm 11.14.1。需要更新 npm 时，运行 `npm.cmd install --global --no-audit npm@11.14.1`。[Node.js 24.13.1](https://nodejs.org/en/download/archive/v24.13.1)
4. 在新 PowerShell 窗口进入项目目录并运行以下命令。

```powershell
npm.cmd ci --no-audit --no-fund
npm.cmd run check
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
npm.cmd run roadmap:check
```

如需复用项目内的 Rustup，在项目目录执行以下命令后再运行 Cargo 或桌面脚本。

```powershell
$projectToolchain = Join-Path (Get-Location) '.local-toolchain'
$env:CARGO_HOME = Join-Path $projectToolchain 'cargo'
$env:RUSTUP_HOME = Join-Path $projectToolchain 'rustup'
$env:Path = "$(Join-Path $env:CARGO_HOME 'bin');$env:Path"
```

## 构建和验证桌面连接

开发时运行 `npm.cmd run desktop:dev`，在 Tauri 窗口中验证桌面调用。运行以下命令可构建并启动 Windows x64 Release 可执行文件。

```powershell
npm.cmd run desktop:build
& .\target\x86_64-pc-windows-msvc\release\star-rail-simulator.exe
```

检查桌面连接时，展开窗口底部的「桌面连接诊断」，点击「检测连接」，应显示「连接成功 · 应用版本 0.1.0」。若找不到 `link.exe`，检查 C++ 工作负载和 Windows SDK，再打开新的终端重试。Windows CI 使用相同的检查命令。[战斗输入契约](battle-contract.md) · [M01 基线](m01-baseline.md)

## 运行离线战斗核心

```powershell
cargo run --locked -p star-rail-battle-core --example m02 -- replay
cargo test --locked -p star-rail-battle-core
```

回放输出合成战斗的状态和事件 JSON。[M02 验收记录](m02-core.md) · [战斗机制调研](m02-combat-mechanics.md)

## 准备 4.7.0 数据与素材

```powershell
node scripts/m03/download.mjs
node scripts/m03/import.mjs
cargo run --offline --locked -p star-rail-profiles --example m03 -- audit .m03-data/4.7.0/catalog.json
```

首次下载获取固定修订的源表。导入、角色查询和档案操作可离线运行。开发版可读取工作区生成的目录，Release 构建可内置目录。应用优先使用已有手动导入的目录，也可在「角色」或「遗器」页手动选择生成的 `catalog.json`。[M03 实施与验证记录](m03-profiles.md)

生成目录后，运行以下命令准备角色头像、立绘、光锥图片以及遗器图标。立绘脚本需要 PATH 中有支持 WebP 的 FFmpeg。构建会将 `.m03-data/4.7.0` 中的图片打包，缺少立绘时角色配置页显示头像。[FFmpeg 下载](https://ffmpeg.org/download.html)

```powershell
node scripts/m03/download-avatars.mjs
node scripts/m03/download-character-art.mjs
node scripts/m03/download-light-cones.mjs
node scripts/m03/download-relic-icons.mjs
```

如需重建离线敌方图片，先生成敌方目录，再运行 `node scripts/m03/download-enemy-art.mjs` 并重新构建 Release。[敌方阵容与数据重建](m04-desktop.md#组队与敌方阵容)
