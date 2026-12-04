CLANNAD 重制版 · Linux 便携版

完整解压发布包，保留目录结构。在解压目录运行：

    ./clannad-remake

如果解压工具未保留执行权限，先运行 chmod +x clannad-remake。
可使用 --wayland 或 --x11 参数选择窗口后端，例如 ./clannad-remake --wayland。

音频来源

优先读取程序同级或启动目录下 assets/audio/ 中已有的音频文件。
本地缺少对应文件时，可以指定自己的原版游戏安装根目录：

    ./clannad-remake --original-audio "/path/to/CLANNAD"

程序会递归识别音频位置，不需要调整原版的子目录结构。
当前支持官方中文版 NWA／OVK 资源；原版片头音轨解码需要 FFmpeg。
本地文件存在时不访问原版目录；缺少对应原版文件时会报告错误。
迁移期间，未指定原版且本地文件缺失时，仍可使用保留的内置音频。
如需只验证原版来源，加上 --force-original-audio；--check-original-audio
会自动启用强制原版模式并检查音频。资源选择窗口仍在设计，暂用参数指定。

应用菜单与任务栏图标（可选）

X11 窗口图标已内置在程序中。Wayland 桌面通过应用标识与桌面入口关联图标。
需要应用菜单入口或 Wayland 任务栏图标时，安装 Python 3，在解压目录运行：

    python3 tools/install_linux_desktop.py

工具将桌面入口和图标注册到当前用户的数据目录，无需管理员权限。
游戏目录移动后，重新运行此命令更新路径。桌面入口会直接启动这个目录中的游戏。
直接运行游戏和解压发布包均不会自动注册桌面入口。
