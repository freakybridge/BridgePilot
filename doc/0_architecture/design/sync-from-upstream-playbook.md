# 从上游更新项目骨架

使用 [INSTALL.md](../../../INSTALL.md) 固定官方来源、工具链、程序和真实 Git 根。单项目流程见[安装事务](codex-project-sync.md)。批量操作由 [BP 私有升级 Skill](../../../source/pilot/skills/bridgepilot-update/SKILL.md) 选择目标，逐仓执行相同的操作。

1. 继承用户明确的范围。独立 BF 项目更新不触发个人维护。BP 正式升级每批维护一次用户环境，重新开启 Memory。两者都不附带业务改动、提交或发布。工厂自身只走 `--factory`。
2. 核对本机项目指令、业务 Hook、版本和实际工具。检查并发改动、额外 JSON、未知同名资产和旧目录的读写链路。受管目标按清单强制刷新，未知归属保留。
3. 预览只使用现有输入。区分会新增、替换、退役、迁移和保留的对象。已指定的两个运行目录需要迁移时按安装说明纳入同一预览。仅持预览授权时止于此。
4. 批量升级只获取一次原生列表，固定来源和范围，逐仓核实身份，安装器在锁下复核写入输入。应用后检查工具摘要、公共 AGENTS 和 Skill 的来源，确认项目专属内容、业务 Hook 和代码保留。
5. Agent 逐仓执行同批[项目文档核对](../../../source/forge/templates/maintenance/bridgeforge-codex/MAINTENANCE.md#项目文档核对)和[骨架版本收口](../../../source/forge/templates/maintenance/bridgeforge-codex/MAINTENANCE.md#骨架版本收口)，分别报告结果。新会话中的 Skill 发现、真实 Hook 和业务运行须另有证据。一个项目的结果不能代替另一个项目的验证。

工厂开发验证限本仓和隔离样本。真实下游验证只使用单独获准的测试 worktree。反方向见[通用改进回灌](reverse-sync-playbook.md)。
