# Apple Silicon 本地构建与验收

本流程面向原生 arm64 macOS。CI 为目标分支 macos-dev 的代码 PR 使用 macos-26 runner。请记录所构建的提交、系统版本、工具版本和编码探针输出，便于在第二台机器重复验证。

## 准备工具与源码

安装 Xcode Command Line Tools、Homebrew、Rust 1.94 或更新版本、Python 3.11 或更新版本（打包使用 tomllib）和 Node.js 18 或更新版本。在已有 fork 检出中切换到待验收的固定提交。以下命令在仓库根目录运行。

```bash
test "$(uname -m)" = arm64
git rev-parse HEAD
sw_vers
xcrun clang --version
rustc -Vv
cargo -V
node -v
python3 -V
python3 -c 'import tomllib'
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

也可使用 CLANNAD_RESOURCE_ROOT。Finder 启动时，程序重新校验用户主动选择的目录并优先使用它；旧版记忆记录仍先检查应用包 Resources 根目录。没有有效目录时显示原生文件夹选择器。所选目录需要包含与构建时的资源路径、长度元数据相符的文件；默认不复制资源到应用包，配置保存在用户数据目录。原版游戏安装目录仍由音频设置单独选择。命令行音频策略检查不依赖美术资源根。若游玩期间资源丢失或解码失败，程序将尝试按正常退出规则保存可继续的进度，并在下次启动时提示重新选择目录；也可在无显式资源根参数时使用 `--reselect-resource-root`（覆盖环境变量）。macOS 使用系统窗口边框与标题栏进行移动和缩放，避免不支持的自定义拖拽调整接口。

如选择可选的「游戏资源加速」，macOS 将核验后的导入存放在
`~/Library/Application Support/org.springhill.clannad-remake/assets/audio/imported/current`，不写入应用包或可执行文件目录。已有旧位置的导入仍可只读使用，不会自动迁移或删除。再次导入在独立暂存目录完成核验后原子替换；取消、核验失败或文件系统不支持原子交换时保留原导入。

可选 4× 高清包使用[上游提供的原始 ZIP](https://github.com/MuRongxin/CLANNAD-remake/releases/tag/art-4x-20261126)，无需解压或复制。在 Config → 显示与画面 → 高清素材中选择一个或多个同版本 ZIP，可以补充、更换或移除选择；点击问号显示教程，空白遮罩、右上角 ×、Esc 均可关闭。保留选中的 ZIP，重启时重验清单与资源可达性，个别图片按需验证并解码。移动、删除、损坏或版本不匹配时使用标准素材。旧解压版仍可放在选定的外部资源根目录，或 `~/Library/Application Support/org.springhill.clannad-remake/`；两者均应包含 `assets/art-upscaled/4x/manifest.json`。显式 ZIP 选择优先（不可访问时回退标准素材），清空选择后恢复旧目录发现顺序。不同根的高清包不合并，不要修改已签名的 `CLANNAD.app`。

## 应用包结构检查

无需复制游戏资源即可验证通用打包逻辑，运行以下合成夹具测试：

```bash
python3 -m unittest discover -s tools -p test_macos_bundle.py -v
```

非 macOS 环境验证模拟 Mach-O 工具和签名返回、ZIP 文件清单、权限、错误处理、失败清理与重试。Apple Silicon macOS 还会编译无游戏内容的最小测试程序，使用与生产打包相同的流程签名 app，解压检查权限、架构、系统最低版本、系统库依赖和签名，随后启动该测试程序。这不代表实际游戏启动成功。

如已核实可打包的内容权利，才可在本机运行 `python3 tools/package.py --profile debug` 创建游戏应用包。macOS 打包要求使用与真实 Mach-O 单一架构相符的原生 Python（ARM64 主机不可用 Rosetta），检查 Mach-O 文件类型、最低 macOS 版本及系统库依赖；最低版本记录到 Info.plist，并不等于该版本已有实机测试。当前最小 app 不包含第三方动态库，因此拒绝 Homebrew、本地构建路径和 @rpath 依赖。

### 可选本地自包含验收包（不用于发布）

默认包仍不含外部美术资源及 FFmpeg 助手。仅当持有相应的本地资源使用和复制权限时，可选择 `--bundle-resource-root`，指向已获授权、与该可执行文件匹配的资源根目录。打包器从**实际暂存的可执行文件**读取 `--resource-descriptors` 返回的路径和字节长度，不扫描或整体复制资源树，也不包含原版音频、额外高清包、存档、配置等非描述符内容。只接受规范相对路径及长度匹配的普通文件，拒绝内部链接和有歧义的路径。所有资源在 app 签名前放入 `Contents/Resources`，复制时和 ZIP 解压后校验字节 SHA-256。该校验确认复制一致，不证明源素材的版权或构建时原始内容身份。

Apple Silicon 上可另外构建可选的本机 FFmpeg 运行助手（[构建、许可证及合成探针说明](AUDIO-HELPER.md)），然后通过 `--bundle-audio-helper` 提供已经成功构建的助手输出目录。打包器不自动下载或编译助手。它检查助手的 arm64 Mach-O、系统库依赖、最低系统版本、源归档固定 SHA-256、许可证及构建记录；在主 app 签名前单独 ad-hoc 签名 `Contents/Helpers/ffmpeg`。其配套源归档、许可证、构建配方和构建记录随包放在 `licenses/ffmpeg/`，解包后再次核对助手签名及文件内容。

在已核实标准素材复制与受控测试权限的前提下，志愿者一体化包示例（需要本机成功编译）：

```bash
bash packaging/macos/build-audio-helper.sh target/macos-audio-helper
python3 tools/package.py --profile debug \
    --bundle-resource-root "$PWD" --bundle-audio-helper target/macos-audio-helper
```

首次启动应自动使用签名包内标准资源，不需要自己组装，也不需要另装 FFmpeg；原版游戏目录仍由玩家自己提供。实际物理 Mac 与首次原版导入尚需人工验收。

选择其中一个或两个可选参数时，输出以 `-local-resources`、`-local-helper` 或 `-local-resources-helper` 结尾，使用者自行在本机验收；无论 debug 或 release 构建，均不生成发布者归档签名，不读取发布者签名配置。正式打包的默认行为不变。原版音频目录仍需在程序中单独选择。这些选项不授予第三方内容的复制或发布权限。

打包在 dist 内唯一私有临时目录完成；先写入 plist 和可执行文件，再暂存并验证显式选择的资源及助手（如有），然后对整个 app 做本机 ad-hoc 签名，验证签名资源封印，生成 ZIP 后实际解压校验 plist、文件清单、所有文件的字节内容和权限、Mach-O 元数据及签名。通过后才公布版本目录、签名附属文件及 ZIP（ZIP 为完成标志）；正常失败撤回本次新建文件，不覆盖或复用已有完整输出。强制终止或电源故障发生于多文件发布的极短间隙时，仍需人工检查没有 ZIP 完成标志的残留版本目录或附属文件后再处理，打包器不会自动删除未知已有路径。ad-hoc 签名不是 Developer ID 或公证；正式 release 的发布者归档签名仍需既有签名配置，并在公布前完成。应用包未验证内容授权前不得上传或公开分发。

实际包的结构、权限、架构、动态依赖与签名已有上述自动检查；仍需在新的空目录解压，并用明确的本地资源根目录从终端启动进行预验收。随后从 Finder 双击解压后的应用，验证资源根目录选择、取消、重新打开、配置持久化和原版资源设置。正式发布由上游作者负责。

## 实机验收记录

记录机型、macOS 版本、提交、ZIP 的 SHA-256 和测试日期。使用干净用户配置以及玩家自备的原版目录。为每项记录观察结果和证据位置。

1. 从 Finder 冷启动并进入资源设置，记录首次启动提示。
2. 选择原版路径或手动输入，记录校验、首次及再次导入、取消导入和再次打开的结果。确认导入只写入用户数据目录，应用签名和内容不变；第二次导入失败时原导入仍可读取。
3. 进入剧情，观察文本、立绘、背景、音乐与语音，在选项处分支并记录所选项及结果。
4. 保存至指定槽位，完全退出后重开，读档并核对章节、文本及选项状态。

Finder 的 PATH、资源目录选择和存档持久化均需在实机上核验。FFmpeg 运行时按顺序探测应用包内经授权提供的助手、Homebrew 标准路径和 PATH 候选，跳过不能处理所需音轨的工具；单候选探测最长 3 秒、总探测最长 15 秒。若没有选择且通过验证的包内助手，初次使用需要可用的外部 FFmpeg；仍需实机验证完整导入及播放。
