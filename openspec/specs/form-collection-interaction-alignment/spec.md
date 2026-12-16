# form-collection-interaction-alignment Specification

## Purpose

对齐表单域校验联动、树形控件、数据表格、列表与穿梭框的官方交互状态机、节点展开/校验提示过渡动效，并在结构定型后绑定富内容插槽与部位定制钩子。

## Requirements

### Requirement: Form field validation cascade and animated feedback alerts
表单项容器 MUST 通过局部上下文自动将自身的校验状态（错误、警告、校验中）与禁用态传递给内嵌表单控件而无需重复在子控件上声明，且校验错误/帮助文本出现与消失时 SHALL 采用平滑过渡而不引发表单整体剧烈跳动。

#### Scenario: FormItem error status cascades automatically to child Input or Select
- **WHEN** 表单项容器被设为错误状态并附带校验提示文本，而其内部包裹的输入框或选择器未单独设置状态属性
- **THEN** 内嵌输入框或选择器自动渲染错误红框与焦点高亮色，且底部校验文本以无障碍告警语义平滑过渡呈现

### Requirement: Dynamic FormList, field dependencies, and scroll-to-error validation
表单引擎 MUST 支持动态增删与拖拽重排字段列表（`FormList`）、字段间依赖重校验、非阻塞仅警告校验（`warning_only`）、按变更或失焦配置校验触发时机，以及提交校验失败时平滑滚动定位至首个错误字段。

#### Scenario: Submitting invalid long form glides viewport to first error item
- **WHEN** 包含长滚动表单的视图触发提交校验且顶部视野外的某个必填项校验失败
- **THEN** 表单自动平滑滚动使首个错误表单项进入可视区域并将焦点引导至对应控件

### Requirement: Full official Table, Tree, List, Transfer, and Upload capabilities
数据表格 MUST 支持多列优先级排序、列表/树形/自定义筛选浮层、可展开详情行与树形层级行、吸顶表头与左右固定列、单元格行列合并（`colSpan`/`rowSpan`）、行与列拖拽排序及虚拟滚动；树形控件 MUST 支持节点拖拽重排放置指示线、搜索过滤高亮与自动展开祖先、虚拟滚动定位及异步加载子节点；列表与穿梭框 SHALL 支持栅格卡片、拖拽排序、无限加载以及表格穿梭/树穿梭组合模式。

#### Scenario: Dragging Tree node displays drop indicator and reorders hierarchy
- **WHEN** 用户在开启可拖拽的树形控件中按住某节点拖动至另一节点上方边缘或内部区域并释放（或中途按 `Escape`）
- **THEN** 拖动过程实时渲染精确的插入位置指示线（按 `Escape` 则取消回滚），释放后触发树结构重排回调

#### Scenario: Keyboard arrow traversal expands and collapses Tree branches
- **WHEN** 用户在聚焦的树形控件中按 `ArrowRight` 展开折叠父节点、再按 `ArrowRight` 进入首个子节点并按 `Space` 切换勾选
- **THEN** 子树平滑展开，父节点与祖先节点的全选/半选状态按树级联规则实时准确更新

### Requirement: Post-stabilization slot and part hooks on collection and form widgets
在树形控件、数据表格、列表、穿梭框与表单项的交互拓扑定型后，组件 MUST 暴露树节点、表格头尾/空状态、列表项与穿梭项的 `Slot` 渲染器及关键部位 `Part` 修饰钩子。

#### Scenario: Interactive inline controls inside custom Tree node slot
- **WHEN** 调用方通过树节点自定义插槽嵌入行内重命名输入框或操作菜单触发器
- **THEN** 树节点的展开箭头、缩进引导线与键盘游标导航保持正常，且插槽内嵌浮层可通过统一上下文正常弹出
