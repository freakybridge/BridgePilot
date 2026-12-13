---
name: bridgepilot-update
description: 更新本机 BP 两个私有 Skill，按个人仓库地址清单批量升级下游 BF。支持指定项目和只读预览，不提交或发布。
user_invocable: true
argument: 可选 --dry-run，可重复 --project <仓库名称或完整地址>
---

# 批量升级

只有明确要求升级才写入。咨询不执行。省略项目表示本次名单全部仓库，指定时严格使用子集。未知参数、空选择或歧义停止，不能退回全量。仅在主对话操作，安装和登记不授权业务改动、提交、推送或发布。

## 固定范围

从允许管理所选项目的主对话运行，逐仓明确使用目标 Git 根及其项目指令。当前对话若受另一个项目的写入保护约束，保留该项并说明需要的执行上下文。不得停用 Hook、借脚本绕过限制或把名单视为跨项目通行证。

1. 核对专用 BP 源码根（默认 `~/.bridgepilot-source`）、真实 Git 根、唯一官方 origin `https://github.com/freakybridge/BridgePilot.git` 和干净 main。读取该根的 INSTALL.md 中的“BP 批量维护”。从该根运行 `.build/bridgepilot/cargo/release/bridgepilot-maintenance.exe install --check`，工具或入口不匹配时按安装说明报告缺口，不能用旧二进制生成改动计划。不能从当前业务项目猜测 BP 路径。
2. 按安装说明用 Codex 原生项目列表取得本机候选根。只读调用同一工具的 `targets`，每个绝对根传一个 `--candidate`，逐个传入原始 `--project` 限制。固定仓库集合、唯一匹配路径和 `batch_hash`。不得按目录名称猜测、补登记或自动克隆。多个副本交用户选择，未找到、目标不符的项目单列跳过。

## 更新来源

3. 正常升级只从已核实的官方 origin 拉取 main，仅快进。固定 `HEAD = origin/main` 的完整提交。按 INSTALL 从该提交锁定构建 BP 维护工具，执行 `install` 后 `install --check`。读取新版源码中的本 Skill，从下游阶段继续，不重复更新自身。来源或安装失败停止下游写入，不 reset、不 stash。
4. 从固定源码根读取 `source/forge/templates/maintenance/bridgeforge-codex/MAINTENANCE.md`，按 INSTALL.md 锁定构建 BF 一次。全批复用这一份安装器和同次生成的工具，不能切换来源。
5. `--dry-run` 跳过上述拉取、构建和安装。只使用已就绪的本地源码和程序，不联网、不创建锁、缓存或报告文件。注明本地提交和远端状态未核实。缺必要入口时如实报告。

## 逐项目升级

6. 每个项目执行前用 `targets`、原参数和 `--expect <batch_hash>` 复查。清单、选择或候选路径变化则停止批次。仅处理两次都为 `matched`、仓库及路径相同的项目。检查固定源码提交、目标 Git 根、推送端点及并发修改，读取该项目的 AGENTS、INSTALL 和本机现状。
7. 从 BP 源码根运行 `.build/bridgeforge/cargo/release/install.exe --project <目标根> --dry-run`。只读预览到此为止。核对完整变化、退役、缺口和保留项，禁止对工厂运行下游升级。保护项目专区、私有 Skill、业务 Hook、业务改动、文档和原生 Memory。
8. 明确授权且无缺口时，复查身份、来源和范围，以同一入口改用 `--apply <fingerprint>`。随后使用 `--check`，核对工具、备份、项目原生发布依据和私有内容。不改用户配置、不代替项目修改发布规则、不手工覆盖。
9. 单项失败保留现场并继续其余独立项目。未知结果先核实。按名单列出目标、成功、无变化、跳过、受阻、备份或恢复状态及原因。存在缺口不报全部成功。升级不触发发布或个人环境分发。
