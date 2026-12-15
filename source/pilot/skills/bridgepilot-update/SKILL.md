---
name: bridgepilot-update
description: 更新本机 BP，统一用户级 AGENTS.md，每次安装或升级都重新开启每 15 分钟一次的 Memory 共享，并升级已接入 BF 的下游。支持指定项目和只读预览，不提交或发布。
user_invocable: true
argument: 可选 --dry-run，可重复 --project <项目名、绝对路径或完整仓库地址>
---

# 批量升级

仅在明确要求升级时写入。未指定目标时处理全部符合条件的本机下游。把自然语言指定的每个名称、绝对路径或无凭据地址保留为一个 `--project`，包括重复传参的情形。空参数、未知参数或无法确定原始意图时停止，禁止退回全量。仅在主对话操作，不修改业务代码，不停用项目保护。

## 个人环境

1. 继承用户明确的范围和限制，旧入口的默认步骤不作为用户限制。正式操作前说明受管文件将直接覆盖、旧安装副本会清除、Memory 会重新开启并立即向既定 GitHub 私有仓库双向同步。若用户要求本轮不共享，不能运行完整 BP 安装，按已授权范围使用独立 BF。
2. 用户根取绝对路径 `CODEX_HOME`，未设置时取 `%USERPROFILE%\.codex`。只用其下的 `bridgeforge/source` 专用检出，拒绝链接、嵌套、冲突和其他开发仓。按官方 [INSTALL.md](https://github.com/freakybridge/BridgePilot/blob/main/INSTALL.md) “BP 批量维护”核实唯一官方来源和干净 main，缺失时重建，否则仅安全快进。只从该根执行，读取更新后的本地安装说明与 `source/pilot/skills/bridgepilot-update/SKILL.md`，按新规则接续，不重复已完成步骤。
3. 正式升级锁定构建整个工作区一次，成品统一在 `.build/bridgepilot/cargo/release/`。运行 `bridgepilot-maintenance.exe install --update` 一次，原生入口更新两个私有 Skill、BF 用户工具和用户偏好，每批强制开启 Memory（包括此前主动关闭、指定单仓、版本无变化或无下游）。检查各项输出、退出码和 `ready`。只有共享失败时，保留异常并继续独立项目，不能报全部成功。完成安装后按 INSTALL 的“旧版首次切换”处理旧专用检出，禁止手工强删。
4. `--dry-run` 全程只读，跳过上面的获取、构建及所有写入。只用就绪的本地程序，分别预览 BP `install --dry-run`、BF `--user --replace-preferences --dry-run`、BP `source --dry-run` 和 `memory --dry-run`。缺失则报告未检查范围，不能联网、创建目录或切换到旧检出。

## 下游

5. 主对话每批调用一次 Codex `list_projects`，按专用根 INSTALL“原生项目发现”展开所有本机 Git 根和标签关联，将配对的 `--candidate`、`--label` 与原始选择传给 `bridgepilot-maintenance.exe targets`。列表不可用时停止选仓，不用旧名单、历史会话或磁盘扫描补充。不自动纳入新项目。歧义时由用户指定唯一实际根，再用原列表重新选仓。
6. 仅升级 `matched`。跳过工厂、未接入、身份异常和未匹配目标，首次接入另获授权。核实目标的 AGENTS、INSTALL、真实 Git 根、分支及实际推送端点，排除身份变化者。读同批 `source/forge/templates/maintenance/bridgeforge-codex/MAINTENANCE.md`，用同一个 `install.exe` 顺序处理合格根，每根重复传 `--project <根>`，正式操作加 `--update`，预览仅加 `--dry-run`。没有目标时不调用。迁移须另核对本机数据和读写链路。
7. 逐仓读回结果，依次执行上述 MAINTENANCE.md 的“项目文档核对”和“骨架版本收口”，含无变化和预览场景。分别报告安装、文档、产品版本前后值、变更说明及共享结果，缺口单列。区分列表为空、无匹配和无变化，失败不重做成功项。不得修改业务代码、停用保护、提交或发布。
