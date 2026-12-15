---
name: summary
description: 将当前对话的有效经验写入项目文档；accept 同时记录验收与相关 TODO，并清理验收范围内的全部测试代码，switch 同时保存接续信息。三模式复用同一整理、落盘和检查流程。
user_invocable: true
argument: 无参数、accept 或 switch
---

# summary — 经验、验收与交接

按[共用流程](references/ordinary-mode.md)执行一次。无参数只写新增经验。精确参数 `accept` 表示用户确认本次交付，合并[验收与清理](references/acceptance-mode.md)。`switch` 合并[接续信息](references/switch-mode.md)。其他参数（含“同意验收”）只说明用法。只读请求只预览。

除验收通过后清理相关测试外，只写获准的记录。普通总结和交接不结算 TODO。不得改业务代码、规则、AGENTS、Hook、配置或 Memory，不自动归档、开发、构建、测试或同步 Git。

同轮另有 `git-sync` 或发布授权时，合并独立读取，先完成本阶段写入，再按 Git 流程核实最终差异。一次汇报，分清验收与发布结果。

$ARGUMENTS
