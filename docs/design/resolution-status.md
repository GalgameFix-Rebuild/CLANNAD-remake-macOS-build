# 尚待确定问题的处理账本

更新：2026-11-14。这里只按具体证据范围关闭问题，不把局部实验升级为全游戏保真完成。T表示静态/编译证据；H表示同一原EXE在隔离副本中的最小实验；N表示原版自然剧情路径。本轮已取得T和H，尚未建立完整N对照或重制实现验收。

## 已确定，可用于重制规格

| 问题 | 结论 | 证据与边界 |
|---|---|---|
| `key.clear/next`无法绑定 | 仅名称与profile0表的`__clear/__next`不同；form、code、签名一致。显式两名adapter有效覆盖228SS+11INC，原始失败树保留 | [编译兼容](compiler-compatibility.md)；不识别历史engine profile |
| 源码是否对应官方编译场景 | 实际native重编译228场景，规范化payload逐项与官方一致，Python/native模块交叉一致 | T；不是所有分支的运行证明 |
| BGM三个整数 | 每声道frame的首次start、exclusive end、loop restart；51曲范围及PCM重新解码核对通过 | [音频规格](audio-semantics.md)；H两组录音验证首次2/1.5秒、后续1秒回环 |
| TCC二进制与通道 | 完整10条RGB LUT、全部字节roundtrip、RGB上传和相关着色器顺序已恢复 | [调色规格](tone-curves.md)；GPU实际采样/舍入仍待像素对照 |
| 布尔表达式是否短路 | 已测赋值和if条件的`0 && f()`、`1 || f()`都执行右侧函数 | H，不能直接映射Rust短路运算 |
| 基本整数与switch | 已测除法向零截断、余数随被除数、算术右移、i32加法回绕，switch不贯穿 | H，未测极端除法/移位范围和全部运算符 |
| 普通/快速读档银行 | 原调用参数下，A–F/S/namae_local恢复槽位值；G/Z/M/namae_global保留读档前新值 | H，跨进程保存→重启→改值→读取；不外推历史/选项回退 |
| 对象100是否保存 | 默认USE/SAVE均1，实际配置000–100具保存资格；被测100与front/back坐标、TR均恢复 | T+普通/快速H；不等同child/动画/声音全部字段已测 |
| 属性getter是否显示当前动画值 | 普通getter返回已登记目标，current是独立字段；set后getter立即到终点而事件仍活动 | [属性规格](property-events.md)+H；不能误判为动画瞬跳 |
| 负TR与插值 | 普通赋值夹取0–255；事件命名start绕过该setter。set位置参为target/duration/delay/interpolation，0/1/2为线性/二次入/出，float64计算向零截断 | T；H确认普通clamp、目标getter与活动生命周期，尚非GPU像素验收 |
| `get_event_value`能否调用 | SSU通用表能编译code13，此引擎实际handler没有实现，实验出现intevent错误并无完成标记 | 预期拒绝反例，未把失败数据算通过 |
| MFADE/等待是否串行 | 活动BGM的stop(1000)立即返回，后接wait(1000)总计约1000ms | H；音量曲线、停止尾部仍独立测量 |
| `_system_loadload`错名 | 非空配置目标缺失时走错误分支，没有纠错或内置fallback；正式暂停菜单直接调用存在的模块 | [系统路由](system-routes.md)；H确认native save/load分别进入指定配置标签 |
| 重复配置与空hook | 顺序处理，匹配字段后写覆盖；单字符串路由项只改name、保留已有label；空LOAD_AFTER_CALL不猜文件名 | T，保留原赋值顺序与字段粒度 |
| 初始化/按钮监视模板 | 全量展开调用未接入相关模板；部分原循环为空或丢弃返回值，不能当正式已启用系统 | T，按静态搜索范围记录，不擅自修复后冒充原行为 |

## 原引擎实验及可重复检查

所有H实验使用复制的官方EXE、独立Wine前缀、独立Profile与savedata、专用Xvfb；bwrap将原目录及其他用户目录挂为只读。原EXE/SceneZH.pck/GameexeZH.dat运行前后哈希一致。实验资源链接只读，未导入用户存档；没有向Lutris写入条目。

标量/对象实验由原引擎写入自己的global.sav，工具验证完成标志和具体银行结果。跨进程实验保存前后分别封存输入与原始global.sav。音频实验使用独立null sink，保留原始录音并核对分析前后哈希。

| 产物 | 作用 |
|---|---|
| `reference/model/native-probes.json` | VM、普通/快速存读档、路由、属性与异步等待的有限范围观察账本 |
| `reference/model/audio-runtime-verification.json` | 两组录音、模板/跨接点/连续声道窗及未接受的停止尾部 |
| `reference/verification/harness-v1/runs/` | 每次输入、配置/PCK、manifest、原始状态、结果及失败截图 |
| `reference/verification/compiler-compat/report.json` | profile矩阵、两名adapter、228场景对应结果及工具身份 |

```bash
.build-deps/media-venv/bin/python tools/verify_native_probes.py
python3 tools/verify_audio_probe.py --self-test
.build-deps/media-venv/bin/python tools/resolve_compiler_compat.py --self-test
.build-deps/media-venv/bin/python -m unittest discover -s tools -p 'test_parse_tcc.py'
```

新运行必须使用新名字，保留旧结果；例如：

```bash
.build-deps/media-venv/bin/python tools/probe_original.py vm-new tools/probes/vm.ss
.build-deps/media-venv/bin/python tools/probe_banks.py manual-new
.build-deps/media-venv/bin/python tools/probe_banks.py quick-new --quick
```

已有Wine runner和bwrap等是开发工具；原EXE与这些参考资料不会成为重制运行包的依赖。重制原型尚未实现上述全部规格，不能把分析结论当作已经迁移。

## 仍需取得证据

以下继续阻止相应范围的保真完成；不合并成一个模糊的剩余百分比。

1. 点击、长按、既读/未读快进、全局skip、R/PAGE及CC异步文字的优先级；菜单/失焦对normal和real任务的影响。
2. 非普通交叉淡化的wipe算法、前后缓冲提交、排序/父子变换、裁剪、加算与TCC的GPU像素边界。
3. 存档对调用栈、child、活动GAN/属性任务、计时器及声音位置的完整内容；历史/选项回退与CG/既读触发规则。
4. 自然EOF、oneshot、seek、暂停恢复、配音duck和停止尾处理；两组短循环不能替代这些验证。
5. 天气/粒子视觉归因、特殊演出及多消息/称呼的自然剧情对照；14个缺失字面名和166个动态资源表达式仍须按调用状态解析。
6. 新16:9资源的逐类适配与重制运行时回放验收。原引擎profile/历史编译器身份仍unknown，现有同码adapter不把这一未知伪装成已识别版本。

44个大用例继续拆成variant验收：本页的已确定子项进入规格；其余保留 [验证计划](verification-plan.md) 的待执行条件。`full_faithfulness_ready`仍为false。
