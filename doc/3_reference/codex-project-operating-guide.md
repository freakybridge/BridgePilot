# Codex 项目操作指南

从对应项目的真实 Git 根开始，先核对适用的 AGENTS 和同类实现。项目定制放在项目区、嵌套 AGENTS 或项目自有 Skill。公共区变更回到模板维护，更新方式见 [INSTALL.md](../../INSTALL.md)。

## Hook 检查边界

[写入检查](codex-hook-signals.md)处理常见命令、直接编辑和补丁，无法判定业务职责或覆盖任意程序内部行为。项目可以独立维护[业务 Hook](project-rust-hooks.md)。更新后分别验证注册、工具身份、实际触发和业务结果。

## 操作流程

- 计划包含预计修改文件和代码行数。开发依照 `develop`，由 Agent 完成必要的项目验证和文档同步。文档布局、生命周期和归档以[文档索引](../README.md)为准。
- 单仓普通 `git-sync` 直接使用 Git，不追加发布或升版。正式发布需明确授权，按[版本说明](../0_architecture/design/package-version-lifecycle.md)核对项目依据及远端结果。跨项目批量更新或发布见 [BP 批量维护](../../INSTALL.md#bp-批量维护)。
- 恢复、换机及本机产物路径以 [INSTALL.md](../../INSTALL.md) 和[三目录规则](../0_architecture/design/artifact-layout.md)为准。不要把机器凭据、本机绝对路径或环境目录提交到仓库。

## 大版本依赖升级 Spike

因性能、UI 行为、字体等可感知体验而跨大版本升级依赖前，必须先在主项目外建立最小复现，限定 2–4 小时验证核心诉求。使用新版依赖与最小代码，同现状做截图、benchmark 或可复核的主观对比；只有用户确认体验确实改善后才启动全项目升级。若没有改善，停止升级并保留 spike 结论。

禁止先修改主项目或 lockfile 再验证；禁止只依据 CHANGELOG 宣称体验改善；禁止把“升级完成”当作“诉求已验证”。
