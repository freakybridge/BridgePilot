# 原生版本与发布

| 对象 | 唯一来源 | 规则 |
|---|---|---|
| BP 整体 | 根 [VERSION](../../../VERSION) | 开发收口按自身前三段写回完整四段 |
| BF | [source/forge/Cargo.toml](../../../source/forge/Cargo.toml) | 三段，四个程序共用同一包版本 |
| BP 辅助工具 | [source/pilot/Cargo.toml](../../../source/pilot/Cargo.toml) | 三段，独立于 BP 整体 |
| 公共库 | 根 [Cargo.toml](../../../Cargo.toml) | 三段，BP、BF 共用 |
| 下游产品与子包 | 各仓库原生文件 | 各自维护业务版本及发布范围 |

## 两个基线

开发时按 [develop 判级依据](../../../source/forge/templates/skills/develop/references/completion-release.md#判级依据)确定版本。同一未发布组合可继续完善，重复验证或无变化不升版。同步和发布都不修改版本。发布时独立对照上次正式发布以来全部变更，不能只看最后一次提交或当前未提交差异。

## 组合版本

在最终验证前，第四段按所采用 BP 的前三段计算，公式为 `major × 1000 + minor × 100 + patch`。major 至少为 1，minor 范围 0～9，patch 范围 0～99。已有第四段先核对再替换，不追加第五段，不得复用或倒退已发布版本。

例如业务版本 1.2.3 使用 BP 8.0.0，发布版本为 1.2.3.8000。即使其他检出已经升级至 8.1.0，仍以目标项目核实过的安装程序 `--identity` 与项目原生依据为准。BP 自身按根 VERSION 的前三段计算。子包不带第四段。

## 发布边界

[发布流程](../../../source/forge/templates/skills/git-sync/references/release.md)复用普通 Git 同步，处理 GitHub 或 GitLab 的标签、附件与失败接续。只使用已有版本说明和匹配的成品。构建、测试和必要打包由 develop 完成。BP 自身的标题和附件规则见 [INSTALL.md](../../../INSTALL.md#bp-自身发布)。真实源码推送、标签、发布页和附件须逐项核实。报告列出主程序和全部有变化的子包，包括新增和退役。

## 2026-12-15 版本判级验收

用户通过 `$summary accept` 确认 BP `15.0.1.15001`、BF `28.0.1` 的判级规则调整。产品与子包独立判级，主版本升级须说明失效的公开用法和迁移要求。开发阶段锁定检查、构建和工厂镜像复核通过，四段编码及 `0.x` 例外保持不变。周额度预估未调整，未验证真实下游运行效果。
