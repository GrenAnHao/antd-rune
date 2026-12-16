# desktop-file-drop-picker Specification

## Purpose

提供面向桌面客户端本地文件系统的文件选择器、目录选择器、路径输入框与系统文件拖放区组件，通过桌面宿主接口产出真实本地路径并支持完整的多语言文案定制。

## Requirements

### Requirement: Host-backed local file, multi-file, and directory pickers
本地文件与目录选择组件 MUST 通过当前渲染上下文的桌面宿主接口发起单文件、多文件或目录选择请求（含扩展名过滤规则），直接向调用方或作用域状态交付本地路径集合，而非模拟 Web 远程 HTTP 上传请求。

#### Scenario: Picking directory into path input control
- **WHEN** 用户点击路径输入框右侧的浏览按钮并在宿主目录选择器中选定本地文件夹路径
- **THEN** 路径输入框立即填入并展示所选文件夹的规范化本地路径，同时触发路径变更回调

### Requirement: Native file drag-hover feedback and drop filtering
文件拖放区组件 SHALL 响应系统级外部文件拖入悬停与释放事件，在拖入悬停期间呈现高亮边框与引导态，并在释放时校验允许的扩展名或数量上限后交付路径列表与校验错误反馈。

#### Scenario: Dropping disallowed file extension onto filtered drop zone
- **WHEN** 用户将 `.exe` 文件拖放到仅允许 `.json` 与 `.yaml` 的文件拖放区并释放
- **THEN** 拖放区拒绝接纳该路径并通过当前语言包格式化的校验提示反馈不支持的文件类型

### Requirement: Localized picker buttons, placeholders, and drop hints
文件选择器、路径输入框与文件拖放区的所有默认按钮文字、占位符、拖拽引导语及错误提示 MUST 从当前渲染上下文的桌面语言包动态读取，同时允许调用方按实例显式覆盖。

#### Scenario: File drop zone switches copy between English and Chinese
- **WHEN** 未显式指定自定义文案的文件拖放区在上下文语言由 `en-US` 切换至 `zh-CN` 后重新渲染
- **THEN** 按钮与拖拽说明文字自动由英文默认文案切换为对应的简体中文浏览与拖拽提示文案
