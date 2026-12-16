# extension-authoring-contract Specification

## Purpose

向外部业务团队与第三方生态确立完整、无私有耦合的自定义组件扩展契约，确保第三方仅凭公开原语包即可编写具备主题派生、多语言国际化、非受控状态与焦点合规的原生组件。

## Requirements

### Requirement: Zero-internal-access custom widget authoring capability
公开的 `antd-tokens` 与 `antd-primitives` API MUST 足以支撑外部独立包在完全不访问任何 `pub(crate)` 内部符号的情况下，构建具备 4 变体外观、锚定浮层、作用域非受控状态、自定义 `CustomToken` 以及自定义 `CustomLocale` 多语言能力的业务组件。

#### Scenario: External integration crate builds localized themed custom widget
- **WHEN** 独立于核心包之外的黑盒集成测试包仅依赖 `antd-tokens` 与 `antd-primitives` 实现一个自定义业务选择器并切换明暗主题与中英文语言
- **THEN** 该自定义组件成功完成焦点边框切换、浮层挂载、非受控选中态保存，并自动同步派生深浅色自定义 Token 与中英文界面文案

### Requirement: Public Rune automated test harness feature and authoring guide
`antd-primitives` 包 MUST 通过可选 `testing` 编译特性向外部业务包与第三方组件作者公开 `RuneTestHarness`（含多帧交互驱动、动效零过冲/0-FPS 待机断言、多语言主题矩阵巡检与 `--script` 脚本构造器），且仓库 MUST 提供同步覆盖 `UiCtx`、`WidgetStore`、`CustomToken`、`CustomLocale` 与 Rune 自动化测试闭环的扩展开发文档。

#### Scenario: Documented custom widget example compiles as doc-test or test target
- **WHEN** 执行工作区测试套件（含文档代码示例或配套验收示例）
- **THEN** 扩展指南中演示的自定义组件及多语言扩展代码均与真实公开签名一致并通过编译测试
