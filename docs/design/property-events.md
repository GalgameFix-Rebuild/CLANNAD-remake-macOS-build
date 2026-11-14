# 原版属性值与事件轨道（H / native evidence）

本版引擎把**普通属性目标值**和**轨道当前值**分开保存。`tr_eve.set(255,1000,0,0)` 后普通 `.tr` 立刻读到255，不能据此判断画面瞬间变成不透明。原生插值和渲染取值走另一字段。

本页依据官方 `SiglusEngine_Steam.exe` 的只读反汇编，SHA-256 为 `116a1b6ab5902bb6dc49e25086b1ef6f07d941dbb090b497fb7a158e997dea2d`。原始代码窗口、反汇编及四项 jump-table 实值校验在 `reference/model/property-events-native.json`。本分析未执行原引擎；H 原生实验结果由主线程单独总账管理。

## 普通属性读写

对象属性 dispatch 表位于 VA `0x556B20`，表项由属性编号直接索引。

| 属性 | 编号 | 分派入口 | 普通目标值字段 | 轨道当前值字段 |
|---|---:|---|---|---|
| x | 3 | `0x55439D` | object `+0x3A0` | object `+0x3B4` |
| tr | 27 | `0x554AEC` | object `+0x79C` | object `+0x7B0` |
| x_eve | 51 | `0x554EE3` | 同 x | 同 x |
| tr_eve | 72 | `0x55523D` | 同 tr | 同 tr |

普通 `.tr` getter 在 `0x554AF0` 直接读 `object+0x79C`。普通赋值调用 `0x5537A0`：有符号负数写0，超过255写255，其他值原样写入。因此 `tr=-250` 再读 `.tr` 得0，与主线程 v1 观测一致。

这个 setter 只写普通值字段，没有取消轨道或重置轨道状态的代码。不能据此把“普通赋值”和“结束事件”合并为同一操作。普通 x getter/setter 则直接读写 `object+0x3A0`，没有上述0–255 clamp。

## set 的精确参数次序

该引擎的 shared intevent handler 位于 `0x557E50`。本次确认的签名为：

```text
set(target, duration, delay, interpolation, start=可选有符号整数)
```

| 位置（从0计） | 含义 | 原生 VM 参数记录偏移 | 事件字段 |
|---|---|---|---|
| 0 | target | `+0x008` | `+0x1C`，并立即写普通值 `+0x04` |
| 1 | duration | `+0x16C` | `+0x0C` |
| 2 | delay | `+0x2D0` | `+0x10` |
| 3 | interpolation | `+0x434` | `+0x24` |

证据为 `0x557EC6–0x557F08`。这是实际位置到字段的映射，不沿用旧包装层可能混淆次序的变量名。duration/delay 与 elapsed 使用相同 tick 单位；原脚本的普通时间参数按毫秒尺度使用。完整时钟缩放、暂停与 skip 策略不在本次结论中。

`set_real` 在 `0x557F10–0x557F7B` 使用相同数据布局，将时钟选择字段从0改为1。

## 44 字节事件记录

TR 轨道基址为 `object+0x798`；x 为 `object+0x39C`。

| 相对偏移 | 含义 |
|---|---|
| `+0x00` | 保留的默认/重置值；用途未完整追踪 |
| `+0x04` | 普通属性值及当前已登记目标 |
| `+0x08` | elapsed |
| `+0x0C` | duration |
| `+0x10` | delay |
| `+0x14` | start 快照 |
| `+0x18` | 计算后的 current |
| `+0x1C` | 事件 endpoint |
| `+0x20` | mode：-1非活动，0单次，1循环，2往返 |
| `+0x24` | interpolation：0线性，1二次入，2二次出 |
| `+0x28` | 时钟选择：0为 set 路径，1为 set_real 路径 |

`set` 初始化的次序如下：

1. 若有命名参数 `start`（命名键0），在 `0x557EB0–0x557EB8` 将其有符号值直接写入 `+4`。
2. 将 `+4` 复制到 `start(+0x14)` 与 `current(+0x18)`。
3. 设置 duration、delay、interpolation，elapsed=0，mode=0，clock=0。
4. 将位置参数 target 写入 endpoint `+0x1C`，并立即写入普通值 `+4`。

因此默认 start 来自**先前普通目标值**，并未读取先前轨道 current。若已有轨道正在播放，默认重定向也不能自动假设从画面当前值平滑衔接。

**命名 `start=-250` 不经过 TR setter 的 clamp。** 它保留负的 start/current；事件 target 写入也未调用普通 TR setter。普通 `.tr=-250` 被截到0，与事件轨道可存负 start 是两个不同入口。当前 TR 存储并非所有情况下都保证0–255。

## tick、插值及渲染

`0x5EB7D3–0x5EB7ED` 在活动轨道上按时钟选择，将两种 delta 中的一种累加到 elapsed。

`0x5EC1CA–0x5EC1DF` 每轮先做 `current=普通目标值`，若 mode 不是-1，再调用 `0x5C1B40`：

- 令 `t=elapsed-delay`；单次轨道在 `t>=duration` 时设 mode=-1并返回，此时 current 已由外层初始化为普通目标值。
- 尚未到起始时刻（`t<=0`，且未触发结束条件）时，current=start。
- 内部区间令 `u=t/duration`，计算 `start+(endpoint-start)*f(u)`。
- interpolation 0：`f(u)=u`；1：`f(u)=u²`；2：`f(u)=1-(1-u)²`。
- `0x5C1BB6–0x5C1C64` 使用 float64 运算，随后 `cvttsd2si` 向零截断到有符号整数；不是统一向下取整。极端整数溢出、其他 interpolation 编号不在本规格覆盖内。

`check` 的入口 `0x5580FA–0x558103` 只返回 `mode!=-1`，是活动查询，不是取 current。

渲染准备阶段 `0x5EEA91–0x5EEA97` 将 TR current（`object+0x7B0`）复制到渲染字段 `+0x1348`。普通 getter 读取 `+0x79C`。二者确实是不同路径，不能用普通 getter 的恒定目标值推断插值是否在运行。

## get_event_value 的版本兼容反例

已装 siglus_ssu 通用 const 表宣告 `intevent.get_event_value` 编号13。但此官方引擎的 `0x557E50` handler 实现了0/7、1/8、2/9、3、4、10、5分支后，直接进入 `0x55810A` 的 unknown intevent command 错误；没有编号13分支。

主线程 v2 实验在**首次** `get_event_value` 处超时，失败画面为 unknown 命令（intevent）模态框，没有完整完成 marker。这与静态分派一致。该失败运行的部分输出不能作为成功的轨道数值观测，也不能把“元数据能编译”当作“此引擎已实现”。本版本不应发明调用13来读 current。

主线程 v1 已报告：普通 `tr=-250` 后读0；事件 set 后普通 tr/x 一直读目标255/100。这些结果验证的是 clamp 和目标 getter，与 current 的独立插值路径相容。current 的运行时数值/像素采样、负 TR 的最终可见边界、tick 边界顺序、重叠事件及完整时钟策略仍需单独验证，未由本页宣称完成。
