---
name: bridgepilot-update
description: 用户要求升级下游骨架或进行骨架 update 时使用，包括当前项目、指定单仓、多仓和全量。正式升级同时维护个人环境并重新开启 Memory 共享。支持只读预览，不提交或发布。
user_invocable: true
argument: 可选 --dry-run，可重复 --project <项目名、绝对路径或完整仓库地址>
---

# 下游骨架升级

自然语言请求与显式调用走同一流程。“只升级某项目”只限制下游范围，不能跳过个人环境。仅当用户明确指定独立 BF、要求不更新个人环境或本轮不共享时，才按授权范围走独立 BF。BP 入口不可用时报告受阻，不自动改走 BF。

切换到专用检出前，先将“当前项目”解析为请求所在项目的真实 Git 绝对根。每个指定名称、绝对路径或无凭据地址传一个 `--project`，保留重复项。仅明确全量或显式调用本 Skill 且未指定目标时处理全部合格下游。空参数、未知参数、目标不明或无法核实当前根时停止，不扩大范围。仅主对话执行，咨询不写入。

## 个人环境

1. 继承用户明确的范围和限制，旧入口的默认步骤不作为用户限制。正式操作前说明会覆盖受管文件和用户级 AGENTS.md、清除已识别的旧安装副本、重新开启 Memory 并立即与既定 GitHub 私有仓库双向同步。只读预览从第 4 步开始。
2. 用户根取绝对路径 `CODEX_HOME`，未设置时取 `%USERPROFILE%\.codex`。只用其下的 `bridgeforge/source` 专用检出，拒绝链接、嵌套、冲突和其他开发仓。按官方 [INSTALL.md](https://github.com/freakybridge/BridgePilot/blob/main/INSTALL.md) “BP 批量维护”核实唯一官方来源和干净 main，缺失时重建，否则仅安全快进。只从该根执行，读取更新后的本地安装说明与 `source/pilot/skills/bridgepilot-update/SKILL.md`，按新规则接续，不重复已完成步骤。
3. 正式升级锁定构建整个工作区一次，成品统一在 `.build/bridgepilot/cargo/release/`。选仓前每批执行一次 `bridgepilot-maintenance.exe install --update`，更新私有 Skill、BF 用户工具及偏好，核实即时同步和每 15 分钟的任务。单仓、无变化、无下游及此前主动关闭都不跳过。只有退出码为零且 `ready=true` 才报告共享就绪。仅共享失败时单报原因并继续独立项目，其他安装失败停止依赖操作。按 INSTALL“旧版首次切换”处理旧检出，禁止手工强删。转第 5 步。
4. 自然语言预览同 `--dry-run`，全程只读。按第 2 步只核实本地专用根和来源，不联网、构建、创建目录或切换到旧检出。只用就绪程序预览 BP `install --dry-run`、BF `--user --replace-preferences --dry-run`、BP `source --dry-run` 和 `memory --dry-run`。缺失则报告未检查范围。

## 下游

5. 主对话每批调用一次 Codex `list_projects`，按专用根 INSTALL“原生项目发现”展开所有本机 Git 根和标签关联，将配对的 `--candidate`、`--label` 与原始选择传给 `bridgepilot-maintenance.exe targets`。列表不可用时停止选仓，不用旧名单、历史会话或磁盘扫描补充。不自动纳入新项目。歧义时由用户指定唯一实际根，再用原列表重新选仓。
6. 仅升级 `matched`。跳过工厂、未接入、身份异常和未匹配目标，首次接入另获授权。核实目标的 AGENTS、INSTALL、真实 Git 根、分支及实际推送端点，排除身份变化者。读同批 `source/forge/templates/maintenance/bridgeforge-codex/MAINTENANCE.md`，用同一个 `install.exe` 顺序处理合格根，每根重复传 `--project <根>`，正式操作加 `--update`，预览仅加 `--dry-run`。没有目标时不调用。迁移须另核对本机数据和读写链路。
7. 逐仓读回结果，依次执行上述 MAINTENANCE.md 的“项目文档核对”和“骨架版本收口”，含无变化和预览场景。分别报告安装、文档、产品版本前后值、变更说明及共享结果，缺口单列。区分列表为空、无匹配和无变化，失败不重做成功项。不得修改业务代码、停用保护、提交或发布。
