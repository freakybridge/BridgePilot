---
lifecycle: active
validation_status: awaiting_user_acceptance
---

# BP 与 BF 整体重构

[TODO-058](../../0_architecture/TODO-INDEX.md) · 2026-12-13 · L · 起点 `main@e91fe437`，接手时工作区干净。重构前源码 BP 8.0.0、Forge CLI 25.0.0、总管 0.22.0。

## 3,000 行硬上限 · 2026-12-14

**当前共 2,999 有效行，距硬上限还有 1 行。** BP 234 行，BF 2,388 行，共用库 377 行。未提交或发布。

[源码与职责](../../0_architecture/design/source-workspace.md) · [安装与恢复](../../../INSTALL.md) · [未发布版本](../../../CHANGELOG.md)

| 生产文件 | 上次 | 还原写法后 | 当前 | 本次处理 |
|---|---:|---:|---:|---|
| [BP 批量入口](../../../source/pilot/dispatch.rs) | 243 | 249 | 234 | 短名集中索引，完整地址直接查表，保留同名歧义、匹配次序和推送端点核验。 |
| [共用库](../../../source/utility.rs) | 361 | 371 | 377 | 统一 Git 根校验、单一硬链接检查、按句柄限量读、字节比对与工具身份输出。 |
| [BF 安装升级](../../../source/forge/installer/install.rs) | 578 | 589 | 589 | 复用已核实的模板摘要，未变文件的前后值共用同一摘要，已有种子文件不复制正文。预览和备份共用变更清单。 |
| [BF 写入保护](../../../source/forge/tools/guard_writes.rs) | 614 | 628 | 618 | 33 个命令及别名按操作统一解析。目录操作与普通写入分开登记，Git 与文件操作复用新模块许可检查。 |
| [BF 产物清理](../../../source/forge/tools/cleanup.rs) | 455 | 471 | 461 | 保留项用有序范围查询，用锁记录判断文件身份是否已检查，删除单独的去重集合。保留加锁后重扫。 |
| [BF 记忆共享](../../../source/forge/tools/sync_memory.rs) | 725 | 735 | 720 | 复用远端已核实的摘要，合并时生成本机变更，省去第二轮路径并集。无变化时减少两次本机全量读取。 |
| **合计** | **2,976** | **3,043** | **2,999** | **相对上次多 23 行，相对还原写法的对照少 44 行。** |

统计取默认 `rustfmt` 下的 `source/**/*.rs`，去掉空行和整行 `//` 注释。含空行和注释共 3,178 行。未改格式化配置，未新增包、依赖或生产文件，未把生产逻辑移入配置、脚本或测试。

还原写法的对照来自上次候选，撤去 32 处仅为缩短排版引入的中间变量后按相同方法统计。该对照用于区分排版和逻辑的影响。按相同排除范围再去掉空白，字符数从上次的 83,223 降至 83,033，少 190 个（0.23%）。比还原写法的 82,721 多 312 个，比第二阶段 3,600 行时的 81,310 多 2.12%。整体体积变化很小，维护收益应结合下方实测和重复流程的去除判断。

重构前共 14 个包、144 个生产文件、42,797 有效行，当前为 3 个包、6 个生产文件。历史总降幅包含用户明确退役的功能。本轮保持第二阶段已选功能，保留安装备份前后校验、失败回滚、跳过无权限对象、同步中断恢复和推送后回读。

### 用户可见变化

- **BP** 仅保留 [批量升级](../../../source/pilot/skills/bridgepilot-update/SKILL.md) 与 [批量发布](../../../source/pilot/skills/bridgepilot-release/SKILL.md)。`dispatch.rs` 从 411 行减至 234 行，已移除发布准备命令。无项目数据库、调度、聊天接管、批量普通同步或批量清理。
- **BF** 有 12 个公开 Skill、2 个内部 Skill，项目只注册 `PreToolUse` 和 `PostToolUse`。普通同步和正式发布共用 [git-sync](../../../source/forge/templates/skills/git-sync/SKILL.md)，使用 Git 与项目原生发布工具。普通同步沿用一次调用即授权。发布仍需明确指定，二者都要核对敏感内容与实际目标。
- **版本** 以上一正式版 BP 7.0.0.7000、BF 24.1.0 为基线。移除原总管命令、旧工厂命令和源码投影属于不兼容变化，继续使用本轮开始前已有的未发布候选 BP 8.0.0、BF 25.0.0。新增独立包 `bridgepilot-maintenance` 与 `bridge-utility`，各为 0.1.0。未提前写入第四段。

### 本轮复验

1. **构建与覆盖**　核验 79 份基线副本。Rust 1.88.0 锁定离线构建所有目标，Rust 1.94.1 完成工作区和 BP 单独的优化构建。默认格式检查和 Clippy 零警告通过。共用库、安装、写入保护、清理、Memory、BP、Git 七组隔离验证通过。六组产品记录均与同一批五个程序的 SHA-256 一致。独立只读复核覆盖最终目录检查改动。
2. **选仓对照**　6,000 个模拟仓库地址、401 个选择条件、400 个去重结果，不传本机候选。新旧版输出和批次哈希逐字相同。预热后交替运行各 5 次，最终成品的中位耗时从 47.039 毫秒降到 26.552 毫秒。该数据只覆盖本机启动和选仓，不包含实际升级、发布或网络耗时。
3. **Memory 对照**　使用隔离用户目录、本地 Git 和模拟 GitHub 身份。无变化时提交未变，外部 Git 和 GitHub CLI 调用从 16 次减到 15 次。两版均核实两次仓库身份和远端分支，读取两次文件树和对象。另测删除同步、大小写冲突、缓存配置、旧清单迁移及推送响应丢失后的两种恢复路径。
4. **目录保护**　141 条命令分别按两种 Shell 标签及写入前后检查，共 564 次判断与基线一致。单独复测 17 条目录操作，其中 10 条从放行变为阻止，均涉及未登记的源码目录。覆盖同路径先后作为文件和目录、整目录复制或移动、重命名、同一命令先创建再移动、`git init` 和 `git clone` 的 `-C` 基准。另测已登记目录、普通文件、大小写与绝对路径混用。安装说明的 11 组命令文本通过 44 次检查。以上命令样本只供 Hook 判定。
5. **安装与清理**　覆盖 159 项旧版资产升级、原文和项目专区保留、预览后用户文件变化、备份摘要、仅目录迁移时的回滚及重复应用。隔离清理覆盖同前缀目录、嵌套无权限文件、硬链接、Junction、进程和锁。
6. **工厂自用**　用本仓 `install.exe --factory` 更新 `guard_writes.exe`、`cleanup.exe` 和 `tools.sha256`。三个备份均已核验，`--factory --check` 返回 `current`。重复应用后 213 份文件的路径、大小和修改时间未变。12 个公开 Skill 与模板一致，两个 Hook 事件均保留。本机旧运行目录仅预览，无文件变更，预计移动两个目录。

临时验证源码、隔离仓库和测试专用构建已清理。本轮验证记录在 `.runtime/tests/bp-bf-logic/verification.log`，恢复清单在 `.runtime/bridgeforge/install/backup-6V7NQ1/restore.json`。上次 2,976 行候选的记录在 `.runtime/tests/bp-bf-3000/verification.log`。这些资料按日常清理规则处理。可在仓库根运行以下只读命令复算有效行。

```powershell
$files = Get-ChildItem -LiteralPath source -Recurse -File -Force -Filter '*.rs'
$lines = @($files | Get-Content -Encoding utf8 | Where-Object { $_ -notmatch '^\s*(//|$)' }).Count
if ($lines -gt 3000) { throw "Production code exceeds 3,000 lines ($lines)" }
$lines
```

<details>
<summary>第二阶段 3,600 行候选的实施与验证依据</summary>

2026-12-13 用户确认第一阶段并授权继续本仓库 autopilot。整包预算沿用预计 10～16 小时、100 万 token、最多 6 名子 Agent 和 8 轮实现验证。第二阶段复用原独立复核 Agent，按受影响范围补测。时间与 token 为估算，未取得整包计费数据。

| 计划 | 已验证的范围 |
|---|---|
| R01–R03 · V01–V02 | 旧工厂只读预检复用 3 项，留存并复核 355 份原始文件摘要。Windows x64 上 Rust 1.88.0 锁定离线构建全部目标，1.94.1 完成 workspace 发布构建及 BP 单独构建。长路径、锁、原子写入、并发、无控制台、进程树超时通过。 |
| R04 · V03 | 空白 Git 仓库、从 `bp-v7.0.0.7000` 还原的 159 项旧骨架和已有项目均完成隔离验证。覆盖私有 Skill、业务 Hook、AGENTS 专区、额外 JSON、输入漂移、迁移冲突、失败回滚及重复执行零写入。 |
| R05–R06 · V04–V05 | PowerShell 5/7、Bash、跨项目写入、个人配置、新目录、中文、C++ 编码和敏感历史。清理仅在模拟目录执行，覆盖首层 `keep-`、成品、依赖、硬链接、Junction、文件占用和无权限跳过。 |
| R07 · V06 | 隔离用户目录、本地 Git 和模拟 GitHub 身份。核对两代原生目录、二进制原文、本机专属文件、设备绑定、离线补传、冲突双份保留、中断恢复及定时任务 XML。 |
| R08–R11 · V07–V09 | 本地 Git 验证待推提交、快进、冲突、分叉、推送失败、部分提交、指定提交构建及注释标签。用模拟发布记录核对 GitHub/GitLab、附件与接续，覆盖原版本后缀、说明选段及 PowerShell 模块场景。BP 核对指定子集、同名、多副本、推送改向和逐仓结果，调用新版安装器。 |
| R12–R14 · V10 | 工厂首次应用 146 项，核验 141 份原文件备份。最终重建后仅刷新 2 个程序和 1 份摘要，核对两次备份衔接。`install.exe --factory --check` 为 `current`。再执行应用，205 个文件的路径、大小、修改时间均未变化。旧投影和调用入口退役，历史资料保留。 |
| R15–R16 | 独立只读复核提出的写入边界、敏感内容、链接、回滚、批次、发布版本、定时任务问题均已修正并复查。用 11 组安装示例文本核对两种工具标记和前后事件，共 44 次通过，带注释的 Bash 动态命令仍阻断。最终 6 份功能记录与 5 个程序的 SHA-256 全部吻合，另有共用工具验证。 |

验证中曾在安装样本预览与应用之间重新构建，安装器因输入指纹变化拒绝操作。将两种工具链分开、固定最终成品后复测通过。独立测试代码、模拟仓库和测试专用构建在取证后已清理。清理后 `cargo check --locked --offline --workspace --all-targets`、`cargo fmt --all -- --check`、`cargo clippy --locked --offline --workspace --all-targets -- -D warnings` 和 `git diff --check` 通过。Cargo 编译和检查均指定 `--target-dir .build/bridgeforge/cargo`。本机测试结果在 `.runtime/tests/bp-bf-20261213-2/`，安装恢复清单在 `.runtime/bridgeforge/install/`。两者按正常清理规则处理，没有添加保留例外。

</details>

### 试用边界

1. 从[工厂自用](../../../INSTALL.md#工厂自用)核对本地候选。在新的 Codex 会话检查实际加载的 Skill 和写入保护。当前会话曾收到旧版启动提醒，已核对磁盘上只有写前、写后两类事件。未实测桌面重新加载或模型完整执行发布流程。
2. 本机旧 `.runtime/config`、`.runtime/download` 仅预览了两项改名，未迁移、未清理。清理器会停止并提示[旧版运行目录升级](../../../INSTALL.md#旧版运行目录升级)。旧版个人入口、工厂历史资料及原有旧构建产物未自动删除。
3. 未执行个人安装、真实下游升级、真实账号或两台电脑 Memory 同步、真实任务注册、本仓提交推送及平台发布。上述操作另行授权。写入保护覆盖可识别的操作，不能保证拦截任意外部程序。文件替换前后均复查，仍应避免其他进程同时编辑同一文件。

<details>
<summary>第一阶段与旧架构论证（历史记录，后续决定以上文为准）</summary>

## 第一阶段 · 2026-12-13 分两步交付

用户在逐项取舍后明确先实现 BP。BP 交付后暂停，须用户再次明确确认才开始 BF。旧方案的兼容性要求、项目管理功能和一万行目标作废。两阶段合计手写生产代码目标 5,000 行，理想 3,000 行。设计区间 3,790～5,645 行，尚未实测。沿用已批准的整体预算、独立复核和验证上限。

1. **BP 本地实现与隔离验证完成，用户已确认**。仅保留私有 `bridgepilot-update` 和 `bridgepilot-release`。一份个人 `repositories.txt` 每行一个仓库，Agent 从本机 Codex 项目取得候选目录。无歧义且通过 Git 根、仓库及实际推送目标核对才可操作。选定子集不扩为全量，单仓失败继续其余独立仓库。升级默认不发布，发布不安装升级。无项目数据库、调度、聊天接管、换机、批量普通同步或批量清理。
2. **第一阶段期间 BF 暂停**。不改 Forge 程序、公共模板、投影、用户配置或 Memory。BP 复用现行受管接口。根发布声明还要求 `.build/` 下的原生准备程序，因此先用 BP 私有构建辅助工具衔接，后续是否合入工厂留给 BF 阶段。

传播范围为 BP 产品与项目维护文档，不下发私有入口。复用未发布的 BP 8.0.0 主版本候选并更新 CHANGELOG。保留原始私人档案，不自动安装到本机。验证限本仓构建、只读检查和隔离模拟，真实下游、实际安装、远端发布均独立授权。

### BP 第一阶段交付 · 2026-12-13

从 `e91fe437` 到本地候选，移除旧总管六个包及 SQLite 依赖。按原口径剔除空行、整行注释和测试，BP 从 45 个生产文件、11,411 行降到 1 个 Rust 文件、411 行，净减 11,000 行（96.40%）。新 BP 的两个 Skill 另有 39 个非空行，包清单 12 个非空行。BF 未改，按原基线 31,386 行计，合计暂为 31,797 行。

第一阶段的 BP 维护工具集中在 [dispatch.rs](../../../source/pilot/dispatch.rs)。当时的 `run` 串联三个命令，第二阶段已移除发布准备。仓库匹配、私有 Skill 安装和 BP 自身发布准备各自集中在一段，修改同一工具无须跨文件追踪调用。

使用 [批量升级](../../../source/pilot/skills/bridgepilot-update/SKILL.md) 和 [批量正式发布](../../../source/pilot/skills/bridgepilot-release/SKILL.md)。[安装与恢复](../../../INSTALL.md#bp-批量维护)说明如何准备专用源码根和个人清单。辅助程序只在源码根构建使用，不下发。根 `Cargo.lock` 保留共享依赖 `hashbrown 0.17.1` 的完整限定，以维持当前 BF 公共锁文件投影。BF 程序、模板、自用镜像与根 AGENTS 公共区未改。

- 工程核对通过。BP 锁定离线 Release 构建、包级 fmt 与 Clippy、workspace 全目标 Cargo check、工厂工具只读核对（复用 3、重建 0）、manifest（changed=false）及 factory-version（healthy=true）。现有 BF Hook 的 `codex_root` 未使用警告保留。
- 单文件合并前后用相同的隔离目录对照，全量匹配、指定项目匹配、安装校验、发布计划的输出逐字一致。重复安装写入 0 项。合并后 32 项仓库选择断言、32 项安装及发布准备断言通过，覆盖范围复查、候选替换、同名与多副本、推送改向、过期程序、未知文件保护、失败回滚和版本漂移。
- 使用当前 BF 工具及已核对公共产物，在隔离 GitHub 与 GitLab 模拟项目上执行 `project-sync --mode update` 计划与事务。两个项目各写入 165 项，复查均无待写项。首个项目重复应用写入 0 项。错误指纹和未确认风险阻断，项目私有 Skill 保留，两个 BP 入口未下发。混合批次的缺失项目与错误推送目标不执行。
- BP 与两个模拟项目的 `git-sync release --preflight` 均为 ready。原生准备计划与仓库、标签及平台一致。BP 为 `8.0.0.8000`，模拟项目预检分别为 `1.2.0.8000`、`3.0.2.8000`。根版本未写回。
- 独立只读复核已复算行数并核对最终实现，未见阻断。已修正复查时项目参数丢失、维护程序过期、标签源码说明和 PowerShell 对 Windows 扩展路径的相对文件解析问题。

**验证边界**。本次用隔离目录和模拟 Git 仓库直接执行维护工具及原生接口，未在个人 Codex 安装或试用新版 Skill，未从官方 main 实际拉取本地未提交候选，未改真实下游，未提交、推送或发布。该阶段已于用户确认后结束。

以下为前期审计与旧方案的历史依据，遇到冲突以上述决定为准。

## 初期用户决定和授权（历史）

- 用户原始目标是“对整个 bp, bf 进行重构。不影响核心功能前提下大幅度精简代码”，同时解决文件组织混乱、名称不能望文生义的问题。借鉴 vn.py 按业务职责组织文件的做法。
- 第一次选 B。以当前版本为基准，保留现用功能和数据。无用的历史实现可以删除，仍承担升级或恢复的兼容路径须等现有环境完成升级并有证据后再退役。
- 第二次选 B。保留 Rust，可重新设计包、模块、接口、数据结构、构建与分发。BP、BF 和脚本合计不超过 10,000 有效行，理想不超过 5,000。禁止挤行、转移到脚本或生成文件、外移自有逻辑、删必要校验来达标。目标冲突时先提交具体取舍。
- 用户明确开启 Persistent 并同意整包计划和预算，授权本仓库本地开发与隔离验证。阶段 2 完成后由用户评审架构，再按决定推进其余阶段。未经另行授权不提交、推送、发布、改本机个人环境、真实下游或业务数据。
- 时间 10～16 小时和 100 万 token 为整包预估。最多 6 名子 Agent（含独立复核）、8 轮实现验证。周额度无匹配系数，token 未实测。停止、权限和恢复按 [autopilot](../../../source/forge/templates/skills/autopilot/SKILL.md) 和 [confirm](../../../source/forge/templates/skills/confirm/SKILL.md) 执行。本次托管实测与产品验收分开记录。

## 阶段、依赖与完成条件

| 阶段 | 交付与通过条件 |
|---|---|
| 1 现状审计 | 核对手写源文件、命令与真实消费者，区分重复、现用、可退役和有迁移前提的路径。 |
| 2 架构评审 | 展示按职责命名的目录、依赖、外部行为、行数预算与风险，由用户决定架构。 |
| 3 等价性基线 | 在原版本留存隔离输入、预期结果、写集、失败和恢复证据。 |
| 4 BF | 按选定边界改造骨架，验证工厂与公共产物分离及受管操作。 |
| 5 BP | 改造总管，验证任务、在途状态、私有档案、安装与升级行为。 |
| 6 整合迁移 | 贯通工具、模板、Skill、Hook、工厂自用和模拟下游，覆盖冲突、漂移、中断与恢复。 |
| 7 独立审计 | 独立核查实际差异、漏项和副作用，按阶段 3 对照回归。 |
| 8 开发收口 | 同口径复算，核对原生版本、构建、架构文档、试用入口、限制及托管表现。人工验收和发布独立。 |

阶段 1–2 的三项并行只读调查分别覆盖总管、Forge 构建与分发、Memory 与用户安装。主对话负责其余入口、跨模块关系、设计和记录。阶段 1–2 只改元文档，本厂专属，无版本、CHANGELOG 或自用镜像变更。后续产品改动再按实际影响处理传播。

## 进展与证据

启动时，客户端当前对话返回 `gpt-6.3-astra` 和 `reasoningEffort=persistent`。已核对仓库、分支、受管工具和 Hook 注册。工厂 `build-assets --factory --project-root . --check` 返回 current、reused=3、built=0。预检不触发生命周期事件、安装、清理或构建。

基准由 Git 跟踪的 `source/` 与 `scripts/` 手写源文件统计。逐文件计物理行，扣空白行和去前导空白后以 Rust `//` 或脚本 `#` 开头的行，保留花括号等。排除 `source/forge/core/src/template_assets.rs` 生成资产和 `.codex` 镜像，复测时另查新增语言、路径和逻辑归属。144 个文件共 45,166 物理行、42,951 有效行，其中 BF 29,268、BP 11,436、独立脚本 2,247。旧口径与此前对比保留。

## 阶段 1 · 功能和代码审计

**口径修正。** 对 144 个文件再按声明边界剔除 3 个 `#[cfg(test)]` 模块（5 个测试）。[版本协议](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/forge/core/src/native_release.rs#L223) 63 行、[项目发布](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/forge/workflow/src/project_release.rs#L407) 66 行、[BP 安装](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/orchestrator/install/install.rs#L454) 25 行。手写生产代码 **42,797** 行，含脚本的 BF 侧 31,386、BP 侧 11,411。降至 10,000 或 5,000 分别需净减 32,797 或 37,797 行。复测并列旧口径和生产口径，移除测试、镜像或重排空白不计为生产精简。

**扫描覆盖。** 以本次提交的 144 份源文件为全集，对照 Cargo 注册、编译入口、Hook、Skills、安装与恢复说明，检查符号、直接消费者和关键失败路径。下表互斥分组，行数以原始文件归属计。核对了 14 个 Rust 包、6 个二进制入口、20 个公共项目 Skill 加 1 个内部估算入口、4 个 BP 私有 Skill。实际注册为 4 类项目事件、5 个处理入口。当前产品清单含 159 项资产，其中 96 项在 `.codex/hooks/source/`，另有 129 项退役记录和 2 项生成程序。全文件静态覆盖不能证明每条运行路径已验证，外部 Rust 调用者、真实在途操作与旧环境状态未知。

### 规模与压缩假设

约束分配是按 10,000 行倒推的设计额度，可以组间调剂。右侧估计根据可移除路径、拟共用的逻辑和仍独立的外部协议估出，公共实现只计一次。两者均未用实现验证，估计下端不是理论下限，也没有变更验收目标。

| 编号 | 用户能力或职责 | 文件 | 生产行 | 目标分配 | 保留功能的初估 | 主要改动 |
|---|---|---:|---:|---:|---:|---|
| R02 | 共享文件、锁、进程、JSON 与版本 | 15 | 1,949 | 450 | 740–980 | 保留受限路径、严格解析、超时和进程树，消除闲置的 Git 与进程探测副本。 |
| R03 | 工厂、构建与公共产物 | 21 | 4,948 | 950 | 1,600–2,300 | 显式资产清单绑定源码、锁、配方、环境、自检与二进制，同一构建批次复用。 |
| R01 | 项目同步与基线 | 11 | 5,322 | 850 | 1,350–1,850 | 一条项目计划入口，工厂自用与下游分别选择写集，复用校验、备份和回滚。 |
| R04 | 普通同步与发布 | 11 | 3,278 | 1,050 | 1,550–2,100 | 共用 Git 读取和进程适配，提交与发布分别编排，保留两平台差异。 |
| R05 | 工程检查与项目 Hook | 21 | 6,132 | 1,300 | 2,450–3,400 | 统一输入解析和规则，分开编辑提示、工作区、暂存区与生命周期。 |
| R06 | 清理、产物路径与迁移 | 4 | 1,640 | 650 | 940–1,220 | 统一选择和报告，保留 Windows 对象、权限与占用保护。 |
| R07 | Memory 与用户级迁移 | 12 | 7,286 | 1,450 | 2,600–3,600 | 公共 Memory 按授权合并字节，工厂接手用户级迁移。 |
| R11 | 公共命令与工作树 | 4 | 831 | 300 | 400–600 | 命令分派及工厂转发集中，保留 Windows worktree 入口与协议激活。 |
| | **BF、公共能力及独立脚本** | **99** | **31,386** | **7,000** | **11,630–16,050** | |
| R10 | 总管入口及批量项目选择 | 7 | 830 | 200 | 400–550 | 单一只读选择器，按现有消费者输出，保留空机引导。 |
| R08 | 任务、状态、唤醒与审阅 | 13 | 2,250 | 500 | 1,150–1,550 | 同一规则判断任务资格，区分可提醒、可观察、可派发。 |
| R08 | 调度、进程与 Codex 对话 | 5 | 2,290 | 820 | 1,350–1,750 | 拆分 RPC、线程归属、执行和核销，共享终态转换。 |
| R09 | 档案及修订历史 | 9 | 2,395 | 530 | 1,100–1,550 | 先共用实体映射，再验证能否用增量历史重建当前视图。 |
| R09 | 档案传输与交接 | 3 | 1,467 | 400 | 850–1,100 | 复用私库读写工具，独立维护所有权、待核销传输和接续。 |
| R10 | BP 安装、恢复与发行准备 | 8 | 2,179 | 550 | 1,150–1,550 | 统一安装资产声明，保留程序和用户 Skill 的独立恢复点。 |
| | **BP 总管** | **45** | **11,411** | **3,000** | **6,000–8,050** | |
| | **合计** | **144** | **42,797** | **10,000** | **17,630–24,100** | |

按文件顺序遍历有效生产行，去除每行首尾空白，统计至少连续 8 行完全相同的后续片段，每个文件内重叠的行只算一次，得到 484 行，限跨文件匹配为 310 行。窗口改为 6、10 行分别为 922、325 行。此方法只测字面重复，不能度量语义重叠，也不能把结果当成可删行数。

优先核销的互斥范围约 3,942 行。R01 旧同步规划、执行和输出片段 1,907 行，两个旧退役模块 135 行，旧项目 Hook 模块 301 行。R02 无现行仓内消费者的进程上下文和 Git 副本 679 行。R07 迁移脚本中 14 个无静态路径函数约 577 行，固定参数下的另 11 个候选约 200 行，Memory 内部候选 82 行。BP 的 3 个包装或旧读函数 61 行。即便这些都能移除也剩 38,855 行。此数不与字面重复相加，未含其他待查分支。不得据此直接删除公共接口、恢复逻辑或用户文件。

### 原文件清单

以下按上表顺序列出，省略 `.rs` 及 Forge 包中的 `src/`。无前缀以 `source/forge/` 为根，BP 代表 `source/orchestrator/`，scripts 代表仓库根的脚本目录。两个 build 均为包根 `build.rs`。文件移动后仍以提交 `e91fe437` 定位旧代码。

- R02 通用底层（15）· `core/{file_lock, json, lib, managed_paths, native_release, output, persistence, process, process_activity, process_context, process_tree, project_lock, release_metrics, repository, semver}`。
- R03 构建、分发与工厂（21）· `core/{artifact_cache, build_identity, build_inputs, build_manifest, build_metrics, build_receipt, generated_assets, product_manifest, product_version, runtime, source_projection, template_standard}`、`factory/{build, commands, factory_runtime, factory_version, lib, main, manifest}`、`templates/maintenance/bridgeforge-codex/scripts/prepare-project.ps1`、`workflow/public_artifacts`。
- R01 项目安装、基线与升级（11）· `core/managed_markdown`、`skeleton/{attributes, baseline, content, lib, project_hooks, template}`、`workflow/{config_retirement, project_sync, source_retirement, template_sync}`。
- R04 普通同步和发布（11）· `workflow/{git_command, git_sync, git_sync_preflight, git_sync_timing, native_release, native_release_github, native_release_gitlab, native_release_platform, native_release_scope, project_release, project_release_install}`。
- R05 检查器与 Hook（21）· `checks/{archive_scan, artifact_layout, audit_user_allow, document_metadata, encoding, instructions, lib, project_structure, skill_metadata, todo}`、`core/{high_cost, high_cost_windows}`、`hook/{build, guards, lib, main, post, project_map, session, shell, util}`。
- R06 清理与迁移（4）· `core/{artifact_cleanup, artifact_migration, artifact_paths}`、`workflow/artifact_cleanup`。
- R07 Memory 与用户级安装（12）· `scripts/{bridgeforge_codex_shared_update.ps1, install-shared-skills.ps1}`、`cli/{memory_commands, memory_hook_main}`、`core/user_agents`、`memory/{background, lib, migration, ownership, remote, user_config, worker}`。
- R11 入口和工作树（4）· `cli/{lib, main}`、`templates/skills/create-worktree/scripts/create_worktree.ps1`、`workflow/lib`。
- R10 总管入口（7）· `BP/cli/{cli, launcher, lib, main, project_list}`、`BP/skills/bridgepilot-git-sync/scripts/list_projects.py`、`BP/skills/bridgepilot/scripts/bridgepilot_update.ps1`。
- R08 任务状态（13）· `BP/execution/{commands, delivery, repository, review, status, tracking, wakeup}`、`BP/tasks/{custody, domain, lib, tracking, wakeup}`、`BP/transfer/projects`。
- R08 调度与执行（5）· `BP/execution/{codex, grouping, lib, owned, scheduler}`。
- R09 存储（9）· `BP/storage/{database, events, lib, migration, store, transport}`、`BP/storage/database/{entities, history, schema}`。
- R09 同步与交接（3）· `BP/transfer/{handoff, lib, sync}`。
- R10 安装与恢复（8）· `BP/install/{configuration, environment, install, lib, pe_equivalence, release, user_skill, versions}`。

### 调用证据与候选

均为结构重构候选，按风险排序。P1 表示错误改造可能损害数据、授权或主要功能，P2 表示可维护性。各项沿用 L 级整包，编号用于追溯，一次评审决定实施组合。下列行号均以原文件为准。

| 编号 | 优先级 | 用户动作 → 当前入口与证据 | 整理方向及不可丢失的行为 |
|---|---|---|---|
| R01 | P1 | `project-sync` → `cli/lib:297–324,356` → `workflow/template_sync:266–423` → `project_sync:2170`。工厂则经 `factory/factory_runtime:86,112–130,178,253–265` 调用迁移和事务。 | 剥离 `project_sync:19–92,164–186,241–538,543–1487,1533–2157` 的旧路径及其专属依赖。保留工厂迁移、文件快照、拒绝链接、锁内重算、风险确认、备份和反向回滚。原生发布缺口阻断 apply。公共区与项目自有字节、业务 Hook、原生配置、未知 JSON 的归属不能丢。 |
| R02 | P1 | `core/repository:73–166` 和 `workflow/git_sync_preflight:8–101` 相同，现行预检在后者 138 行调用。工厂锁走 `workflow/git_sync:297`。`process_context` 只经 `process_activity:4–11` 暴露。 | 沿用实际调用的实现。合并文件与进程操作前区分原字节、换行归一和规范 JSON 哈希。保留进程映像枚举与旧工具占用检查、超时杀进程树、Windows 无窗口启动和原子替换。 |
| R03 | P1 | `prepare-project.ps1` → `factory/commands:62,85,107,122` → `factory_runtime:93–286`。`source_projection:106–356,404–510` 手工裁剪包、路径和锁。`public_artifacts:179,260` 另管用户与工厂准备结果。 | 原样分发独立公共工作区。统一构建输入、命中判断与来源证明，区分共享与临时缓存的归属、配额和损坏隔离。保留本厂自用检查与下游事务分界、公开源码锁定可编译、公共工具不含 BP 或工厂私有代码。 |
| R04 | P1 | `git_command:17–130` 区分预检、普通、远端整合、release。`git_sync:394–848` 与 `native_release:521–755` 的索引、安全快进和写入顺序不同。 | 普通模式仍按调用范围免二次确认，预检含待推送历史，冲突保护现场，失败按原身份恢复索引。发布独立固定范围、提交、版本第四段、原生构建、源推送核实，再执行 GitHub 或 GitLab。保留部分发布、附件、未知结果核销及发布验证标记。 |
| R06 | P1 | `workflow/artifact_cleanup:19–174` → `core/artifact_cleanup:314–452,545–748,783+`。`core/artifact_migration:13–143` 同时供项目同步、BP home 和私有工作区使用。 | 首层 keep- 由用户决定，其他运行项按既有规则处理。保留 .deps、精确成品、证据与待恢复事务保护。预览零写，执行前锁定对象，Junction 只删链接，权限跳过可核查，部分失败按实际数报告。本仓仍有旧 config、download 目录，不能提前退役迁移。 |
| R07 | P1 | `memory_commands:226–685` → `worker:81,207,337` → `remote:543,864`。用户级脚本 `2262–2351` 仅显式迁移可成功，2308 固定空 Skill 列表。 | 按许可、Hook 归属、单工作进程、冲突与迁移拆开。原生 Memory 用不透明字节，路径与私库授权固定，本机索引不外发。保留并发 pending、根索引排除、三方合并、逐项冲突、恢复副本和实际运行证明。旧用户事务恢复 1103–1249、1742–1795 仍在用。 |
| R08 | P1 | `BP/tasks/domain:348–397` 是派发判定，`execution/commands:15–38`、`scheduler:395–410`、`wakeup:203–217` 分别检查子集。`execution/codex:425–935,1104–1136,1149+` 处理执行与核销。 | 统一状态转换和原因，保留永久编号、依赖、规格哈希、暂停范围、有限调度窗口、原生心跳核对、线程绑定、审批中断和每项目一个写者。active 或未知不启动，Unknown 不重发。审阅命令、文件和原生成员后再判定交付，completed 不能自动 Released。 |
| R09 | P1 | `BP/storage/database:139–151,244–256` 同时维护当前实体表与历史增量。`store:386–435` 包含锁、所有权、pending、revision 比对和提交。`transfer/sync:644,683–758` 与 `handoff:85–320` 仍消费旧证据。 | 先统一类型映射，保留现有库格式。仅在逐修订摘要、完整性、查询开销、大小上限和回退均验证后才考虑减少物化表。保留事件链、双祖先、待核销和控制权代际。下载不接管，交接不自动启动；本机记录不进共享快照。 |
| R10 | P1 | `BP/skills/bridgepilot-git-sync/scripts/list_projects.py:32–72` 直接读 SQLite。清理与更新走 `cli/project_list:17–82`。`install/install:255–356,656–1150` 和 `install/user_skill:234–264,343–527` 分别维护资产。 | 先统一只读项目查询。显式同步按用户输入顺序去重，普通列表按名称和 ID 排序，保留身份、绑定与控制权字段，歧义不能扩大为全部。保留 launcher、程序与四个私有 Skill、固定提交、版本不可变、PE 差异判定、用户改动保护、切换 current、故障恢复和回退读档验证。 |
| R05 | P2 | `hook/lib:236–365` 分派工具前后、会话和结束事件。`checks/artifact_layout:603,844,900–940,1078` 同时维护编辑、工作区、索引及已固定为空的历史配置支路。 | 用同一规则接收不同输入，保留拒绝与提示的区别、编码优先、退出码、测试收据、文档地图、会话健康与成本提醒。保留 TODO、归档、死链、Skill、用户允许项和指令来源。旧 pre-commit 不再自动注册，显式 CLI 入口另验，不能据此整删。 |
| R11 | P2 | `cli/lib:17–149,336–504` 存在提前返回和重复路由。`templates/skills/create-worktree/scripts/create_worktree.ps1` 是独立桌面入口。 | 参数、能力检查、退出码和拒绝旧命令的语义集中。工厂转发必须核对运行前后身份。保留指定基准分支、本地 worktree、Codex 协议启动及失败保留现场。 |

**另记既有差异。** README 第 53 行仍展示已退役的 `install-shared-skills.ps1`，当时入口见 [旧版 INSTALL](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/INSTALL.md#forge-用户级迁移)。README 中的 Forge 九包描述亦已过时。计划在整合时修正文档。`core/high_cost:164–183,394–407` 对 `gpt-6.3-astra` 加 `persistent` 无直接匹配，Fast 为独立条件。仅属静态发现，本次未据此改变提醒策略或推断实际费用。

## 阶段 2 · 首次架构提案，尚未获准实施

**首案建议 14 个包收敛为 4 个。** 以谁能收到代码、谁有权写入、谁拥有运行状态来划分，文件按用户动作命名。保留 6 个可执行入口和现有用户用法。把包合并本身计为零行节省，实际收益须来自删除重复路径和减少状态转换。

```text
Cargo.toml / Cargo.lock                        私有工作区，含工厂与总管
source/
├─ forge/                                      可独立编译和分发的公共工作区
│  ├─ Cargo.toml / Cargo.lock                  公共成员仅 core 与 cli，排除 factory
│  ├─ core/                                    bridgeforge-core，跨产品最小共用能力
│  │  ├─ Cargo.toml / lib.rs
│  │  ├─ files.rs  locks.rs  process.rs  git.rs  json.rs
│  │  ├─ file_identity.rs  runtime_paths.rs  runtime_move.rs
│  │  └─ product_manifest.rs  version.rs  release_contract.rs
│  ├─ cli/                                     Cargo.toml 与三个入口，BF 版本沿用现有路径
│  ├─ lib.rs  commands.rs                       公共命令分派，业务按下方目录定位
│  ├─ project/                                 assets.rs  merge.rs  baseline.rs  plan.rs  apply.rs
│  ├─ tools/                                   identity.rs  receipts.rs  cache.rs  doctor.rs
│  ├─ checks/                                  layout.rs  encoding.rs  instructions.rs  skills.rs  docs.rs  todo.rs
│  ├─ hooks/                                   events.rs  shell.rs  guards.rs  edits.rs  maps.rs  session.rs  cost.rs
│  ├─ git/                                     preflight.rs  sync.rs  release.rs  scope.rs  driver.rs  github.rs  gitlab.rs
│  ├─ cleanup/                                 select.rs  execute.rs  windows.rs
│  ├─ memory/                                  consent.rs  hooks.rs  worker.rs  snapshot.rs  sync.rs  conflicts.rs  migration.rs
│  ├─ templates/                               公共规则和 Skill 单一维护源
│  ├─ bridgeforge-manifest.json                 工厂维护的显式资产与历史，不下发此 JSON
│  └─ factory/                                  bridgeforge-factory，私有工作区成员
│     ├─ Cargo.toml  main.rs  manifest.rs  build_tools.rs
│     └─ dogfood.rs  legacy_build.rs  user_migration.rs  version_check.rs
└─ orchestrator/                               bridgepilot-orchestrator，BP 私有
   ├─ cli/                                     Cargo.toml、bp、bp-launcher，旧更新器仍能引导
   ├─ lib.rs  commands.rs  projects.rs  tasks.rs  status.rs  review.rs  wakeup.rs
   ├─ archive/                                 sqlite.rs  history.rs  events.rs  migration.rs
   ├─ run/                                     rpc.rs  threads.rs  dispatch.rs  supervise.rs  reconcile.rs
   ├─ transfer/                                sync.rs  handoff.rs
   ├─ install/                                 bundle.rs  apply.rs  recover.rs  skills.rs  environment.rs  versions.rs
   └─ skills/                                  四个私有入口及必要的源码引导
scripts/                                       Windows 用户级引导和隔离验证
```

目录树给出拟维护的业务文件，按职责聚合的模块声明和数据生成文件省略。公共工具和总管只共享已验证的文件、锁、进程、Git、版本和运行路径原语。工厂可以调用公共库，公共库不能引用工厂或总管。BP 只依赖 core，不借 BF 分发私有能力。根 VERSION 继续拥有 BP 组合版本，BF 和总管的版本仍由各自的 `cli/Cargo.toml` 显式声明。两个 cli 目录只放 Cargo 入口、必要构建脚本和二进制适配，库入口拟以 `[lib] path = "../lib.rs"` 指向同级业务目录的入口。公共 `bridgeforge-cli` 拥有 `bridgeforge`、`bridgeforge-hook`、`bridgeforge-memory-hook` 三个二进制。项目 Hook 保留独立可执行入口、无窗口与能力收据，旧包身份到新产物的映射须显式验证。

### 四项关键取舍

1. **公开源码独立锁定。** 根工作区显式登记工厂与总管，排除公共两包。工厂包显式指向仓库根工作区，公共工作区排除 factory。按明确清单将公共源码交付到 `.codex/hooks/source/`，保留现有 core、cli 目录和 `.codex/hooks/Cargo.toml`、`Cargo.lock`。只映射工作区根清单中的固定成员相对路径，不再自行裁剪传递依赖或重写锁文件。公共和私有工作区分别 `--locked` 构建，复核共同依赖与工具来源。代价是维护两份原生锁并更新旧构建路径。与保留 14 包的最小整理相比，减少逻辑路径改写和私有源码误投条件。只发二进制会失去现有离线源码构建能力，不采用。
2. **显式资产与一个文件事务。** 工厂把资产 ID、目标、归属、历史摘要、当前内容和生成来源关联起来。模板数据可生成，执行决策留在手写 Rust。计划只读，锁内重核输入，按写集备份、应用、验证、最后迁移目录。失败只回滚本事务仍持有的内容。工厂、项目、用户级、BP 安装分别决定边界、授权和提交点，绝不共用一份全局状态。试验不可变缓存条目与原子切换，保留现有来源绑定、损坏隔离、并发协调和恢复能力。
3. **每种状态只由一处改变。** BP 命令、提醒和调度使用同一套任务规则，网络与客户端只交付观察证据。SQLite 继续为唯一在线库，先用一个实体编解码器服务当前表和历史，再试验按增量查询当前状态。禁止每个修订重复存整库。Memory 与 BP 档案只共用底层读写，前者按文件三方合并，后者维持单机控制权和双祖先核验。普通 git-sync 与 release 只共用读取和身份判断。
4. **迁移从消费者开始。** 先迁项目选择器和各命令消费者，再改包、目录或档案。不默认为用户迁移过现有环境。公共源路径变动先核查原生依赖、显式目标和历史哈希；有引用、内容不明或被改写时保留现场并报告缺口。旧安装、在途日志、档案和运行目录要有有效升级及回退凭据才退役。当前真实环境不在写入范围。不能用移走旧包、让用户手工补齐步骤或转给 Agent 记忆来减行。

### 预计修改与传播

- 直接改动为上述 R01–R11 的旧文件及目标文件。以当前数据估算，若按整段替换折算，旧生产体量 42,797 行，等价新实现暂估 17,630–24,100 行，净减 18,697–25,167 行。达到硬目标须再减少 7,630–14,100 行。实际增删量需扣去保留和纯移动文件，按同一统计方法核对。5,000 行暂无可验证方案。
- 必要装配为根及现有 14 个包的 Cargo 清单、锁文件、构建脚本、模板数据生成源、Forge 分发清单和 `.codex/` 受管镜像。工厂自用更新必须走受管准备入口。旧版工具不能识别新结构时，先以锁定源码构建隔离候选并验证交接，禁止对工厂使用下游 apply。工具与 Hook 日常入口不引入脚本解释器。
- BP 的 4 个私有 Skill 和引用、公共维护手册、`prepare-project.ps1`、`bridgepilot_update.ps1`、`bridgeforge_codex_shared_update.ps1` 对齐新路径与收据。旧 Python 名单脚本在切换期间只负责参数与结果适配，计入交付体量，等全部消费者和安装恢复切换后再按真实升级证据退役。未改变业务语义的 Skill 保持正文。README、INSTALL、项目级 AGENTS 目录图与版本源、架构设计和 CHANGELOG 在实际切换时一并更新。公共区改动仅经模板传播。版本依上次正式发布与候选的实际契约差异判级，未授权 release 不写第四段。
- 本阶段仅新增本记录并更新 `doc/README.md` 与 `doc/0_architecture/TODO-INDEX.md`。后续隔离测试拟放 `scripts/tests/bp-bf-refactor/`，覆盖命令、夹具、对照及故障注入，阶段性新增约 800–1,600 测试行，取得证据后按项目规则清理本次临时测试，长期净增预估为 0。原有内联测试单独盘点，不以清除测试换指标。测试产物仅放 `.runtime/tests/bp-bf-refactor/`，构建输出放 `.build/`。

### 独立复核后的修订

| 断点 | 本方案的处理与验收条件 |
|---|---|
| 旧 BP 更新器先快进，再检查源码 | [旧入口 190–240 行](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/orchestrator/skills/bridgepilot/scripts/bridgepilot_update.ps1#L190) 写死 `source/orchestrator/cli/Cargo.toml`。已取消把该 manifest 上移的设想。保留真实版本源、根 Cargo 锁定构建、包名、两个 bin、能力和安装回执。用未改过的旧脚本对隔离的新版来源演练升级和二次复用。 |
| 工厂位置兼作拒绝下游 apply 的依据 | [模板同步](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/forge/workflow/src/template_sync.rs#L269) 和 [公共产物](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/forge/workflow/src/public_artifacts.rs#L60) 都检查 `source/forge/factory/Cargo.toml`。保留该真实路径，集中源码根识别。拒绝写入只需命中受保护特征，准许工厂操作仍需完整身份。用两份不同路径的工厂样本，核对旧、新工具都不会把其中一份当下游。 |
| 两份锁与现有工具自检 | [Hook 构建脚本](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/forge/hook/build.rs#L4) 现在向上查找锁文件，[Memory 构建](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/scripts/bridgeforge_codex_shared_update.ps1#L2228) 由根清单启动。明确三个公共二进制绑定公共工作区真实锁和源码，工厂与 BP 绑定私有根锁及实际引用的公共源码。分别改动锁、工厂私有文件、公用代码和编译环境，验证失效范围。断开私有源码后独立构建公共样本，不能仅比对环境变量。同步维护手册 runtime-preflight 和现有构建收据的消费者。 |
| Python 名单是安装包的受管资产 | [包校验](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/orchestrator/install/install.rs#L525) 与 [用户 Skill 成员检查](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/orchestrator/install/user_skill.rs#L151) 要求精确资产表。先保留 15 项包与 `bp-git-sync-skill-v1`，原脚本作为兼容调用入口，Rust 负责查询。未来退役需要逐项验证 home 和用户 Skill 归属、旧核心回退与中断重放，无法核实则保留。 |

### 首案的实施顺序与验收集

架构通过后，先固定原版行为，再在隔离目录验证两套 Cargo 清单的可构建性、旧更新器接续和分发源树。若两工作区存在真实不可解的工具限制，保留单根工作区与原可编译投影，先简化四包内部职责，说明设计偏差，不牺牲旧安装路径。阶段 4–5 先测以下三组，再把有效做法用于其余模块。

| 优先验证的完整路径 | 当前生产行 | 目标分配 | 重点看什么 |
|---|---:|---:|---|
| R01 + R03 构建、项目升级与回滚 | 10,270 | 1,800 | 一份资产清单和一次文件事务能否覆盖所有权、来源、只读、恢复和工厂隔离。 |
| R07 原生 Memory 与用户级迁移 | 7,286 | 1,450 | 去掉旧安装分支后，能否保留授权、冲突与中断恢复，消除多套文件和 Git 操作。 |
| R09 的 SQLite 存储部分 | 2,395 | 530 | 一套实体映射能否保住历史、当前状态、索引、事件链和本机边界。 |
| 合计 | 19,951 | 3,780 | 约占原体量 46.6%。若正好用满，其他 22,846 行需压至 6,220 行。 |

每组比较原版与候选的同一输入、退出码、结构化字段、文件写集、哈希及故障恢复。成本按最终维护位置归集，共用代码和过渡代码只计一次。复测包括新增未跟踪文件、迁移到新目录的源代码、SQL、脚本和生成器手写逻辑，复核排版与异常长行。按已通过对照的代码量重算剩余各项所需降幅。若必须删能力、降低保护或突破上限才可继续，列出具体功能、实测行数、替代办法和影响，等用户决定；其余可独立的工作继续。

| 编号 | 关联 | 隔离验收入口与关键断言，均待阶段 3 及以后执行 |
|---|---|---|
| V01 | R02、R03、R11 | 原版及候选 `cargo metadata/build/check --locked`，核对包与二进制、六个入口、版本身份、无窗口、超时、参数与拒绝语义。工厂 template-standard、manifest、factory-version、build-assets、doctor、自检。只读前后快照相同，复用、缓存损坏和来源漂移可区分。 |
| V02 | R01、R03 | 临时 Git 样本执行 init/adopt/update/auto 的计划与受管 apply，覆盖原生发布缺口、修改过的 Skill、项目 Hook、AGENTS 私有区、额外 JSON、并发漂移、目录冲突、回滚和二次零写。核对工厂、用户、项目和私有内容不互相传播。 |
| V03 | R04 | 本地模拟远端及发布平台，普通预检含已有提交、快进冲突、索引异常、受限范围、分叉、部分发布、合并提交、长路径、版本与来源、平台拒绝、未知写入核销。不得访问真实仓库推送端或平台。 |
| V04 | R05、R11 | 合成 Hook 负载和临时项目，覆盖工具前后、编码与指令、路径与边界、状态提示、地图、成本、测试收据、项目自有注册、编辑和暂存差异。核对显式检查、归档和 TODO。桌面打开仅验参数与调用边界，不能冒充真实桌面验证。 |
| V05 | R06 | 临时目录验证首层 keep-、子层同名、配置下载迁移、证据漂移、占用、硬链接、Junction、拒绝权限、恢复冲突、部分删除与预览零写。只删本次隔离样本内已知测试对象。 |
| V06 | R07 | 合成旧安装、假 home 和本地仓，授权允许与拒绝、第三方 Hook 保留、原字节、无变化、并发 pending、冲突决议、漂移、旧日志恢复和真实运行证明缺失。禁止使用真实 Memory 内容和个人配置。 |
| V07 | R08 | 假 RPC 和隔离任务，验证依赖、确认、暂停、观察、归类、active、过期 PID、审批、断连、重复派发、晚到回执、有限窗口、核销与审阅。无真实对话派发、原生定时任务或业务执行。 |
| V08 | R09 | 合成多修订 SQLite 和旧档案，逐修订对照编号、关系、摘要和事件，验证过期 revision、并发写锁、256 MiB 上限、本机隔离、远端分叉、pending、交接和恢复。固定样本比较读写耗时与大小。 |
| V09 | R10 | 隔离 home、工作区与 Skill，旧更新器、新装、同版复用、PE 差异、用户编辑、缺失绑定、模糊项目、选择顺序、能力与版本回退、安装中断、重试与恢复。 |
| V10 | 全部 | 独立审计实际变更与原版行为，清理本次临时测试后复核最终编译、能力、分发、文档、行数和版本。授权内无法验证的真实场景单列。 |

V01–V10 是验收场景组，按实现批次合并执行。八轮上限内预留 BF、BP、整合、独立复核后的修正和最终验证，计数按 confirm 的完整验证闭环执行。

## 一万行以内的架构论证

**结论。** 保留现用功能、在途恢复和数据，值得继续论证的路径是消除同一份事实的多次存储、重复解析和重复决策。四包只解决查找与分发边界。现有证据不足以承诺一万行。下文给出拟议目录、满足上限所需的压缩幅度和保留关键实现时的反例。首案的 17,630–24,100 仍是未经实作的粗估。

### 用什么取代原有层次

外部仍有六个程序。将三类信息各维护一份。源资产和构建证明回答“要交付什么”，项目、文件与进程的观测结果回答“现在是什么”，BP 修订与操作记录回答“谁有权继续、上次做到了哪里”。授权必须独立于派生报告。既有数据仍按各自所有者隔离。

| 日常动作与拟定位的代码 | 可以取消的重复工作 | 仍要写、仍计行的规则 |
|---|---|---|
| 准备、安装、更新 → `forge/factory`、`forge/project` | 直接维护可单独构建的公共工作区。CLI 和项目 Hook 共用一个不可变批次，标明两个程序及各自的来源证明。按源码、锁、平台、环境、配方选批次，按文件摘要验交付。缓存仅另记归属、未完成操作和使用顺序。 | 只坏一个成员时单独重建。工厂、共享缓存、下游的写权限与失败策略各自保留。维护者的未提交源码、显式目标、历史摘要、租用、配额、损坏隔离和旧证明兼容都要处理。 |
| 检查、改文件、安装 BP → `forge/core`、`forge/project`、`orchestrator/install` | 公用的是受限路径、读前快照、变更清单、锁内重算、逐项写后复核和条件回滚。七类内容处理覆盖整文件、AGENTS 双区、Markdown 章节与表格、Hook、Git 属性、忽略规则和缺失才创建。 | 工厂与项目不能互相代写。只读、拒绝、跳过和缺口各有收据。历史退役要有逐项依据。BP 程序切换、用户 Skill 绑定、目录迁移各有提交点。删除不走普通文件覆盖。 |
| 检查与清理 → `forge/checks`、`forge/hooks`、`forge/cleanup` | 同一规则读工作区、暂存区或虚拟编辑输入。命令只解析一次，按事件决定拒绝、提醒或记录。清理按首层 `keep-`、精确保留路径和原生证据生成一次预览。 | 暂存区独有内容、编码优先、跨项目与用户配置保护、Shell 歧义、地图、成本和测试提示不能丢。删除前还要复核证据、占用与对象身份，Junction 只删链接，部分失败按实报告。 |
| 同步与发布 → `forge/core/git.rs`、`forge/git` | 复用进程、远端身份、对象读取和索引快照。发布沿用隔离索引选定范围。Memory 与 BP 只借用底层 Git 读写。 | 普通同步的授权、提交保护和索引恢复独立。发布先核实推送，再走各平台协议。Memory 有文件冲突，BP 有档案祖先、待核销传输和控制权。远端结果未知就核对，不盲重发。 |
| 用户安装与 Memory → `forge/factory/user_migration.rs`、`forge/memory` | 本地、远端、基线、冲突证据统一为已核对的路径和原始字节。一个三方决策生成动作，基线采用不可变快照和原子切换。安装复用上面的文件操作。 | 首次合并、删除冲突、索引排除、第三方 Hook、许可、快照替换、并发 pending、单 worker、健康告警与中断恢复分别验证。工厂迁移不能成为公共工具的运行时依赖。 |
| 任务与执行 → `orchestrator/tasks.rs`、`run/` | 69 个命令名中 66 个现行动作归为查询、外部核对、本机管理、状态变更、客户端交接、执行、同步移交、安装恢复、打包九组，另 3 个只报退役。八种外部操作共用意图、已尝试、观察到结果或未知的记录方式。 | 同一任务能提醒、能观察、获准派发是三个判定。13 种 RPC 仍需相应回执。保留独立 worker、进程出生身份、单写者、审批和暂停。下载、接管、继续执行也分开。 |
| 档案与换机 → `orchestrator/archive`、`transfer` | 用同一份实体变更读出当前与历史状态。远端在线格式以现用单 SQLite 快照为中心。先改直接读表的消费者，再评估消除双写。 | 永久号、旧字节、事件链、授权、修订比较、双祖先、控制权代际、本机隔离、旧格式导入和回退都保留。 |

**公用代码只下沉到调用者能共同依赖的层。** BP 只依赖 Forge core。core 不知道模板、BP 档案或 Memory 的业务含义。只允许调用方提交自己核实的写集，禁止共用一个全局日志、规则语言或通用调度器。项目维护的宏、SQL、配置逻辑、引导脚本和兼容入口都计一次，禁止以生成资产或外部工具转移行数。

**依赖修订。** 包的依赖只允许 `factory → BF 公共库 → core`、`factory → core` 和 `BP → core`。原图中的 `cleanup/windows.rs` 只负责清理专有操作。以下三条约束来自第二次独立复核，已回填目录图。

1. [运行目录迁移](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/forge/core/src/artifact_migration.rs#L40)取 Windows 文件身份，原来直接调用[清理实现](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/forge/core/src/artifact_cleanup.rs#L767)。把卷号与文件号读取留在 `core/file_identity.rs`，两边依赖它。锁定、权限、硬链接、Junction 和删除仍在清理模块。
2. [旧构建枚举](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/forge/core/src/artifact_migration.rs#L145)依赖缓存证据，当前工厂经 [factory_runtime](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/forge/factory/src/factory_runtime.rs#L86) 消费。将这部分编排放在 `factory/legacy_build.rs`。公共检查仍需识别旧测试产物，不能一并移入工厂。core 不反向引用缓存、CLI 或工厂。
3. BP 的[安装](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/orchestrator/install/configuration.rs#L53)和[打包](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/orchestrator/install/release.rs#L3)仍需来源识别、产品版本与发布计划数据。保留最小的 `core/product_manifest.rs` 和 `core/release_contract.rs`，平台发布和凭据处理不下沉。旧 Memory 引导从根清单构建的问题仍按首案的双锁验收项处理。

**外部工具能做的事有边界。** [Cargo 工作区](https://doc.rust-lang.org/cargo/reference/workspaces.html)支持指定成员、排除项和工作区归属。双工作区仍需实证两份锁、旧构建入口和公共投影都成立。[Git read-tree](https://git-scm.com/docs/git-read-tree) 已在[发布范围实现](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/forge/workflow/src/native_release_scope.rs#L143)中使用，不能再计作新节省。[Git update-ref](https://git-scm.com/docs/git-update-ref) 可按旧对象核对本地引用，远端成功仍需独立证据。[SQLite 事务](https://www.sqlite.org/lang_transaction.html)的错误可能只撤销当前语句，失败分支必须明确结束事务。

### 档案瘦身的具体障碍

当前[读取和双写位置](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/orchestrator/storage/database.rs#L139)分别为 139–151、244–256 行。[历史读取器](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/orchestrator/storage/database/history.rs#L103)已能按修订取出八类状态。[永久号验证](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/orchestrator/storage/database/entities.rs#L552)按每个任务首次非删除修订、ID 排序核对连续编号。可推演从 16 张表收敛到 5 张，即 `archive_meta`、`revisions`、`history_entities`、`task_events`、`local_records`。用修订可空列保存旧字节，从全史推导编号，保留历史删除标记。这里只论证表示方式，没有预扣 11 张表的代码量。

1. [事件表](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/orchestrator/storage/events.rs#L9)现在外键引用 `tasks`。若取消当前实体表，必须用等价检查覆盖每次写入、导入、回放、损坏和并发失败。依赖顺序、运行序号唯一性及其他外键逐项对照。做不到就保留必要的实体表。
2. [旧库校验器](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/orchestrator/storage/database/schema.rs#L44)拒绝缺表、额外视图和触发器。[旧项目选择器](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/orchestrator/skills/bridgepilot-git-sync/scripts/list_projects.py#L46)直接查表。同名视图不能兼容旧安装。先让读取方具备新旧格式能力并保留旧文件结构。所有仍需回退的核心能读新档，或已能无损导回同一最新修订之后，才可切换。禁止用过期备份回滚业务数据。
3. [状态查询](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/orchestrator/storage/store.rs#L502)在同一事务读快照和 `task_numbers`。先在同一读快照内按全史推导永久号，和原表逐号核对，不能只给当前活跃任务重排。[旧修订验证](https://github.com/freakybridge/BridgePilot/blob/e91fe4375bc700789f77a89383887353de8c77b4/source/orchestrator/storage/database.rs#L183)以保留的原始字节算摘要，重新序列化不能代替旧证据。
4. 每个修订的实体、永久号、逻辑摘要和事件链要与原版一致。原始字节、分叉拒绝、待核销、单机控制权、共享快照无本机内容、256 MiB 上限及典型和长历史读写性能同时过关。双格式并存期的解码和恢复成本仍计入 BP。

### 一万行需要什么条件

以原版每个有效生产行只归属一栏，按下文区间逐行复点。**候选 D** 为未见现行消费者、依赖退役路径或固定参数使其不可达的片段，全部扣除是乐观假设。**迁移 H** 只单列 R07 旧状态 463、旧 Hook 146、用户退役与旧日志 692 行，当前按全额保留。其他迁移仍在样本或其余代码中。**样本 S** 选取有明确协议、复杂规则或恢复责任的完整文件和片段。**其余 R** 是余下全部生产行，包含同样困难的代码。这是目的抽样，不能推断平均压缩率。

四栏满足 `现状 = D + H + S + R`。右三列按每组 `H + 向上取整(S × 保留比例) + 向上取整(R × 20%)` 后合计。先假设其余代码都能缩到五分之一，倒推样本最多能保留多少，再用三分之一和 40% 检查敏感性。**比例是检验上限的假设，无实测压缩率支持。** 任何候选保留、新增的兼容或共用实现均要回填对应组，不能漏记。跨组可调剂。

| 归属 | 现状 | 候选 D | 迁移 H | 样本 S | 其余 R | S 留 30% | S 留 1/3 | S 留 40% |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| BF 构建与项目升级 R01/03 | 10,270 | 3,277 | 0 | 2,574 | 4,419 | 1,657 | 1,742 | 1,914 |
| 共用基础与入口 R02/11 | 2,780 | 686 | 0 | 1,023 | 1,071 | 522 | 556 | 625 |
| Git 与发布 R04 | 3,278 | 0 | 0 | 1,182 | 2,096 | 775 | 814 | 893 |
| 检查与 Hook R05 | 6,132 | 381 | 0 | 2,831 | 2,920 | 1,434 | 1,528 | 1,717 |
| 清理与迁移 R06 | 1,640 | 83 | 0 | 536 | 1,021 | 366 | 384 | 420 |
| Memory 与用户安装 R07 | 7,286 | 859 | 1,301 | 2,275 | 2,851 | 2,555 | 2,631 | 2,782 |
| BP 总管 R08/09/10 | 11,411 | 61 | 0 | 3,729 | 7,621 | 2,644 | 2,768 | 3,017 |
| **合计** | **42,797** | **5,347** | **1,301** | **14,150** | **21,999** | **9,953** | **10,423** | **11,368** |

**当前环境。** 原版扣尽候选仍有 37,450 行。若样本仅减半，14,150 行占去 7,075，剩余 23,300 行仅容纳 2,925。扣完单列迁移，另 21,999 行只可留 1,624。若这 21,999 行改为保留 20%，分组取整后占 4,404，样本最多 4,295 行，约 30.35%。30% 情景的 9,953 仅余 47 行。任何一项净增加 48 行且无别处补偿即超标。

**将来完成迁移。** 只有旧事务全核销、每台相关设备及项目切换、授权和基线等证据都能接续，才可讨论去掉 H。只扣 H 得到 36,149 行，三列分别为 8,652、9,122、10,067。即使不留 H，按 40% 和 20% 仍超标。5,000 行下若样本留三分之一，分组占 4,718，给其余全部职责只剩 282 行，未找到等价路径。

### 哪些地方会让 9,953 失效

分别把下列片段从 S、R 抽出，按原体量保留，其他条件不动，重新分组取整。每行独立计算，不累加。估算已给足 D 全部退役的好处。

| 只改一项假设 | 保持原样的 S / R | 整体行数（含 H） | 要进一万行还缺什么 |
|---|---:|---:|---|
| 六份脚本除 D、H 外照旧 | 662 / 810 | 11,065 | 必须净省 1,065。旧 BP 更新器在新工具出现前负责固定来源、快进和锁定构建。用户迁移可复用已证明的本机工具。独立工作树入口仍须在原条件下可用。移入 Rust 的同等逻辑一并算回。 |
| Hook 的 Shell、guards、项目地图和两个成本模块照旧 | 1,900 / 0 | 11,283 | 必须净省 1,283。仅删除旧布局配置无效。要验证命令解析、输入快照和地图遍历能否真正共享。 |
| 清理核心 `core/artifact_cleanup` 保留现役段 | 417 / 484 | 10,632 | 必须净省 632。单是现有第 614 行至末尾已 417 行，超出整组 366。不得靠绕过文件身份、锁、权限和链接保护填差额。 |
| BP 任务、RPC、归类、进程归属与调度五个文件保留现役段 | 1,645 / 1,258 | 12,111 | 必须净省 2,111。五文件已有 2,903 行，超过 BP 全部 2,644 行。即使去掉实体表，仍得重做执行循环和权限判断。 |

因此改目录、删除闲置代码或只重写前三大模块都不充分。原来的三组验证继续保留，但另加上述四种反例作早期判据。任何原型都要计入其专用入口、共用代码增量、失败恢复和仍在用的旧路径。只测顺利路径、把待完成职责按零算，均不能证明达标。

**最有区分力的指标是净省多少。** 只让 `core/{file_lock,json,managed_paths,persistence,process,process_tree}` 六个文件保持原体量，已经有 688 行，超过共用基础和入口合计 522 行。按相同办法复算为 10,435 行。把全部重复逻辑下沉到 core 仍会占预算，只有原调用方减少的总量超过新增共用实现才产生净节省。

**评审建议。** 完整功能下，最值得保留的是同一份构建批次、同一套文件操作与同一份实体变更。最不可靠的是寄希望于所有领域同时缩到 20%～30%。把尚未找到替代机制的改动列为假设，保留旧安装链和一万行上限。暂不建议按 9,953 行作出实施承诺。

### 复算依据

<details>
<summary>展开核对候选、迁移和样本的全部源文件区间</summary>

路径简写沿用原文件清单。P 代表 `scripts/bridgeforge_codex_shared_update.ps1`，W 代表 `templates/skills/create-worktree/scripts/create_worktree.ps1`，U 代表 `BP/skills/bridgepilot/scripts/bridgepilot_update.ps1`。数字均指原始物理行，含首尾，后缀 `+` 到文件尾，无行号取整文件。行数仍扣空行、整行注释和内联测试。

**候选 D。** 第一轮 3,942 已包含在内。增加旧基线 495、构建 439、入口 7、布局检查 381 和清理 83。R05 的工作区、索引和编辑入口都走固定配置，`.gitignore` 检查仍使用通配符。R06 唯一生产策略构造只填 keep 和 witnesses。公开接口、旧工具和安装消费者仍需逐个核实。

- R01 约 2,838 行 · `workflow/project_sync:19–92,164–186,241–538,543–1487,1533–2157 · workflow/config_retirement · workflow/source_retirement · skeleton/project_hooks · skeleton/baseline:17–97,129–149,596–691,838–841,933+`。
- R03 约 439 行 · `core/artifact_cache:23–115,594–619,732–753 · core/runtime:343+,180–184 · core/generated_assets:113–135,66–87 · core/build_inputs:44–54,95–97,133–142,166+ · core/template_standard:12+`。
- R02 约 686 行 · `core/process_activity:4–11 · core/process_context · core/repository`。
- R05 约 381 行 · `checks/artifact_layout:125–218,316–323,404–420,433–597,635–653,737–739,742–753,918–926,930–936,976–986,989–995,1006–1010,1051–1068,1093–1106`。
- R06 约 83 行 · `core/artifact_cleanup:132,134–135,157–171,178–233,600,310–313 · core/artifact_paths:102–106 · core/artifact_migration:195–198`。
- BP 约 61 行 · `BP/storage/migration:345–399 · BP/storage/database:372–374 · BP/execution/codex:422–424`。
- R07 约 859 行 · `P:50–57,240–267,367–379,402–475,513–629,1514–1528,1532–1540,1542–1571,1632–1685,1723–1740,1848–1862,1864–2013,2015–2056,2076–2089,133–148,150–165,184–209,972–978,1277–1298,1300–1313,1687–1721,1797–1817,1819–1837,1839–1846,2058–2074 · memory/lib:134–152,419–422,701–718 · memory/ownership:482–498 · memory/remote:840–863,951–957`。

**单列迁移 H。**

- `memory/worker:134–195 · memory/migration:1–401 · cli/memory_commands:129–134,390–392,399–403,486–489,235–251 · memory/user_config:196–269,276–294,319–358 · P:477–491,631–709,769–942,1033–1052,1087–1102,1127–1233,1240–1247,1251–1275,1315–1347,1399–1454,1455–1464,1466–1481,1742–1795,2127–2176,2187–2217,2308–2315,2323–2325`。

**样本 S。**

- 构建与项目升级 · `skeleton/attributes · core/managed_markdown · skeleton/content · workflow/template_sync · factory/factory_runtime · workflow/project_sync:2170+ · core/artifact_cache:388–555,922–1079,1097–1278 · core/generated_assets:168+ · core/runtime:223–331`。
- 共享与入口 · `core/managed_paths · core/process · core/process_tree · core/persistence · core/file_lock · core/json · W`。
- Git 与发布 · `workflow/git_sync_preflight · workflow/native_release_github · workflow/native_release_gitlab · workflow/native_release_scope · workflow/git_sync:208–290,320–340 · workflow/native_release:284–355,424–487`。
- 检查与 Hook · `hook/guards · hook/shell · hook/project_map · core/high_cost · core/high_cost_windows · checks/todo · checks/instructions · checks/encoding`。
- 清理与迁移 · `core/artifact_cleanup:614+ · core/artifact_migration:13–144`。
- Memory 与用户安装 · `memory/background · memory/lib:157–250,267–339,450–551,608–700,719–849,907–1026,1043–1090,1214–1349 · memory/remote:99–121,363–396,484–501,518–740,763–839,864–950 · memory/user_config:32–195,387–456 · memory/ownership:281–350,499–535 · memory/worker:81–133,196–225,239–327,337–398,465–498 · cli/memory_commands:329–389,409–485,510–684 · P:2218–2303`。
- BP 总管 · `BP/tasks/custody · BP/tasks/domain · BP/tasks/lib · BP/tasks/tracking · BP/tasks/wakeup · BP/execution/owned · BP/execution/grouping · BP/execution/review · BP/execution/repository · BP/storage/events · BP/install/configuration · BP/install/environment · BP/install/pe_equivalence · BP/install/release · BP/install/versions · U · BP/execution/codex:1–210,241–421,1016–1148 · BP/transfer/sync:355–659 · BP/transfer/handoff:22–93,321–484`。

R 为原生产全集扣去 D、H、S 的差集。脚本反例取所有六个 `.ps1` / `.py`，Hook 反例取 `hook/{shell,guards,project_map}` 和 `core/{high_cost,high_cost_windows}`，BP 反例取 `BP/tasks/domain` 和 `BP/execution/{codex,grouping,owned,scheduler}`。三份集合和清理反例均按各自 D、H 扣除后计算。

</details>

## 2026-12-13 架构评审接续

**当时停在阶段 2。** 用户在首次评审明确“先不实施，进一步论证一万行以内的架构”。补充论证只改本记录。保留原始目标和功能边界，不把任何倒推值当作开发承诺。按用户的这项决定，尚未进入阶段 3。

- 阶段 1 已静态调查，阶段 2 记录首案、复议与可证伪条件。当前仅本记录、文档索引和 TODO 总表有本地变更，未改生产、测试、模板、配置、版本、用户安装或下游，未提交、推送或发布。
- `main@e91fe437`。受管 `check todo --root .` 返回 58 条、0 错误，TODO-058 进行中。`check project-structure --root .` 返回 0 错误和 46 条提示，其中 29 条归档候选、17 条排除目录。本轮未处理归档。
- 原版 `cargo metadata --locked --offline --manifest-path Cargo.toml --format-version 1 --no-deps` 核对 14 包和 6 个二进制。两次独立复核已纳入前文。复议逐行复点 144 个文件，D、H、S 无重叠，七组及三档加总和前四项反例相符。共用基础反例由主对话复算。候选的外部使用仍未知。四包编译、数据格式迁移、功能等价、真实运行与行数全部未验证。
- 同一对话 Persistent 已核实，累计使用 4/6 名子 Agent，复议复用原四名。完整实现验证为 0/8 轮。已观察启动、分工和按用户决定停在评审，未验证端到端交付。整包时间与 token 仍为预估，无在途构建、委派或后台任务。
- 仅在用户另行允许实施后，才进入原版对照和隔离验证。接续核对模式、预算、仓库状态和原版变动。优先验证原版升级回退、BP 未知核销和 Windows 清理，再用相同样本比较实际代码量。若要求删功能、降低保护或放宽一万上限，须另作决定。

</details>
