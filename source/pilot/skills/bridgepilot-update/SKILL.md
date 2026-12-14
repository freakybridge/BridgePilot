---
name: bridgepilot-update
description: 更新本机 BP 与 BF 用户级工具，逐仓升级下游并检查历史资产。指定项目仍维护一次本机环境，支持全程只读预览，不启用共享、不提交或发布。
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

3. 正常升级只从已核实的官方 origin 拉取 main，仅快进。固定 `HEAD = origin/main` 的完整提交，按 INSTALL 锁定构建 BP 维护工具。执行 `install --dry-run`，核实两个私有 Skill 和旧安装锁，按 `install --apply <fingerprint>` 应用变化，再执行 `install --check`。读取新版源码中的本 Skill，接续第 4 步，不重复更新自身。来源或安装失败停止依赖它的写入，不 reset、不 stash。
4. 从固定源码根读取 `source/forge/templates/maintenance/bridgeforge-codex/MAINTENANCE.md`，按 INSTALL.md 锁定构建 BF 一次。全批复用同一份 `.build/bridgeforge/cargo/release/install.exe` 和同批工具。构建失败停止。重新核实原选仓及批次指纹，优先执行下一节。
5. `--dry-run` 全程只读。跳过拉取、构建、应用和清理，只用现成本地输入依次运行 BP 的 `install --dry-run`、BF 用户级预览、各目标预览。不能联网、建锁、写缓存或报告文件。注明本地提交、未核实的远端和缺工具导致未检查的范围。

## BF 用户级环境（每批一次）

从旧版 Skill 自更新后，即使旧指令要求从下游阶段继续，也先执行本节。即使指定单仓、版本相同或所有下游均已安装，也不能跳过本节或放进逐仓循环。

6. 核对真实 `CODEX_HOME` 和当前用户，执行 `install.exe --user --dry-run`。按下节处理旧资产、预览指纹与备份。工具缺失自动补齐，已识别的旧版更新。报告个人偏好差异，不传 `--replace-preferences`，不编辑个人配置。
7. 正常升级有变化才执行 `install.exe --user --apply <fingerprint>`，随后执行 `install.exe --user --check`。核对同批构建来源、`bridgeforge/bin/sync_memory.exe` 实际 SHA-256 和 `tools.sha256`。仅对验证通过的已安装程序运行 `status`（Windows 使用管道等待退出），只报告是否启用。不得调用 enable、run、schedule，不迁移旧授权、上传、改远端或改计划任务。
8. 旧 Hook、进程、任务仍在使用时保留受影响项并报告。未验证的状态不作推断。个人环境受阻时，保留现场，仅继续不依赖该缺口的项目。

## 每个 BF 目标的历史资产处理

按专用源码根 INSTALL.md 的“历史资产处理”执行。核对实际调用方、旧会话和运行中任务，核实没有外部依赖后才带 `--references-reviewed` 重新预览。自动退役前检查来源及完整清单。保护原生 Memory、认证、插件、业务数据和自定义 Hook。不要调用普通 cleanup。

- 合并同一实际目标的重复提示。按编号列出目标、路径、原因、影响。待决定项只问“退役 / 保留”，可分组。未答和保留均不移除。已决定的同一项本批不重复询问，下次升级重新询问，不保存决定。
- 只将用户明确选择且安全可处理的文件按原相对路径逐个传 `--retire`。复核新预览与原 `evidence`、变更集合和配对关系，不一致时重新判断。应用沿用最后一次预览的完整参数与指纹，检查时去掉已消费的 `--retire`。保护项或调用冲突不能强删。保留项仍在 `.runtime/` 时说明日常清理可能移除。

## 逐项目升级

9. 每个项目执行前用 `targets`、原参数和 `--expect <batch_hash>` 复查。清单、选择或候选路径变化则停止批次。仅处理两次都为 `matched`、仓库及路径相同的项目。检查固定源码提交、目标 Git 根、推送端点及并发修改，读取该项目的 AGENTS、INSTALL 和本机现状。
10. 从 BP 源码根运行 `.build/bridgeforge/cargo/release/install.exe --project <目标根> --dry-run`，按上节检查。禁止对工厂运行下游升级。保护项目专区、私有 Skill、业务 Hook、业务改动、文档和原生 Memory。
11. 正常升级无缺口时，复查身份、来源和范围，以同一入口执行 `--apply <fingerprint>`。随后使用 `--check` 核对工具、备份、旧调用、项目原生发布依据和私有内容。不修改发布规则，不手工覆盖。
12. 单项失败保留现场，继续独立项目。分别汇报 BP、BF 用户级和逐仓的版本、安装变更、工具路径、校验、偏好差异、同步状态、自动与人工退役、保留及原因、未决、受阻、备份和恢复结果。旧入口仍写回或有未核实项时不能报告全部成功。升级不触发发布。
