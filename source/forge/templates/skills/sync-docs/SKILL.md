---
name: sync-docs
description: 根据 Git 变更同步既有设计文档，或只读预览受影响文档；用户调用 /sync-docs、$sync-docs 或要求文档与实现一致时使用。
user_invocable: true
argument: 可选的改动重点或额外上下文
---

# sync-docs — 同步设计文档

## 定位与边界

依据真实 diff 定位或更新既有设计文档。Map 只作线索，必须核对原文件；预览不授权写入，已授权同步才更新。

## 输入

- `git diff --stat HEAD`、`git status` 与必要的具体 diff。
- BridgeForge 自动生成的 `.runtime/bridgeforge-codex/sync-docs.map.md`（可用时；禁止加入 Git）。
- `$ARGUMENTS`：用户指定的重点。

## 核心流程

沿用整包预算，新报或调整时按 `confirm` 的适用口径处理。

1. 只读、审计或预览时跳过 Map 刷新，禁止写盘或清除脏标记。已授权同步时用项目 AGENTS 或 INSTALL 指定的 Hook 执行 `project-map ensure-current`（默认 `.deps/bridgeforge/bin/bridgeforge-hook.exe`，非 Windows 去掉 `.exe`），成功无输出；入口不可用则直接搜索文档。
2. 读取 Git 状态与 diff，确定本轮实际修改文件和行为变化。
3. 默认由主对话定位变更对应的既有文档，复用已核实的定位结果；确有可独立处理的定位任务且授权、预算允许时，再分派给 `light-explorer`：
   - 命中映射时，按表定位设计文档。
   - Map 缺失、过时或未命中时，按路径和变更查找既有文档。
4. 主 agent 核对原文与 diff；预览交付拟修改位置和原因即止。已授权同步只修改实质变化对应的对象、字段、接口、行为和设计决策。
5. 执行后复核文档与 diff 一致，保留无关内容。

## 输出与收据

- 区分拟修改与已更新文档，列出对应代码变化；禁止把预览说成已同步。
- 列出未找到目标文档的源码路径。
- Map 未命中时说明本次使用了文档搜索 fallback，不向用户提出 Map 维护动作。

## 停止条件

- 找不到对应既有文档时，报告源码路径并停止该项，不自行新建设计文档。
- 无法从代码证实行为或设计决策时，标为未验证，不写入文档。

## 禁止事项

- 禁止添加代码中不存在的行为、接口或结论。
- 禁止改动与本轮 diff 无关的文档内容。
- 禁止因零散、无规律的变更提醒建立映射。
- 禁止要求用户创建、填写或修复自动生成的 Map。

$ARGUMENTS
