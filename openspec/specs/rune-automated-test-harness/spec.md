# rune-automated-test-harness Specification

## Purpose

提供统一、可复用的 Rune 原生自动化测试底座，将无头 `Runtime` 多帧交互与动效插值断言、多主题/多密度/多语言矩阵巡检、`WidgetStore` 内存防漏校验以及无 BOM `--script` JSON 回放与 DX12 GPU 胶片快照自动化整合为标准化验证管线。

## Requirements

### Requirement: Multi-frame human interaction and invariant assertion harness
自动化测试底座 MUST 封装无头 `rune::Runtime`、统一渲染上下文、作用域状态容器与桌面测试宿主，提供跨帧按住点击、带 `Escape` 取消的零漂移拖拽、跨越间隙的悬停移动及键盘输入模拟辅助，并内置无重复键名、无鼠标粘滞焦点及键盘焦点精确归还断言。

#### Scenario: Multi-frame pointer press and Escape drag rollback assertion
- **WHEN** 测试用例通过自动化测试底座对带搜索浮层的组件执行跨越 3 个渲染帧的指针按下-释放点击，或对拖拽控件拖动中途发送 `Escape`
- **THEN** 底座逐帧推进布局与事件分发，自动校验过程中无重复元素键名、点击后无粘滞鼠标焦点且拖拽值精确回滚至按下前快照

### Requirement: Automated motion curve, topology stability, and zero-FPS idle assertions
测试底座 MUST 提供动效过程采样断言器，自动在过渡时间窗内按固定帧步长采样元素的呈现几何与渲染实例，断言节点树深度恒定无幽灵残留、位移/尺寸单调收敛零弹簧过冲、动画结束后回落至 0-FPS 待机，以及 `theme.motion = false` 下零插值瞬切。

#### Scenario: Verifying sliding indicator mid-flight reversal and idle settle
- **WHEN** 测试用例驱动标签页或分段控制器在过渡中途反向切换并调用底座的动效收敛与待机断言
- **THEN** 断言器自动验证滑块坐标全程无超出起止边界的过冲，并在结算窗口后确认运行时不再请求持续重绘帧

### Requirement: Theme, desktop density, locale, and WidgetStore GC matrix runner
测试底座 SHALL 提供多维矩阵巡检执行器，支持对任意组件或业务场景自动遍历浅色/深色主题、标准/桌面高密度档位与中英文（`en-US` / `zh-CN`）语言包组合，并在动态卸载节点后自动断言 `WidgetStore` 帧纪元垃圾回收零残留。

#### Scenario: Matrix runner catches untranslated fallback and verifies GC reclamation
- **WHEN** 矩阵执行器对包含非受控浮层组件的视图依次运行 8 组主题×密度×语种组合并在卸载动态子视图后推进宽限帧
- **THEN** 每组配置均通过零溢出与目标语种文案校验，且卸载后 `WidgetStore` 活跃键计数自动回落至基线水平

### Requirement: Scripted DX12 GPU snapshot and motion filmstrip automation
测试工具链 MUST 提供无 BOM UTF-8 格式的 Rune `--script` 事件序列构造器与 DX12 `--snap` 单帧 / `--strip` 动效序列胶片批量捕获驱动，使 WGSL 着色器、线性 sRGB 渐变、双轴裁剪及亚像素抗锯齿回归能够通过自动化脚本复现校验。

#### Scenario: Automated script playback generates cropped DX12 motion filmstrip
- **WHEN** 自动化回归任务使用脚本构造器生成点击展开与悬停事件 JSON 并驱动目标可执行文件执行 `--strip` 序列帧捕获
- **THEN** 工具输出无 BOM 合法事件脚本并稳定产出指定帧率与裁剪区域的 GPU 实机渲染胶片图像且进程零错误退出
