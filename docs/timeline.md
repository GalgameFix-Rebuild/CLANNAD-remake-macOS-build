# 玩家剧情时间线

目标是在游戏内用树状路线展示场景与选择，让玩家查看走过的分支、定位当前进度，并从某次访问的位置继续或改选另一条路线。

```mermaid
flowchart TD
    A["第四节课前"] --> B{"翘课 / 上课"}
    B -->|翘课| C["图书室·琴美"]
    B -->|上课| D["教室"]
    C --> E["午休"]
    D --> F["午休"]
```

这是展示方式的示意。同一剧情节点可以在不同路径下出现；共享场景可列出多个适用日期，实际日期以访问快照为准。界面按实际访问记录展开，跳转通过该次访问的状态快照恢复。

| 资料 | 保存内容 |
|---|---|
| `assets/story/timeline-scenes.json` | 人工维护场景编号、名称、日期及原台词锚点 |
| `assets/story/timeline.json` | 自动生成场景段落、选择、选项和连接；入口引用现有剧情节点 |
| 后续玩家记录 | 每次访问的 `node_id`、`parent_visit`、选择的 `option_id` 和 `snapshot_ref`；累计已读与解锁状态 |

节点和选项使用稳定编号。完整台词、条件判断、演出和变量恢复由现有剧本与存档系统负责。角色标签用于导航筛选，不表示已经进入该角色的结局线。

修改场景名称或新增剧情后，同步生成数据：

```bash
python3 tools/compile_chapters.py
python3 tools/export_timeline.py --check
```

需要查看当前完整连接时，按需生成一份临时图：

```bash
python3 tools/export_timeline.py --mermaid artifacts/timeline/preview.mmd
```

当前完成节点资料层；游戏内树状界面及玩家访问、快照记录在此基础上接入。开发检查与正常游玩分别记账。
