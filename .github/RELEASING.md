# 自动构建与发布

在 Actions 中使用 **Build game release**。日常 push 和 PR 继续运行现有检查。

| 游戏包 | 源码 | 构建环境 |
| --- | --- | --- |
| Linux x86_64 | 版本标签指向的提交 | Ubuntu 24.04 |
| Windows x64 | `windows_platform` | Ubuntu 24.04，MinGW 交叉编译 |
| Android ARM64 | `android_platform` | Ubuntu 24.04，JDK 17、Android SDK 35、NDK r27 |
| macOS Apple Silicon（可选、实验性） | `macos_platform` | macOS 15 ARM64 |

开始时将各平台分支解析为固定提交，检查 `Cargo.toml` 的版本和发布者一致；构建期间分支的新提交不会混入这次发行。固定提交会写进 Release 说明。macOS 当前使用临时本地签名，尚未接入 Apple Developer 签名或公证。

默认构建和公开发行包不得嵌入或携带原版游戏音频。构建前检查源分支的 `packaging/audio-policy.json` 和 Git 跟踪文件，打包前检查可执行文件的外部音频构建标记；Linux CI 还会验证缺少本地音频时必须要求原版目录。尚未迁移此约束的平台分支会被发布流程拦截，须在 Linux 用户验收、同步并验证各平台后再发布。已有旧发行包不会由这次修改自动替换。

## 首次配置签名

正式打包必须沿用现有 Murongxin 证书，证书指纹已固定。缺少密钥或指纹不符会在编译前失败，不会生成替代密钥。

使用拥有仓库 Secrets 写入权限的 GitHub CLI 登录，然后在保存着原有签名配置的机器上执行：

```bash
gh auth login
python3 .github/ci/configure_signing.py
```

脚本校验证书后，将现有密钥和密码加密写入仓库 Actions Secrets：

- `CLANNAD_RELEASE_P12_BASE64`
- `CLANNAD_RELEASE_PASSWORD`

私钥不会提交到 Git、写入命令参数或上传到 Release；构建机临时文件在任务结束时删除。无需额外提供发布 token，工作流使用该次运行的 `GITHUB_TOKEN`。

## 发布新版本

1. 完成各平台分支的修改，并将版本号统一为准备发布的版本，例如 `2.0.1`。
2. 在包含这些版本信息的 `main` 提交上创建标签并推送：

   ```bash
   git tag v2.0.1
   git push origin v2.0.1
   ```

3. 工作流检查版本和签名，创建未公开的 Release 草稿。每个构建任务先验证草稿读取、上传和下载权限，再构建 Linux、Windows、Android，上传所有游戏包和校验文件。
4. 全部任务成功后才公开 Release。失败时保留草稿供排查；已发布版本不会被覆盖。

游戏包使用 **2000MiB 分卷**，每个文件小于 GitHub Release 的 2GiB 上限。分卷保留原始 APK、ZIP 或 TAR.GZ，下载同平台全部分卷后用 7-Zip 打开 `.7z.001`。最终附带 `SHA256SUMS.txt` 和 `ORIGINAL-SHA256SUMS.txt`，不发布签名旁文件、证书或开发记录。包直接上传 Release 草稿，不另外长期保留整套 Actions artifacts。

## 手动验证与构建

在 Actions → **Build game release** → **Run workflow**，选择 `main`，填写已有版本标签：

- **validate_only**：只检查源提交、版本和签名，不编译、不创建 Release；可用已有 `v2.0.0` 检查首次配置。
- **include_macos**：同时构建实验性 macOS 包。
- **test_build**：使用各平台分支的当前提交完整试跑，`tag` 填源码版本（例如 `v2.0.0`）。生成独立的 `build-test-v2.0.0-运行编号` 标签和草稿，保留游戏版本号；即使勾选 publish，也不会公开测试草稿。验证完成后可删除该草稿和专用测试标签，保留正式版本。
- **publish**：全部成功后公开；不勾选则保留草稿，供维护者先下载检查。

正式构建要求填写尚未发布的版本标签。重试草稿时，各平台固定提交必须与草稿记录相同；若分支已经变化，先检查并删除旧草稿，再重新发起。需要重试某一失败任务时，优先使用 Actions 的 **Re-run failed jobs**，沿用本次固定提交。
