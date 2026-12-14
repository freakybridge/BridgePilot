# Rust 工程与程序入口

一个 Cargo workspace 维护三个包。依赖方向为 `bridgepilot-maintenance → bridge-utility ← bridgeforge`。BP 和 BF 各自可构建，互相不链接。程序分工如下。

| 源文件 | 程序或库 | 职责 |
|---|---|---|
| [source/utility.rs](../../../source/utility.rs) | `bridge-utility` | 路径及链接核对、SHA-256、构建身份、锁、原子替换与回滚、子进程树和超时、退役决定与状态、普通清理与旧检出退役共用的文件身份、占用和句柄校验，Memory 指定任务校验 |
| [pilot/dispatch.rs](../../../source/pilot/dispatch.rs) | `bridgepilot-maintenance` | `targets` 核对原生候选根、接入证据与推送目标，`install` 维护两个私有 Skill 和历史安装资料，`source` 核验新源码并退役可重建的旧检出 |
| [forge/installer/install.rs](../../../source/forge/installer/install.rs) | `install` | 依据 [assets.toml](../../../source/forge/installer/assets.toml) 在工厂、项目或用户级预览、安装、升级并处理历史资产 |
| [tools/guard_writes.rs](../../../source/forge/tools/guard_writes.rs) | `guard_writes` | 两个项目级 Hook，暂存与待推历史的同源敏感检查 |
| [tools/cleanup.rs](../../../source/forge/tools/cleanup.rs) | `cleanup` | 运行与构建产物预览、保留、占用核验、按句柄删除 |
| [tools/sync_memory.rs](../../../source/forge/tools/sync_memory.rs) | `sync_memory` | 已获授权的用户级原生 Memory 共享、冲突及中断恢复 |

## 用户资产根

默认根是 `%USERPROFILE%/.codex/bridgeforge`，显式配置时使用 `<CODEX_HOME>/bridgeforge`。官方检出位于 `source/`，与 `bin/` 和可选的 `memory/` 并列。两个私有 Skill 仍安装到 Codex 原生目录。构建及运行资料保留在专用检出内部，开发仓独立保留。用户级安装锁和退役联接的暂存路径也在统一根内。

源码缺失时，由升级入口先使用原生 Git 从官方 main 重建。新的 BP 程序校验规范位置、来源、版本和两个私有入口。默认用户目录下，只有新检出可用且旧检出能安全退役，才从新根按指纹直接删除旧检出。这个过程不搬迁旧文件。用户级安装器按明确的登记路径清理，不将 `bridgeforge/source` 交给历史资产清理。发布入口不重建或退役源码。

## 调用关系

1. 主对话逐根传入 Codex 本机项目和对应标签，`targets` 不读取个人地址清单。BP 和 BF 复用 `bridge-utility` 的公共区边界识别，并以同一模板与资产清单核对公共区。仅 `matched` 项可进入后续步骤。批次指纹绑定规范候选、标签、范围、Git 身份和接入判定，执行前必须刷新复核。详见[原生项目发现](../../../INSTALL.md#原生项目发现)。
2. [批量升级](../../../source/pilot/skills/bridgepilot-update/SKILL.md)核实官方来源并先更新本机 BP 私有入口，再发现项目。使用同一批 BF 成品，先维护一次用户级工具，再逐仓安装。指定项目也包含本机阶段。各安装程序按清单处理退役，分别输出安装与清理状态。BF 用明确路径和可信历史摘要识别原版，不分析旧文件间的调用关系。两个用户级安装入口共用临时锁和旧恢复清单校验，回滚数据只在本次事务中保留。项目和工厂继续生成恢复副本。Agent 传达当次决定并汇报结果，详见[历史资产处理](../../../INSTALL.md#历史资产处理)。预览不拉取、构建或写入。
3. [批量发布](../../../source/pilot/skills/bridgepilot-release/SKILL.md)未指定目标时先列出候选并确认范围。逐仓读取项目规则、原生版本和实际安装的 [git-sync](../../../source/forge/templates/skills/git-sync/SKILL.md)。Git、项目构建工具和托管平台完成发布。单个仓库失败保留现场，其余独立项目可继续。
4. 日常开发、普通同步、清理及 Memory 共享可独立使用 BF。项目内不安装 BP 私有 Skill 或公共 Rust 源码树。

[安装与恢复](../../../INSTALL.md)给出构建命令、入口和升级路径。原总管协议仅作[历史资料](bridgepilot-runtime-protocol.md)。
