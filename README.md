# BridgePilot

**BridgePilot（BP）统一维护当前、指定或全部下游项目，BridgeForge（BF）提供每个项目使用的开发骨架。**

| 要做什么 | Codex 入口 |
|---|---|
| 预览本机已接入 BF 的项目 | `$bridgepilot-update --dry-run` |
| 仅升级指定下游，同时维护个人环境 | `$bridgepilot-update --project alpha` |
| 正式发布指定项目 | `$bridgepilot-release --project alpha` |
| 同步当前仓库的正常变更和待推送提交 | `$git-sync` |
| 正式发布当前仓库 | `$git-sync release` |
| 预览当前项目的清理范围 | `$cleanup preview` |

批量操作直接从 [Codex 原生项目列表](INSTALL.md#原生项目发现) 发现本机下游，无需登记仓库。未指定目标时，升级覆盖全部已核实接入的下游，发布则先列出候选并确认范围。旧入口提示缺少清单时请按[首次切换](INSTALL.md#旧版首次切换)更新 BP。

向 Agent 说“对 HoldemTrainer 进行骨架 update”等同于 `$bridgepilot-update --project HoldemTrainer`。指定单仓只限定项目范围，仍维护一次个人环境。明确要求独立 BF、不改个人环境或本轮不共享时，使用 [BF 项目安装](INSTALL.md#bf-项目安装和升级)。

用户级骨架资产统一放在 `<CODEX_HOME>/bridgeforge/`。专用源码位于 `source/`，工具位于 `bin/`，启用 Memory 共享时才需要 `memory/`。常规升级发现源码缺失会重新获取官方 main。首次安装或旧版引导见 [BP 批量维护](INSTALL.md#bp-批量维护)。

**每次 BP 正式安装或升级都会重新开启 [Memory 共享](INSTALL.md#开启共享)，即使曾主动关闭。** 核实 GitHub 登录为 `freakybridge` 后，立即与该账号的 `bridgeforge-codex-memories` 私有仓库双向同步，随后每 15 分钟运行。只想维护项目、不启用共享时使用独立 BF。

安装按当前清单覆盖受管内容，保留项目私有资产，自动清除可确认归属的[旧资产与安装副本](INSTALL.md#历史资产处理)。安装器不留磁盘恢复副本，失败时尝试内存回滚。突然中断后按[恢复与换机](INSTALL.md#恢复与换机)重新安装。升级、普通同步、正式发布相互独立。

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
