# Apple Silicon 本地构建与验收

本流程面向原生 arm64 macOS。CI 为目标分支 macos-dev 的代码 PR 使用 macos-26 runner。请记录所构建的提交、系统版本、工具版本和编码探针输出，便于在第二台机器重复验证。

## 准备工具与源码

安装 Xcode Command Line Tools、Homebrew、Rust 1.94 或更新版本、Python 3 和 Node.js 18 或更新版本。在已有 fork 检出中切换到待验收的固定提交。以下命令在仓库根目录运行。

```bash
test "$(uname -m)" = arm64
git rev-parse HEAD
sw_vers
xcrun clang --version
rustc -Vv
cargo -V
node -v
python3 -V
bash .github/ci/macos-ffmpeg.sh
```

探针将双声道 48 kHz 合成静音用 libvorbis 编码为 Ogg，再用 ffprobe 确认编码格式并解码。如果脚本安装了 Homebrew 的 ffmpeg-full，请在当前构建终端执行脚本打印的 PATH 命令，让 Cargo 的资源导入步骤继承同一工具。

## 本机构建

```bash
export CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0
python3 tools/verify_audio_policy.py --source .
python3 tools/export_timeline.py --check
cargo build --locked --bin clannad-remake
python3 .github/ci/check-macos-layout.py target/debug/clannad-remake
bash .github/ci/macos-executable.sh target/debug/clannad-remake
```

macOS 构建将大型美术资源保留为本地读取的描述符，以避免主 Mach-O 映像与 dyld 共享区域重叠。构建时只读取现有资源的元数据，不生成新的美术资源包。交互启动应显式指定包含已获授权的本地资源目录的根路径：

```bash
./target/debug/clannad-remake --resource-root "$PWD"
```

也可使用 CLANNAD_RESOURCE_ROOT。此阶段的 Finder 资源根目录选择和持久化仍待后续接入；无资源根目录的普通 GUI 启动会明确报错，命令行音频策略检查不依赖该目录。不要把该目录或未获授权的素材上传到发行包。

要在本机检查应用包，可运行 `python3 tools/package.py --profile debug`。打包器在 dist 中创建版本目录与 ZIP。请在新的空目录解压 ZIP，检查 Contents/Info.plist、入口文件可执行权限和 Mach-O 架构，可用明确的本地资源根目录从终端启动进行预验收。Finder 双击启动待资源根目录交互接入后验收。正式发布还需核对包内每项素材的再分发授权，及发行使用的签名配置。

## 实机验收记录

记录机型、macOS 版本、提交、ZIP 的 SHA-256 和测试日期。使用干净用户配置以及玩家自备的原版目录。为每项记录观察结果和证据位置。

1. 从 Finder 冷启动并进入资源设置，记录首次启动提示。
2. 选择原版路径或手动输入，记录校验、资源导入和再次打开的结果。
3. 进入剧情，观察文本、立绘、背景、音乐与语音，在选项处分支并记录所选项及结果。
4. 保存至指定槽位，完全退出后重开，读档并核对章节、文本及选项状态。

Finder 的 PATH、资源目录选择和存档持久化均需在实机上核验。
