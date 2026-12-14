# BridgePilot

**BridgePilot（BP）负责跨仓库批量维护，BridgeForge（BF）提供每个项目使用的开发骨架。** 两者可以独立使用。

| 要做什么 | Codex 入口 |
|---|---|
| 预览多个项目的 BF 升级 | `$bridgepilot-update --dry-run` |
| 升级清单中的一个项目 | `$bridgepilot-update --project alpha` |
| 正式发布指定项目 | `$bridgepilot-release --project alpha` |
| 同步当前仓库的正常变更和待推送提交 | `$git-sync` |
| 正式发布当前仓库 | `$git-sync release` |
| 预览当前项目的清理范围 | `$cleanup preview` |

批量命令未指定项目时覆盖个人仓库清单。升级先更新 BP，再为本机安装或更新 BF 用户级工具并检查历史资产，最后逐仓升级。指定单仓仍维护一次用户环境。只维护一个项目且不改用户环境时，直接使用 [BF 项目安装](INSTALL.md#bf-项目安装和升级)。

升级不启用 Memory 共享。旧资产的退役或保留决定只适用于当次升级。具体操作见 [历史资产处理](INSTALL.md#历史资产处理)。升级、普通同步、正式发布相互独立。

## 仓库结构

```text
source/
  utility.rs              文件、校验和进程工具
  pilot/
    dispatch.rs           匹配真实仓库并安装两个私有 Skill
    skills/               批量升级、正式发布
  forge/
    installer/            安装器、资产清单和个人偏好
    tools/                写入保护、清理和 Memory 同步
    templates/            下发到项目的公共内容
```

公共骨架只注册写入前保护和写入后编码检查。Git 同步和发布由同一个 Skill 调用原生工具。跨电脑 Memory 共享需要用户另行启用和核实 GitHub 私有仓库。

[架构与交付索引](doc/README.md) · [版本记录](CHANGELOG.md) · [源码职责](doc/0_architecture/design/source-workspace.md)

## License

MIT
