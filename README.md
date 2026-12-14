# BridgePilot

**BridgePilot（BP）负责跨仓库批量维护，BridgeForge（BF）提供每个项目使用的开发骨架。** 两者可以独立使用。

| 要做什么 | Codex 入口 |
|---|---|
| 预览本机已接入 BF 的项目 | `$bridgepilot-update --dry-run` |
| 仅升级指定下游，同时维护个人环境 | `$bridgepilot-update --project alpha` |
| 正式发布指定项目 | `$bridgepilot-release --project alpha` |
| 同步当前仓库的正常变更和待推送提交 | `$git-sync` |
| 正式发布当前仓库 | `$git-sync release` |
| 预览当前项目的清理范围 | `$cleanup preview` |

批量操作直接从 [Codex 原生项目列表](INSTALL.md#原生项目发现) 发现本机下游，无需登记仓库。未指定目标时，升级覆盖全部已核实接入的下游，发布则先列出候选并确认范围。旧入口提示缺少清单时请按[首次切换](INSTALL.md#旧版首次切换)更新 BP。

升级先更新 BP，再为本机安装或更新 BF 用户级工具并检查历史资产，最后逐仓升级。指定单仓仍维护一次用户环境。只维护一个项目且不改用户环境时，直接使用 [BF 项目安装](INSTALL.md#bf-项目安装和升级)。

用户级骨架资产统一放在 `<CODEX_HOME>/bridgeforge/`。专用源码位于 `source/`，工具位于 `bin/`，启用 Memory 共享时才需要 `memory/`。常规升级发现源码缺失会重新获取官方 main。首次安装或旧版引导见 [BP 批量维护](INSTALL.md#bp-批量维护)。

**BP 首次安装和升级自动开启 [Memory 共享](INSTALL.md#开启共享)，无需逐台确认。** 新设备核实 GitHub 登录为 `freakybridge` 后，立即与该账号的 `bridgeforge-codex-memories` 私有仓库双向同步，随后每 15 分钟运行。升级会补建缺失任务，主动关闭后保持关闭。

用户级升级清除已核实的旧安装副本，不再保留长期恢复副本，详见[恢复与换机](INSTALL.md#恢复与换机)。CLI 默认列出并退役已淘汰的骨架原版文件，分别报告安装和清理结果。对有修改或无法核实的候选，Agent 只询问“退役 / 保留”，回答仅适用于当次升级。具体操作见 [历史资产处理](INSTALL.md#历史资产处理)。升级、普通同步、正式发布相互独立。

## 仓库结构

```text
source/
  utility.rs              文件、校验和进程工具
  pilot/
    dispatch.rs           选仓、安装私有 Skill、核验 Memory 共享、验证和退役专用检出
    skills/               批量升级、正式发布
  forge/
    installer/            安装器、资产清单和个人偏好
    tools/                写入保护、清理和 Memory 同步
    templates/            下发到项目的公共内容
```

公共骨架只注册写入前保护和写入后编码检查。Git 同步和发布由同一个 Skill 调用原生工具。单独安装 BF 不启动 Memory 共享。

[架构与交付索引](doc/README.md) · [版本记录](CHANGELOG.md) · [源码职责](doc/0_architecture/design/source-workspace.md)

## License

MIT
