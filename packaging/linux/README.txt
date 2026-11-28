CLANNAD 重制版 · Linux 便携版

完整解压发布包，保留目录结构。在解压目录运行：

    ./clannad-remake

如果解压工具未保留执行权限，先运行 chmod +x clannad-remake。
可使用 --wayland 或 --x11 参数选择窗口后端，例如 ./clannad-remake --wayland。

应用菜单与任务栏图标（可选）

X11 窗口图标已内置在程序中。Wayland 桌面通过应用标识与桌面入口关联图标。
需要应用菜单入口或 Wayland 任务栏图标时，安装 Python 3，在解压目录运行：

    python3 tools/install_linux_desktop.py

工具将桌面入口和图标注册到当前用户的数据目录，无需管理员权限。
游戏目录移动后，重新运行此命令更新路径。桌面入口会直接启动这个目录中的游戏。
直接运行游戏和解压发布包均不会自动注册桌面入口。
