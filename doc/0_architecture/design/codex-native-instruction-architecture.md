# Codex 指令与 Skill 来源

| 内容 | 维护源 | 生效位置 |
|---|---|---|
| 用户偏好 | [user-agents.md](../../../source/forge/installer/user-agents.md) | BP 升级将用户级 AGENTS.md 与模板对齐，不留副本。详见[个人环境](../../../INSTALL.md#bf-个人环境) |
| 公共规则 | [模板 AGENTS](../../../source/forge/templates/AGENTS.md) | 根 AGENTS 公共区 |
| 项目约束 | 业务项目维护的项目区、嵌套 AGENTS、Skill 与 Hook | 保留原位置和归属 |
| 公共工作流 | [skills](../../../source/forge/templates/skills/) | `.codex/skills/`，12 个用户入口 |
| 内部辅助 | [internal](../../../source/forge/templates/internal/) | `.codex/maintenance/bridgeforge-codex/skills/`，由调用方读取 |
| 批量维护 | [BP 私有工作流](../../../source/pilot/skills/) | 仅在明确安装 BP 的用户环境中提供 |

## 发现与调用

指令发现受启动位置和目录层级影响。改变操作路径时主动确认适用范围。项目地图由项目维护，目录索引不视作已加载。计划、项目搜索、分支对话和工作树使用 Codex 原生能力。计划与需求估算继续列出预计修改文件和代码行数。

`develop` 负责开发、必要的任务分发和调用内部 `sync-docs`。角色定义维护在 `templates/agents/`，不复制角色路由表。`confirm` 和计划流程按需读取 `change-estimate`。只有用户选择保留的 Skill 作为独立入口。实际可用性须在新会话中检查来源。

## 写入检查

[公共注册](../../../source/forge/templates/hooks.json)仅保留写前和写后两类事件。命令按 Git 根定位工具。按 [Codex Hook 说明](https://learn.chatgpt.com/docs/hooks)，Shell 可能统一上报为 Bash。程序结合命令及实际提供的 shell 字段选择语法。拒绝或反馈通过退出码 2 和标准错误返回。

写前检查可解析的直接编辑、补丁、常见 Shell 写入及敏感路径。未有对应源码的模块需要经批准的目录标记。写后对识别出的文本文件检查编码，不能撤销写入。任意第三方程序、未被平台通知的行为和业务职责不在自动判断范围。新会话还要核对项目受信任状态、Hook 加载及命令实际执行情况。

## 历史映射

旧规则拆分的背景见[退役记录](../../1_delivery/legacy-asset-migration-retirement/requirements_2026-10-24_retirement.md)。新改动以当前模板和项目规则为准。
