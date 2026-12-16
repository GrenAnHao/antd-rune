# component-i18n-locale Specification

## Purpose

提供覆盖全量内置组件与外部扩展组件的国际化（i18n）语言包体系，支持在渲染构建期惰性解析多语言默认文案、日历/星期格式与动态计数模板，彻底消除硬编码单一语种界面文本。

## Requirements

### Requirement: Built-in and custom locale packs with calendar and template rules
组件库 MUST 内置完整的英文（`en-US`）与简体中文（`zh-CN`）标准语言包并允许调用方构造自定义语言包，覆盖全部内置组件的默认按钮文案、占位符、空状态提示、无障碍读屏标签、日历星期/月份名称与周起始日，以及分页/穿梭框等动态计数格式化模板。

#### Scenario: Switching global locale between English and Simplified Chinese
- **WHEN** 应用通过全局配置或根渲染上下文将语言包从 `en-US` 切换为 `zh-CN`
- **THEN** 未显式覆盖文案的选择器、对话框、气泡确认框、空状态、分页器、穿梭框、漫游引导与排版复制提示在同一帧内全部切换为简体中文标准文案

#### Scenario: DatePicker and Calendar adapt weekday headers and first day of week
- **WHEN** 日期选择器或日历组件在 `zh-CN` 语言包下打开月份面板
- **THEN** 面板顶部按简体中文习惯格式化年月顺序、以周一作为首列并渲染中文星期简称以及 `"今天"` / `"此刻"` / `"确定"` 快捷动作文案

### Requirement: Lazy build-time locale resolution with explicit prop precedence
所有含默认界面文本的组件 MUST 在渲染构建期（`.build(&UiCtx)`）而非结构体初始化期（`::new()`）从当前上下文语言包惰性读取默认文案；当调用方通过组件构建器方法显式传入自定义文案时，显式值 MUST 优先于上下文语言包默认值。

#### Scenario: Omitted placeholder resolves lazily while explicit placeholder overrides locale
- **WHEN** 同一 `zh-CN` 上下文内同时渲染一个未调用 `.placeholder(...)` 的选择器与一个显式调用 `.placeholder("Select cluster")` 的选择器
- **THEN** 第一个选择器渲染语言包默认中文占位符 `"请选择"`，第二个选择器保留显式指定的 `"Select cluster"`

### Requirement: Scoped subtree locale override including emitted overlays
渲染上下文 SHALL 支持在局部子树开启独立的语言包作用域（`with_locale`），使该子树内部组件及其投递到根浮层容器的弹出面板均继承该局部语言包。

#### Scenario: English preview card inside a Chinese documentation page
- **WHEN** 主界面处于 `zh-CN` 语言环境，而某个局部预览容器开启 `en-US` 子上下文并在其中展开气泡确认框或日期选择面板
- **THEN** 该预览容器内的触发器与弹出的浮层面板按钮均按 `en-US` 渲染，主界面其余区域保持 `zh-CN`

### Requirement: Type-safe extensible locale registry for desktop and custom widgets
国际化引擎 SHALL 提供基于类型标识的开放式自定义语言包扩展协议（`CustomLocale` / `LocaleExtensions`），使桌面专属组件与第三方业务组件能够按当前语言标签自动派生或注册多语言文案包，无需修改核心基础语言包结构体定义。

#### Scenario: Custom domain widget resolves localized copy from active language tag
- **WHEN** 外部扩展组件实现 `CustomLocale` 接口并在根上下文语言从 `en-US` 切换至 `zh-CN` 时读取其扩展语言包
- **THEN** 国际化引擎自动按当前活跃语言标签派生并返回对应的中文扩展文案结构体实例
