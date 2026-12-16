# layered-workspace-crates Specification

## Purpose

建立单向无环的五层 Cargo Workspace 物理包边界，将设计 Token 与国际化核心、交互原语与上下文底座、通用组件、桌面原生套件及业务高阶模板彻底解耦，从编译期防止逆向层间依赖。

## Requirements

### Requirement: Acyclic five-layer Cargo crate hierarchy
工作区 MUST 按 `antd-tokens -> antd-primitives -> {antd-widgets, antd-desktop} -> antd-pro-kit` 的单向无环图组织物理子包，底层 Token/国际化包与原语包不得反向依赖任何具体通用组件或桌面业务组件。

#### Scenario: Compiling primitives and tokens independently of widget suites
- **WHEN** 下游工程仅依赖 `antd-tokens` 与 `antd-primitives` 执行独立构建
- **THEN** 编译过程在不拉取、不编译 71 个标准组件与桌面套件源码的情况下零警告成功完成

### Requirement: Cross-crate locale and theme propagation without circular coupling
基础 Token 包 MUST 承载核心主题与国际化语言包扩展协议，使标准组件包、桌面原生包与高阶业务模板包各自声明的多语言包与自定义 Token 能够通过同一渲染上下文无缝联动切换。

#### Scenario: Single locale switch propagates across all workspace crates
- **WHEN** 同时挂载了标准组件、桌面原生组件与高阶业务模板的应用将根上下文语言切换为 `zh-CN` 或 `en-US`
- **THEN** 来自三个不同物理子包的所有组件在同一帧内同步切换为目标语种文案，不存在任何跨包硬编码漏翻

### Requirement: Uniform workspace safety and file-size invariants across crates
拆包后的所有物理子包 MUST 继承工作区统一的零 `unsafe` 代码约束、`unused_must_use = "deny"` 严格检查以及每个 `.rs` 源文件小于 800 行的代码体积红线。

#### Scenario: Running workspace lint and line-count verification
- **WHEN** 在根目录对全工作区所有子包及测试目标执行静态检查与文件行数扫描
- **THEN** 全部子包保持 0 编译警告、0 `unsafe` 块且任意 `.rs` 源文件均低于 800 行
