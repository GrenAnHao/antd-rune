# theme-density-extensions Specification

## Purpose

在保留 Ant Design 三层色彩与 Token 数学模型的基础上，扩展面向专业桌面客户端的多级高密度布局档位、等宽数字排版能力，以及允许外部扩展包注册并自动派生的开放式自定义 Token 机制。

## Requirements

### Requirement: Multi-tier desktop density profiles
主题配置引擎 SHALL 支持除标准 Web 密度与紧凑密度之外的原生桌面高密度档位，按比例联动收敛控件基准高度、内边距、外边距、表格行高与树/菜单项间距。

#### Scenario: Resolving IDE-dense desktop profile
- **WHEN** 应用通过全局配置启用桌面高密度档位（如 `IdeDense`）解析主题
- **THEN** 解析后的基准控件高度收敛至 `24px~26px` 区间，各级内外边距与列表行高同步按桌面紧凑网格收缩，同时保持圆角与字阶视觉平衡

#### Scenario: Composing dark mode with desktop density
- **WHEN** 应用同时组合深色算法与桌面高密度档位解析主题
- **THEN** 主题同时应用深色语义表面色板派生与桌面高密度尺寸度量，两者互不覆盖

### Requirement: Tabular numeral typography support
主题系统 MUST 提供等宽数字（Tabular Numerals）排版样式辅助方法，供数据表格、统计数值、滑块读数与高频刷新的桌面状态栏复用，防止数值变化引发水平排版抖动。

#### Scenario: Rendering changing telemetry numbers without width jitter
- **WHEN** 统计控件或数据单元格使用主题提供的等宽数字字体样式渲染具有相同位数的不同数字（如 `"111.1"` 与 `"888.8"`）
- **THEN** 文本排版保持恒定的数字字符步进宽度，相邻列或后缀单位不发生水平位移

### Requirement: Type-safe extensible custom token registry
主题配置与解析后的主题对象 SHALL 提供基于类型标识的开放式自定义 Token 扩展容器，使外部业务包或扩展组件能够注册自定义 Token 派生器并在明暗、主色或密度变更时自动同步派生。

#### Scenario: Custom domain widget derives tokens from active seed and dark mode
- **WHEN** 外部扩展模块注册自定义面板 Token 派生器并分别在浅色蓝主色与深色紫主色配置下解析主题
- **THEN** 调用方从各自解析后的主题对象按类型读取该自定义 Token 时，分别获得与当前明暗表面及主色色板一致的派生结果

#### Scenario: Accessing unregistered custom token falls back deterministically
- **WHEN** 自定义组件从尚未显式预注册该扩展类型的主题对象请求读取其扩展 Token
- **THEN** 主题系统使用该扩展类型的默认派生实现即时计算返回安全默认值，不触发运行时恐慌
