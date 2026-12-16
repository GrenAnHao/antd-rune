# facade-feature-gating Specification

## Purpose

保留顶层门面包作为统一导入入口，并通过模块化 Cargo Feature 开关矩阵允许下游客户端按需裁剪组件分类、桌面扩展套件、原生系统宿主及全量图标集。

## Requirements

### Requirement: Umbrella facade preserves ergonomic prelude imports
顶层 `antd-rune` 门面包在默认特性集下 SHALL 重新导出核心主题、国际化、上下文原语及已启用组件域的公开符号，使下游应用继续通过统一的顶层或 `prelude` 路径导入组件。

#### Scenario: Existing workspace examples compile via top-level facade
- **WHEN** 示例应用在物理拆包完成后继续通过 `use antd_rune::prelude::*;` 构建界面
- **THEN** 所有标准组件、上下文、主题与语言包类型均可按原有导入路径正常解析与编译

### Requirement: Granular Cargo feature flags for domain and asset trimming
门面包与标准组件包 MUST 提供按功能域划分的可选编译特性（涵盖基础通用、布局、导航、数据录入、数据展示、反馈、桌面套件、高阶模板、原生宿主适配及扩展图标集），且任意合法特性子集均能独立通过编译。

#### Scenario: Building minimal client with default features disabled
- **WHEN** 下游小型桌面工具禁用默认特性并仅开启基础按钮、表单录入与桌面标题栏特性进行编译
- **THEN** 工程在不编译复杂数据展示、全量图标库与高阶模板的前提下零错误、零未使用导入警告构建成功
