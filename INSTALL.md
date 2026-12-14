# 安装、升级与恢复

使用 Windows x64、Git、Codex、Rust/Cargo 1.88 或更高版本。编译语法库需要可用的 MSVC C/C++ 构建工具和 Windows SDK。首次构建需要锁文件中列出的依赖，下载就绪后可加 `--offline`。不要使用旧命令或旧成品替代构建失败的程序。

## 选择入口

| 目的 | 从哪里开始 |
|---|---|
| 批量维护多个项目，安装两个 BP 私有 Skill | [BP 批量维护](#bp-批量维护) |
| 新建、接入或升级单个项目 | [BF 项目安装和升级](#bf-项目安装和升级) |
| 更换电脑或安装用户偏好 | [BF 个人环境](#bf-个人环境) |
| 多电脑共享 Memory | [开启共享](#开启共享) |
| 开发本仓库 | [工厂自用](#工厂自用) |

## 准备 BF

从经过核实的官方源码检出根操作。正式使用时以 `https://github.com/freakybridge/BridgePilot.git` 的干净 main 为准，核实唯一 origin、真实根和完整提交，获取更新只允许安全快进。首次检出见下方 BP 安装步骤。独立使用 BF 无需安装 BP 私有 Skill。开发验证可用本仓已审工作区，必须注明尚未发布。

```powershell
cargo build --locked --release --manifest-path Cargo.toml --target-dir .build/bridgeforge/cargo -p bridgeforge
if ($LASTEXITCODE -ne 0) { throw 'BF build failed' }
```

从源码根调用程序时直接写出可执行文件路径，避免用变量作为命令名触发写入保护。根 VERSION 也参与编译身份核对。保持安装器、`guard_writes.exe`、`cleanup.exe` 和 `sync_memory.exe` 同批构建并在同一输出目录。只运行可信来源的程序。安装器从当前源码核对清单、锁、模板和构建标识，不能替代对来源仓库及构建机的信任。预览只使用已经准备好的输入，不顺带安装、构建、联网或改写文件。

## BF 项目安装和升级

1. 先确认目标是单独的正式 Git 根。全新项目按授权先创建仓库。确认项目名称、代码目录、原生版本、构建和发布依据。在项目自己的 INSTALL.md 记录实际命令。初始化业务工程和迁移特殊资料由 Agent 按授权完成。下列命令均在 BF 源码根执行。
2. 运行预览。输出的 `changes` 列出创建、替换和退役，`gaps` 列出不能自动处置的文件。同时查看 `review`、`kept`、`blocked` 和 `empty`，按[历史资产处理](#历史资产处理)核实。只要求预览时止于此。

```powershell
$project = 'D:\Work\Example'
$plan = & .\.build\bridgeforge\cargo\release\install.exe --project $project --dry-run | ConvertFrom-Json
if ($LASTEXITCODE -ne 0 -or $plan.gaps.Count) { throw 'Review project gaps first' }
$plan.changes
```

3. 已有项目安装或升级授权且已核实预览时，使用同一来源、目标和预览指纹。

```powershell
& .\.build\bridgeforge\cargo\release\install.exe --project $project --apply $plan.fingerprint
if ($LASTEXITCODE -ne 0) { throw 'Check backup and local state' }
& .\.build\bridgeforge\cargo\release\install.exe --project $project --check
```

4. 打开新 Codex 会话确认项目指令、Skill 来源和 Hook 注册。公共工具位于 `.deps/bridgeforge/bin/`，不复制工厂或 Rust 工具源码。换机或干净克隆后再次执行升级以恢复未纳入 Git 的成品。业务 Hook、Skill、源码、文档及 AGENTS 项目区归项目所有。确认本机完整安装时也执行[个人环境](#bf-个人环境)步骤，该步骤每台电脑执行一次。
5. 旧项目首次升级会按已核实摘要退役公共源码副本及旧公共入口。有旧运行资料时先看[旧版运行目录升级](#旧版运行目录升级)。新旧目标并存、额外 JSON、同名私有文件或未知修改先保留并解决来源。项目独有的原生发布声明保留，切换到项目自己的 Git、版本和构建流程。清单之外的 Git Hook、业务注册和项目资产保持原位。
6. 使用 `$cleanup preview` 复核成品和调用链。运行目录首层只保留用户指定的 `keep-` 项，`.deps/` 全部保留，`.build/` 需要明确列出当前成品。执行清理前先安全保存仍要使用的升级备份。

## 历史资产处理

适用于 BF 的 `--project`、`--user` 和 `--factory`，每个目标独立预览和应用，同版本也检查。BP 私有入口和旧清单由下文的 BP 安装命令处理。升级不调用普通 `cleanup`。

1. 升级默认清理已淘汰的骨架资产，无须额外开关。CLI 只在当前安装范围内核对[退役清单](source/forge/installer/assets.toml)中的指定路径及原版摘要。BF 的 `changes` 中，`action=retire` 是删除清单，`reason=obsolete` 表示已淘汰原版，`reason=approved` 表示本次明确同意退役。另见 `empty` 中安排移除的空目录。
2. 原版自动退役，修改过或无法确认原版的候选进入 `review`。只问“退役 / 保留”，未答保留并报告待处理，下次升级重新判断。匹配历史文本时兼容 UTF-8 有无 BOM 和 LF、CRLF 换行，写入前仍核对原始字节。不能仅凭 `settings.json` 这样的通用文件名认定归属。当前骨架、未登记的个人文件和原生 Memory 不参与退役。占用、链接等受阻项列在 `blocked`，不得强行删除。
3. 清理不分析调用关系。外部脚本或旧会话若仍调用已淘汰的文件，升级后可能找不到原路径。安装器不代改外部调用，旧参数 `--references-reviewed` 不影响清单。普通清理的进程保护、Memory 的计划任务管理和安装时对现行 Hook 的合并校验保持不变。
4. 选择标识是 `review` 返回的相对路径。仅原样逐项传入 `--retire` 或 `--preserve`，现存的配对程序和收据一起选择。加上选择重新预览，核对 `evidence`、批准项、变化和最新指纹。下面的例子仅适用于预览已列出对应路径，且用户已明确选择退役的情形。

```powershell
$target = @('--project', $project)
$before = & .\.build\bridgeforge\cargo\release\install.exe @target --dry-run | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'Review project gaps first' }
$before.review
$old = '.runtime/bridgeforge-codex/release-preparation/old.txt'
if ($old -cnotin $before.review.PSObject.Properties.Name) { throw 'No such pending item' }
$choice = @('--retire', $old)
$after = & .\.build\bridgeforge\cargo\release\install.exe @target @choice --dry-run | ConvertFrom-Json
if ($LASTEXITCODE -ne 0 -or $before.evidence -ne $after.evidence) { throw 'Review changed inputs' }
$after.changes
$after.approved
```

5. 核对上一步结果后执行应用。没有人工决定时省略选择参数，使用此次无选择预览的指纹。最终检查去掉已消费的选择，保留其他参数。

```powershell
& .\.build\bridgeforge\cargo\release\install.exe @target @choice --apply $after.fingerprint
if ($LASTEXITCODE -ne 0) { throw 'Check recovery before continuing' }
& .\.build\bridgeforge\cargo\release\install.exe @target --check
if ($LASTEXITCODE -ne 0) { throw 'Target not current' }
```

6. 分开报告安装和清理。安装看 `install_status`，清理看 `cleanup_status`。后者的 `clean` 表示无需处理，`completed` 表示本次处理完毕，`pending` 可能仍有待执行、未答或受阻项，`failed` 表示执行失败。先核对退出码及 `gaps`，不能只看 `current`。通过 `changes`、`empty` 和 `approved` 区分自动与批准的退役。`--check` 不带本次选择，会重新列出保留项，同批按应用结果汇报。发现新增问题或旧目录再生要报告，不循环删除。

升级保留决定不改变普通 `$cleanup` 的范围。它会清除新旧 `.runtime/` 骨架运行产物，包括已结束事务的恢复副本。需要继续留存的资料先由用户安排保存。工具与安装依据由受管文件、原生清单和工具摘要提供，清空后无须手工补回旧锁、目录或备份。运行中的事务应先完成或恢复。

## 旧版运行目录升级

只有用户指定的两个旧目录参与迁移。先确认 `.runtime/config`、`.runtime/download` 的读写方均已改用 `keep-config`、`keep-download`。新旧并存、来源不明、目录链接或项目仍使用旧路径时保留现场。清理器遇到这两个旧目录会停止。

在安装或升级已获授权且包含迁移时，为原来的预览、应用和检查命令都加上 `--migrate-runtime`。逐项核对预览的 `moves`、`changes` 与 `gaps`，再使用本次预览指纹。示例只执行预览。

```powershell
& .\.build\bridgeforge\cargo\release\install.exe --project $project --migrate-runtime --dry-run
```

下游有旧目录但未选择迁移时会报告缺口。工厂的 `--factory` 默认只同步自用骨架，额外选择迁移才会处理本机资料。安装器最后才在同一父目录中改名，保留原文件和空目录。迁移失败时按原目录身份尝试回退。中断后以恢复清单和真实目录身份为准，禁止合并同名目录或覆盖新产生的数据。

## BF 个人环境

BP 升级每批维护一次当前用户的个人环境，包括指定单个项目时。目标为 `CODEX_HOME`，未设置时为 `%USERPROFILE%\.codex`。除补装或更新 `bridgeforge/bin/sync_memory.exe` 和摘要外，BP 还用 [个人偏好模板](source/forge/installer/user-agents.md) 统一用户级 `AGENTS.md`。缺失时创建，内容一致时不重写。**空文件和自定义内容都会被整份覆盖，不留副本。** 如需长期统一调整风格，请修改模板。

以下为 BP 使用的命令。只读预览止于第一步。单独使用 BF 且希望保留已有偏好时，在三步中都省略 `--replace-preferences`。只升级项目骨架时使用 `--project`。

```powershell
$userPlan = & .\.build\bridgeforge\cargo\release\install.exe --user --replace-preferences --dry-run | ConvertFrom-Json
if ($LASTEXITCODE -ne 0 -or $userPlan.gaps.Count) { throw 'Review profile gaps first' }
$userPlan.changes
```

核对目标、删除清单及[用户级恢复限制](#恢复与换机)后继续。

```powershell
& .\.build\bridgeforge\cargo\release\install.exe --user --replace-preferences --apply $userPlan.fingerprint
if ($LASTEXITCODE -ne 0) { throw 'User install failed' }
& .\.build\bridgeforge\cargo\release\install.exe --user --replace-preferences --check
```

按[历史资产处理](#历史资产处理)核对删除清单。个人环境检查失败时停止依赖操作。单独安装 BF 到此结束。**BP 安装和升级还要执行下一节，每台电脑每批一次。** 不从旧版总管迁移授权，不改业务 Hook。

### 开启共享

每台电脑都要安装上述组件并单独授权。仅限用户明确允许向该私有仓库传送两代原生 Memory 目录中的可共享文件。同步内容可能包含工作资料。使用已登录 github.com 的 GitHub CLI、Git 和用户确认的私有 `<owner>/bridgeforge-codex-memories` 仓库，使用 main。请勿把凭据写进参数或仓库。所有设备切换前先停用旧同步器，保留原有数据和远端历史。核对未运行旧 worker、旧用户 Hook 或第三方同步程序。

**BP 默认开启，每 15 分钟同步一次。** 在已核实的专用源码根运行下列预览。程序核对 BP Skill、BF 同批成品、安装摘要与构建身份。只读预览和检查不联网、不写入，不能证明远端可用。

```powershell
& .\.build\bridgepilot\cargo\release\bridgepilot-maintenance.exe memory --dry-run
if ($LASTEXITCODE) { throw 'Memory preview failed' }
```

根据 `memory.authorization` 选择一次操作。

1. `unconfigured` 或 `manual` 且没有已核实的任务时，先确认私有仓库和本机持续双向传输授权。可用 `gh api user --jq .login` 建议 OWNER，不自动建仓。授权后执行 `& .\.build\bridgepilot\cargo\release\bridgepilot-maintenance.exe memory --owner OWNER --accept-share`。设备名默认用计算机名，格式不符时自动派生。重名时用 `--device PC02` 指定唯一标识。未获授权时不传输，报告待授权。
2. `automatic` 或 `manual` 且已有匹配任务时执行 `& .\.build\bridgepilot\cargo\release\bridgepilot-maintenance.exe memory`。自动模式会补建丢失的任务。先验证私有仓库可写和首轮同步结果，再注册或复用任务。工具记录 Git 和 gh 的绝对路径，失效时由升级重新查找。同名任务配置不符、设备绑定异常或旧触发器仍在时停止并核对。
3. `disabled` 保持关闭。用户主动撤回后，必须重新明确授权才能用下方 BF 的 `enable` 恢复原绑定。更换仓库或扩大共享范围需另获授权。

检查退出码。失败时保留现场，冲突按下文处理后重跑 `& .\.build\bridgepilot\cargo\release\bridgepilot-maintenance.exe memory`。最后执行 `& .\.build\bridgepilot\cargo\release\bridgepilot-maintenance.exe memory --check`，仅退出码为零且 `ready=true` 表示同步已核实、任务配置已就绪。`memory.state.last_scheduled` 是最近一次后台入口成功时间（Unix 秒），为空表示尚无成功记录。安装完成时无需等待下一个周期，不能将任务注册当作后台已运行。未就绪时分别报告安装结果与共享状态。

**单独使用 BF 或处理冲突**时，先切到已核实的 Codex 用户目录。以下手动启用步骤供单独使用 BF 的用户执行，BP 已授权设备不要重复执行。

```powershell
$homeDir = if ($env:CODEX_HOME) { $env:CODEX_HOME } else { Join-Path $env:USERPROFILE '.codex' }
Set-Location -LiteralPath $homeDir -ErrorAction Stop
& .\bridgeforge\bin\sync_memory.exe enable --owner OWNER --device PC01 --accept-share | Out-String
if ($LASTEXITCODE -ne 0) { throw 'Memory enable failed' }
& .\bridgeforge\bin\sync_memory.exe run | Out-String
if ($LASTEXITCODE -ne 0) { throw 'Memory sync failed' }
& .\bridgeforge\bin\sync_memory.exe status | Out-String
```

更换 OWNER 与设备标识。每台使用唯一标识，只用字母、数字和连字符。每一步检查退出码与回执，失败不继续。两边已有不同数据时，先按 `conflicts/<id>/paths.json` 逐项核对 local 与 remote 两份，取得用户选择后执行 `resolve --conflict-id <id> --choose <相对路径>=local` 或 `=remote`，每个冲突路径恰选一次。远端或本机变动时重读最新冲突。不要手工改写索引或同步状态。

首轮通过且用户明确同意定时同步后，在每台电脑的同一用户目录下运行 `& .\bridgeforge\bin\sync_memory.exe schedule | Out-String`。利用 [Windows 任务计划](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks-create) 为当前交互用户注册每 15 分钟一次的任务。机器须处于登录和可联网状态，任务通过已安装程序的路径定位配置目录，检查机器和授权绑定，运行账户要能访问 Git 与 gh。用 `schtasks.exe /Query /TN BridgeForge-Memory-PC01 /XML` 核对实际程序、`scheduled` 参数、账户和 15 分钟周期，再观察真实运行后的状态。禁止覆盖同名陌生任务。`disable` 撤回同步授权，停用后核对并从任务计划程序中删除对应条目。

状态与恢复资料位于用户目录的 `bridgeforge/memory/` 下。无网络时保留本地数据，下轮重试。`status` 查看本机最近结果、已核实提交及各设备最近上传时间。只更新本地状态、未上传的设备不会改变远端记录。完整约束见[同步设计](doc/0_architecture/design/codex-native-memory-sync.md)。

## 工厂自用

开发仓库只用 `--factory`，禁止 `--project` 指回本仓。先按[准备 BF](#准备-bf)构建，然后分步执行预览、已授权的应用和只读核验。与下游共用模板，工具部署在 `.build/bridgeforge/bin/`。不安装个人入口，不执行 Memory 同步。

```powershell
$plan = & .\.build\bridgeforge\cargo\release\install.exe --factory --dry-run | ConvertFrom-Json
if ($LASTEXITCODE -ne 0 -or $plan.gaps.Count) { throw 'Review factory gaps first' }
$plan.changes
```

```powershell
& .\.build\bridgeforge\cargo\release\install.exe --factory --apply $plan.fingerprint
if ($LASTEXITCODE -ne 0) { throw 'Factory update failed' }
& .\.build\bridgeforge\cargo\release\install.exe --factory --check
```

预览与检查不写入。内容一致时即使传 `--apply` 也不创建锁或新备份。`--check` 对缺少、漂移或不明确的目标返回非零。`tools.sha256` 只保存已装程序摘要，用于识别本机成品。不能把相同文件名当作相同来源。用摘要核对 `guard_writes.exe` 后，`--identity` 输出构建指纹及采用的 BP 版本，供下游核对组合版本的第四段。

## 恢复与换机

**用户级安装完成后不保存恢复副本。** BP 私有 Skill 和 BF 用户级工具更新时，仅在内存中保存本次写入前的内容。命令执行失败会尝试回滚，外部并发改动不会被旧内容覆盖。成功后不能通过安装器撤销。进程被强制终止或断电会丢失内存中的回滚数据，应重新预览并核对差异。用户级 `backup` 为 `null`。此规则不改变 Memory 共享自己的冲突处理与恢复数据。

- BP 处理 `bridgepilot/`，BF 处理 `bridgeforge/install/`。两者按各自的恢复清单、登记路径和文件摘要核验历史安装副本，退役符合条件的副本、空闲旧安装锁和可确认的空目录。缺件、混入其他文件、修改、联接和占用会阻止相应操作。新安装在 `bridgeforge/` 内使用关闭时删除的临时锁。
- 默认用户目录为 `%USERPROFILE%\.codex` 时，BF 还检查主目录的 `.bridgeforge-codex`、`bridgeforge-source`、`.bridgeforge-source`。主目录项在删除清单和选择中以 `~/` 开头。仓库及未确认归属的文件不会自动删除。自定义 `CODEX_HOME` 时不扩展到其父目录。现行专用检出 `bridgeforge/source/` 与 `bridgeforge/bin/`、`bridgeforge/memory/` 分开保护。
- 通用的 `bin`、`scripts`、`.cache` 和 `backups` 仅在能核实旧资产且清理后为空时退役。`moves` 中 `link=true` 表示登记过的失效目录联接。只移除联接本身，不遍历目标。目标仍存在、目标无法核实或临时路径冲突时保留并报告。

**项目和工厂安装**在写入前将被替换和删除的文件及 `restore.json` 保存到目标的 `.runtime/bridgeforge/install/backup-*`。命令失败先读回状态，核对自动回滚是否完整。若进程中断，用该次备份中的文件路径、改前和改后哈希逐个比对。只有仍等于该次写入结果的文件才可在授权后还原，创建项只删除本次创建且未再变动的文件。遇到并发改动保留现场。不要整体回滚 Git、覆盖其他用户文件或修改权限。

换机从已核实源码重新安装所需组件。恢复自有配置，在本机 Codex 中打开目标项目，逐仓预览后补齐本地工具。个人 Memory 共享须重新核对仓库、设备、授权和本机任务。旧版的项目管理、调度和用户档案不自动导入。

## BP 批量维护

BP 使用两个私有 Skill。批量工作从允许访问这批项目的主对话发起。若当前控制对话绑定其他项目且项目 Hook 禁止跨仓写入，先保留受阻项，切勿停用保护或绕过平台审批。需要 Windows、Git、Codex、Rust/Cargo 1.88+ 和一个独立的官方源码检出。开发仓库和正在使用的专用检出分开。所有 BP 命令均从这个专用检出的真实 Git 根运行。

### 安装和恢复

1. 如果使用过旧版总管，先核对在途任务。新版本不接管旧任务、数据库、心跳或安装目录。先经用户授权备份并移出旧用户级 `bridgepilot`、`bridgepilot-update`、`bridgepilot-git-sync`、`bridgepilot-cleanup` Skill 目录，逐个核对确属旧版再操作。保留原始资料。不要把旧版与新版同时当作有效入口。
2. 用户根取 `CODEX_HOME`，未设置时取 `%USERPROFILE%\.codex`。唯一专用源码根是用户根下的 `bridgeforge\source`。从已安装的新版 `$bridgepilot-update` 正常升级时，入口会在源码缺失时引导 Git 重建，无需先还原旧检出。全新安装或旧 Skill 无法启动时，从其他仓库之外的 PowerShell 运行以下步骤。只读预览不执行此段。

```powershell
$ErrorActionPreference = 'Stop'
$profileRoot = if ($env:CODEX_HOME) { $env:CODEX_HOME } else { Join-Path $env:USERPROFILE '.codex' }
if ($profileRoot -notmatch '^(?:[A-Za-z]:[\\/]|\\\\[^\\]+\\[^\\]+)') { throw 'Absolute CODEX_HOME required' }
$forgeRoot = Join-Path $profileRoot 'bridgeforge'
$src = Join-Path $forgeRoot 'source'
$origin = 'https://github.com/freakybridge/BridgePilot.git'
$resolved = git ls-remote --get-url $origin
if ($LASTEXITCODE -or $resolved -cne $origin) { throw 'Unexpected Git URL rewrite' }
for ($part = [IO.DirectoryInfo]::new($src); $part; $part = $part.Parent) {
    if ($part.Exists -and ($part.Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw 'Linked path' }
    if ($part.FullName -ne $src -and (Test-Path -LiteralPath (Join-Path $part.FullName '.git'))) { throw 'Nested checkout' }
}
if (-not (Test-Path -LiteralPath $src)) {
    [IO.Directory]::CreateDirectory($forgeRoot) | Out-Null
    git clone --branch main $origin $src
    if ($LASTEXITCODE) { throw 'BP clone failed' }
}
Set-Location -LiteralPath $src
$top = git rev-parse --show-toplevel
if ($LASTEXITCODE -or [IO.Path]::GetFullPath($top) -ne [IO.Path]::GetFullPath($src)) { throw 'Wrong Git root' }
$remote = git remote
if ($LASTEXITCODE -or (@($remote) -join ',') -cne 'origin') { throw 'Unexpected remote' }
$fetch = git remote get-url --all origin
if ($LASTEXITCODE -or (@($fetch) -join ',') -cne $origin) { throw 'Unexpected origin' }
$push = git remote get-url --push --all origin
if ($LASTEXITCODE -or (@($push) -join ',') -cne $origin) { throw 'Unexpected push URL' }
$branch = git symbolic-ref --quiet HEAD
if ($LASTEXITCODE -or $branch -ne 'refs/heads/main') { throw 'Expected main' }
$dirty = git status --porcelain=v2 -uall
if ($LASTEXITCODE -or $dirty) { throw 'Review local changes' }
git fetch --no-tags origin refs/heads/main
if ($LASTEXITCODE) { throw 'Fetch failed' }
$revision = git rev-parse FETCH_HEAD
if ($LASTEXITCODE -or $revision -ne (git rev-parse origin/main)) { throw 'Unexpected remote state' }
git merge --ff-only $revision
if ($LASTEXITCODE -or $revision -ne (git rev-parse HEAD)) { throw 'Cannot fast-forward' }
```

拒绝路径中的联接、符号链接和冲突文件。禁止将其他源码仓库、分叉、存在本地修改或来源不明的目录当作可覆盖的安装路径。如果克隆被中断，保留现场并报告。不要 reset、stash、手工清空或回退到用户主目录重新克隆。

3. 固定本轮完整提交并核对 `HEAD` 等于 `origin/main`。首次构建可由 Cargo 按锁文件下载缺少的依赖。每条命令失败都要停止，不能沿用旧程序。

```powershell
cargo build --locked --release --manifest-path Cargo.toml --target-dir .build/bridgepilot/cargo -p bridgepilot-maintenance
if ($LASTEXITCODE -ne 0) { throw 'BP build failed' }
$bp = & .\.build\bridgepilot\cargo\release\bridgepilot-maintenance.exe install --dry-run | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'BP preview failed' }
$bp.changes
$bp.review
& .\.build\bridgepilot\cargo\release\bridgepilot-maintenance.exe install --apply $bp.fingerprint
if ($LASTEXITCODE -ne 0) { throw 'BP install failed' }
& .\.build\bridgepilot\cargo\release\bridgepilot-maintenance.exe install --check
if ($LASTEXITCODE) { throw 'BP skill verification failed' }
& .\.build\bridgepilot\cargo\release\bridgepilot-maintenance.exe source --check
if ($LASTEXITCODE) { throw 'BP source verification failed' }
```

BP 维护两个私有 Skill（`bridgepilot-update`、`bridgepilot-release`），退役旧版空锁 `skills/.bridgepilot.lock`，非空则报告用户决定。校验根 Cargo 清单、锁文件、BP 源码和 Skill，安装时只替换可由本检出同路径历史证明的旧版。安装前阅读[用户级恢复限制](#恢复与换机)，核对 `changes`、`empty` 以及 `blocked`。`install --check` 核对两个 Skill 并报告锁状态。校验成功后在新会话检查两个入口。维护工具留在源码根的 `.build/`，不安装常驻程序。

### 旧版首次切换

在新根执行 `bridgepilot-maintenance.exe source --check` 核验入口、官方检出与当前提交。批量发布到此为止，不运行后续安装或退役步骤。**首次安装**即使没有下游项目，也要按[准备 BF](#准备-bf)锁定构建，完成 [BF 个人环境](#bf-个人环境)及[开启共享](#开启共享)。**正常升级**按[升级 Skill](source/pilot/skills/bridgepilot-update/SKILL.md)保留原选仓范围，在每批个人环境检查后执行相同的共享步骤。

默认用户目录的旧专用检出是 `%USERPROFILE%\.bridgepilot-source`。旧版入口可能已在旧位置快进并安装两个新版 Skill。此时退出旧目录，重读新版升级入口，在新位置完成上述安装，继续同一次请求。不要移动、复制或合并旧检出，不创建兼容链接。若旧入口在更新之前因目录缺失而无法启动，直接按本页[安装和恢复](#安装和恢复)从官方重建。自定义 `CODEX_HOME` 不自动处理默认用户主目录的旧检出。

```powershell
$tool = '.\.build\bridgepilot\cargo\release\bridgepilot-maintenance.exe'
& $tool source --check
if ($LASTEXITCODE) { throw 'Source verification failed' }
$old = & $tool source --dry-run | ConvertFrom-Json
if ($LASTEXITCODE) { throw 'Preserve old checkout and review' }
$old
```

只有 `planned` 且核对 `source`、`commit`、`retire`、`prior` 和条目数均符合本次目标后，才从新根执行下段。预览或 `current` 跳过。该命令只允许退役固定旧检出。`source --check` 只核对现行工作根和入口，旧目录状态以 `source --dry-run` 为准。当前 `source --help` 还会列出共用的 `--retire`、`--preserve`，此子命令明确拒绝这两个逐文件参数。

```powershell
if ($old.status -eq 'planned') {
    & $tool source --apply $old.fingerprint
    if ($LASTEXITCODE) { throw 'Check the reported retirement result' }
    $after = & $tool source --dry-run | ConvertFrom-Json
    if ($LASTEXITCODE -or $after.status -ne 'current') { throw 'Review remaining source' }
}
```

旧检出及其中可重建的构建缓存、旧运行产物会直接删除，成功后无恢复副本。先关闭旧程序。遇到本地提交、未提交修改、未识别文件、其他工作树、目录联接或占用时停止退役并报告。若执行中断，不得推断旧目录已删除，按实际残留核查，不影响独立的新检出。

BP 10 起，`targets` 不再依赖个人仓库清单。提示 `repositories.txt missing` 时按上述步骤安装，不创建空名单，不补登记。

BP 安装命令的 `review` 返回相对路径列表。每次检查只报告旧 `.runtime/keep-config/repositories.txt` 路径，不解析内容，不参与选仓。发现时只问“退役 / 保留”，无答复和保留均不动，下次重问。将选择原样传给 `bridgepilot-maintenance.exe install --dry-run`，例如 `--preserve .runtime/keep-config/repositories.txt`。选择退役时改用 `--retire`。复查预览后以同样选择和最新 `--apply <fingerprint>` 应用，随后去掉选择执行 `install --check`。只有明确选择退役才读取旧清单的原始字节用于摘要与本次回滚。链接、权限或归属不明时保留并报告。不得删除父目录、生成替代名单或将历史地址写入其他配置。只读预览和发布均不执行退役。

### 原生项目发现

1. 主对话调用 Codex 的 `list_projects`。仅取本机 Git 项目，逐一展开 `rootPaths`，保留每个根对应的项目标签。即使同一个根也出现在另一个项目中，仍传入两次关联。列表不可用时停止选仓；空列表报告零候选。禁止扫描磁盘、缓存名单、自动克隆或将列表外路径追加为候选。
2. 使用专用检出的维护程序，将每个根以独立 `--candidate` 参数传入，按相同顺序逐个传 `--label`。没有标签时可全部省略标签参数。将用户指定的每个项目名、绝对路径或完整无凭据地址分别传给 `--project`。名称按仓库短名或原生显示名匹配，路径和地址用于缩小范围。空选择、歧义或无匹配均不能扩为全量。仅省略全部选择条件才表示默认范围。
3. 维护程序验证 Git 根、唯一来源和实际推送端点，按根去重并排除 BP 本身。对照工厂当前或可信历史公共区验证 `AGENTS.md`。缺少 `.deps` 时仍能识别受管项目并补装，清空骨架临时产物不影响判定。单有目录或标记不能证明接入。程序不运行候选提供的工具或脚本。
4. 核对 `projects`、`rejected` 和 `batch_hash`。每次写入或发布前重新取得原生列表并重建参数，保留原选择再传 `--expect`。批次指纹包含根和标签关联、选择、仓库、分支、端点及接入判定，不绑定输入顺序、缓存或工具版本。发生变更时停止受影响批次，报告差异，不悄悄增补或替换。每个目标仍须单独核对自己的安装指纹或发布条件。

| 编号 | 结果 | 操作 |
|---|---|---|
| 1 | `matched` | 唯一、可信且推送目标一致。进入安装预览或发布条件核对。 |
| 2 | `unmanaged` | 全量时跳过。用户明确指定时提示首次安装，另获接入授权后单独执行。 |
| 3 | `review`、`conflict` | 仅有历史线索，或公共区损坏、不可读或不可信。报告并保留现场，不覆盖。 |
| 4 | `ambiguous`、`missing` | 显示候选，歧义由用户指定唯一绝对根并重新选仓。无匹配则停止该项。 |
| 5 | `blocked`、`rejected` | 推送目标不可验证，或根目录、来源不合格或属于工厂。按原因报告并排除。 |

下面只演示只读选仓。实际调用必须使用当前原生列表中的根和标签。复查时以新列表重建候选参数，不复用历史快照。

```powershell
$roots = @('--candidate','D:\Work\Alpha','--label','Alpha','--candidate','D:\Work\Beta','--label','Beta')
$scope = @('--project','Alpha')
$batch = & .\.build\bridgepilot\cargo\release\bridgepilot-maintenance.exe targets @roots @scope | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'Invalid BP selection' }
$batch.projects
$batch.rejected
# Rebuild $roots from a fresh list_projects result before rechecking.
& .\.build\bridgepilot\cargo\release\bridgepilot-maintenance.exe targets @roots @scope --expect $batch.batch_hash
if ($LASTEXITCODE -ne 0) { throw 'Re-evaluate changed batch' }
```

- [升级](source/pilot/skills/bridgepilot-update/SKILL.md)先更新 BP 自身，重读新版 Skill 后才发现项目。明确指定但无合格目标时停止后续写入。否则锁定构建 BF 一次，执行一次[个人环境](#bf-个人环境)，然后逐仓升级。仅希望变更项目时直接使用 BF 的 `--project`。预览不联网、构建、安装或写入。升级不提交或发布。
- [正式发布](source/pilot/skills/bridgepilot-release/SKILL.md)未指定项目时必须先列明合格目标、路径、分支和实际发布端点，用户确认本轮范围后才执行。已明确指定且唯一匹配时不重复确认。逐仓遵守项目原生 `git-sync release`，不更新自身、不安装或清理。单项失败保留现场，其他独立项目可继续，用户要求全部就绪时按该条件执行。

### BP 自身发布

只在开发仓库明确调用 `$git-sync release`。使用 [单仓发布流程](source/forge/templates/skills/git-sync/references/release.md)，先核对官方项目 `freakybridge/BridgePilot`、main、历史标签及发布范围。根 VERSION 前三段为基础版本，发布提交前用自身基础版本计算第四段，如 `8.0.0.8000`。在 CHANGELOG 对应的 BP 和 BF 区段移除未发布标记，说明本次 BF 源码版本和子包变化。BF 版本取 `source/forge/Cargo.toml`。

固定发布提交后在干净检出运行 `cargo build --locked --release --workspace --target-dir .build/bridgeforge/cargo`，按变更验证成品、镜像、原生版本和锁。源码推送核实后使用 `bp-v<四段版本>` 注释标签和 `BridgePilot <四段版本>` 标题，在 GitHub 发布该版本说明。平台提供标签源码，无自定义附件，不含个人数据。具体核验以分支、标签指向、Release 和内容读回为准。独立组件发布需另行确定范围与授权。
