# 安装、升级与恢复

使用 Windows x64、Git、Codex、Rust/Cargo 1.88 或更高版本。编译语法库需要可用的 MSVC C/C++ 构建工具和 Windows SDK。首次构建需要锁文件中列出的依赖，下载就绪后可加 `--offline`。不要使用旧命令或旧成品替代构建失败的程序。

## 选择入口

| 目的 | 从哪里开始 |
|---|---|
| 由 Agent 升级当前、指定或全部下游，安装 BP 私有 Skill | [BP 批量维护](#bp-批量维护) |
| 首次接入，或明确指定独立 BF、不更新个人环境或不共享 | [BF 项目安装和升级](#bf-项目安装和升级) |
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

以下为安装器的项目步骤。Agent 升级单仓也先走 [BP 升级入口](source/pilot/skills/bridgepilot-update/SKILL.md)，仅在[选择入口](#选择入口)列出的独立场景直接使用 BF。先确认项目授权、真实 Git 根、AGENTS、INSTALL 及配置。首次接入仅创建缺失的文档种子。安装器保留已有项目文档、业务 Hook、私有 Skill 和 AGENTS 项目区，覆盖公共区及明确受管文件。

由 Agent 单仓或批量升级时，逐仓执行[项目文档核对](source/forge/templates/maintenance/bridgeforge-codex/MAINTENANCE.md#项目文档核对)和[骨架版本收口](source/forge/templates/maintenance/bridgeforge-codex/MAINTENANCE.md#骨架版本收口)，包括安装器报告 `current` 的项目。只读预览列出拟改项。直接运行 CLI 仅处理受管资产，安装指纹和回滚不涵盖 Agent 对项目文档、版本文件及变更说明的修订。

```powershell
$project = 'D:\Work\Example'
& .\.build\bridgeforge\cargo\release\install.exe --project $project --update
if ($LASTEXITCODE) { throw 'Review project installation' }
```

每个根重复传一次 `--project`。安装器核实同批工具后顺序执行，逐行返回各仓结果。单项失败不撤销其他项目的成功结果，最终退出码非零。未传写入选项时只预览。需要先审后写时，对单仓执行以下命令。

```powershell
$plan = & .\.build\bridgeforge\cargo\release\install.exe --project $project --dry-run | ConvertFrom-Json
if ($LASTEXITCODE -or $plan.gaps.Count) { throw 'Inspect gaps' }
$plan.changes
$plan.moves
$plan.kept
& .\.build\bridgeforge\cargo\release\install.exe --project $project --apply $plan.fingerprint
if ($LASTEXITCODE) { throw 'Project install failed' }
```

正常升级在进程内核验结果。独立复核用 `--check` 替代写入参数，无需安装变更时返回零。预览和检查不写入、不构建。项目工具和摘要位于 `.deps/bridgeforge/bin/`。

## 历史资产处理

自动清除明确属于骨架的旧文件、旧安装副本及登记的失效联接。不再维护现行文件的历史版本，不接受 `--retire` 和 `--preserve`。共享路径上的旧文件只用冻结的识别摘要确认归属。混有私人文件或归属不清的副本保留并报告 `kept`。检查额外 JSON、损坏的公共区边界和路径冲突，不能手工强删。

## 旧版运行目录升级

只有用户指定的两个旧目录参与迁移。先确认 `.runtime/config`、`.runtime/download` 的读写方均已改用 `keep-config`、`keep-download`。新旧并存、来源不明、目录链接或项目仍使用旧路径时保留现场。清理器遇到这两个旧目录会停止。

在安装或升级已获授权且包含迁移时，为原来的预览、应用和检查命令都加上 `--migrate-runtime`。逐项核对预览的 `moves`、`changes` 与 `gaps`，再使用本次预览指纹。示例只执行预览。

```powershell
& .\.build\bridgeforge\cargo\release\install.exe --project $project --migrate-runtime --dry-run
```

下游有旧目录但未选择迁移时会报告缺口。工厂的 `--factory` 默认只同步自用骨架，额外选择迁移才会处理本机资料。安装器最后才在同一父目录中改名，保留原文件和空目录。迁移失败时按原目录身份尝试回退。中断后核实目录身份和内容，禁止合并同名目录或覆盖新产生的数据。

## BF 个人环境

独立 BF 安装不启动共享。使用 `& .\.build\bridgeforge\cargo\release\install.exe --user --update` 安装用户级工具、摘要及缺失的偏好。默认保留已有偏好。加 `--replace-preferences` 时用[个人偏好模板](source/forge/installer/user-agents.md)完整覆盖用户根 AGENTS.md，包括空文件及个人修改。正式 BP 升级固定采用覆盖策略。

### 开启共享

**BP 首次安装和升级均自动开启共享，无需逐台确认。** 新设备使用 Git 和已登录 `freakybridge` 的 GitHub CLI，将 `memories/` 和 `memories_v2/` 中的[可共享文件](doc/0_architecture/design/codex-native-memory-sync.md#范围和授权)与私有仓库 `freakybridge/bridgeforge-codex-memories` 的 main 分支双向同步。文件可能包含工作资料。先核对没有旧 worker、用户 Hook 或第三方程序同时同步这些目录。请勿把凭据写进参数或仓库。

首次、无变化升级、只指定一个项目及无下游时均执行。主动关闭后后台任务不会自行恢复授权。**下一次 BP 安装或升级会重新开启共享。** 暂不希望共享时只使用独立 BF。

BP 校验 GitHub 登录、仓库身份、私有性、写权限、设备绑定和任务，立即双向同步，成功后复用或补建每 15 分钟的任务。身份不符不换仓，任务异常不覆盖。新设备名冲突时可明确指定 `memory --owner freakybridge --accept-share --device PC02`。已绑定其他账号时核实原授权和来源。

从个人专用源码根执行 `& .\.build\bridgepilot\cargo\release\bridgepilot-maintenance.exe memory --dry-run` 查看状态。单独修复共享时去掉 `--dry-run`。只读复查用 `memory --check`。退出码为零且 `ready=true` 表示同步及任务就绪。`memory.state.last_scheduled` 是上次后台成功时间（Unix 秒），空值表示尚无成功记录。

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

开发仓只用 `--factory`。在仓库根锁定构建后运行 `& .\.build\bridgeforge\cargo\release\install.exe --factory --update`，需要独立核验时改用 `--check`。要绑定预览时按项目安装示例将 `--project $project` 改为 `--factory`。工具在 `.build/bridgeforge/bin/`。工厂不会安装个人入口或执行共享。

`tools.sha256` 保存当前工具摘要。核对实际 SHA-256 后执行 `guard_writes.exe --identity` 获取构建身份和采用的 BP 版本。

## 恢复与换机

不再生成安装备份或恢复清单。命令失败按本次写集在内存中逆序回滚，检查报错中的未恢复项。断电或强制中断后核对项目资料和迁移目录，重新运行安装。旧 `restore.json` 仅用于识别旧安装副本。Memory 的数据备份和冲突副本独立保留。

换机时在每台电脑分别核实用户环境，按下文安装 BP。重新从原生项目列表识别项目，恢复本机依赖和项目自有配置，不复制旧设备的共享授权。

## BP 批量维护

Agent 升级下游默认使用 `$bridgepilot-update`，指定单仓用 `--project <项目>`。遇到“当前项目”先固定原始 Git 根。入口不可用时报告并按下文恢复，不自动降级到 BF。仅由有权访问目标的主对话执行，禁止停用保护或绕过审批。所有 BP 命令均从独立官方专用检出的真实 Git 根运行。

### 安装和恢复

1. 排除仍在运行的旧总管、重复的共享入口及冲突安装。仅对明确属于骨架的资产应用更新。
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


3. 核对 `HEAD = origin/main`，按本批固定提交统一构建工作区。使用同目录的维护程序、安装器和 BF 工具。以下正式命令会替换两个私有 Skill、个人偏好和工具，并立即开启共享。

```powershell
cargo build --locked --release --workspace --target-dir .build/bridgepilot/cargo
if ($LASTEXITCODE) { throw 'BP/BF build failed' }
& .\.build\bridgepilot\cargo\release\bridgepilot-maintenance.exe install --update
if ($LASTEXITCODE) { throw 'Review BP, BF profile and Memory results separately' }
```

依次检查私有入口、BF 个人环境、Memory 的输出。第三项必须为 `ready=true`。仅共享失败时先保留独立的安装结果，按[开启共享](#开启共享)处理，独立下游可继续。用户级安装不包括业务项目。新会话核对 `bridgepilot-update`、`bridgepilot-release` 的可用性。

只读预览不拉取或构建。现成的维护程序 `install --dry-run` 仅预览私有入口和 BP 旧副本，`install --check` 也只核对这些内容。BF 用户环境另用同目录 `install.exe --user --replace-preferences --dry-run`，共享状态用 `memory --dry-run`。仅当工具就绪时运行。

### 旧版首次切换

从旧版流程进入时，读取快进后的本说明和 `source/pilot/skills/bridgepilot-update/SKILL.md`，继承用户明确的限制，使用上面的统一构建及 `install --update`。旧命令 `install --apply <fingerprint>` 只更新私有入口，未授权其他写入，不能作为完整 BP 升级结果。仅做过这一步时须接续新版完整流程。

个人安装已成功后，在专用根执行 `& .\.build\bridgepilot\cargo\release\bridgepilot-maintenance.exe source --update`。这一步检查旧专用检出，核实官方来源、Git 引用和本地文件后才退役。只读查看旧检出使用 `source --dry-run`。有冲突时保护现场，不手工删除或合并。日常核实当前检出使用 `source --check`，不重复安装。

### 原生项目发现

1. 主对话调用 Codex 的 `list_projects`。仅取本机 Git 项目，逐一展开 `rootPaths`，保留每个根对应的项目标签。即使同一个根也出现在另一个项目中，仍传入两次关联。列表不可用时停止选仓；空列表报告零候选。禁止扫描磁盘、缓存名单、自动克隆或将列表外路径追加为候选。
2. 使用专用检出的维护程序，将每个根以独立 `--candidate` 参数传入，按相同顺序逐个传 `--label`。没有标签时可全部省略标签参数。将用户指定的每个项目名、绝对路径或完整无凭据地址分别传给 `--project`。名称按仓库短名或原生显示名匹配，路径和地址用于缩小范围。空选择、歧义或无匹配均不能扩为全量。仅省略全部选择条件才表示默认范围。
3. 维护程序验证真实 Git 根与实际推送端点，排除工厂，按根去重。接入判定需要完整公共区和项目区边界，还要有骨架 Hook 标识或维护文件，不依赖公共区旧版摘要。无工具的干净克隆可重新补装。
4. 正常升级固定一次列表，保留选择，核对 `projects` 和 `rejected`。写入前逐仓核对根、分支、仓库及实际推送端点，身份变化时跳过，不将新项目加入本批。仅向同目录的 `install.exe` 传递复核通过的 `matched` 根，重复传 `--project` 配合 `--update`。正式发布仍须按独立发布规则刷新列表和复核批次指纹。

| 编号 | 结果 | 操作 |
|---|---|---|
| 1 | `matched` | 唯一、可信且推送目标一致。进入安装预览或发布条件核对。 |
| 2 | `unmanaged` | 全量时跳过。用户明确指定时提示首次安装，另获接入授权后单独执行。 |
| 3 | `review`、`conflict` | 仅有历史线索，或公共区损坏、不可读或不可信。报告并保留现场，不覆盖。 |
| 4 | `ambiguous`、`missing` | 显示候选，歧义由用户指定唯一绝对根并重新选仓。无匹配则停止该项。 |
| 5 | `blocked`、`rejected` | 推送目标不可验证，或根目录、来源不合格或属于工厂。按原因报告并排除。 |

以下示例仅演示只读选仓。根据本次真实列表构造参数。

```powershell
$roots = @('--candidate','D:\Work\Alpha','--label','Alpha','--candidate','D:\Work\Beta','--label','Beta')
$scope = @('--project','Alpha')
$batch = & .\.build\bridgepilot\cargo\release\bridgepilot-maintenance.exe targets @roots @scope | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'Invalid BP selection' }
$batch.projects
$batch.rejected
```

[批量升级](source/pilot/skills/bridgepilot-update/SKILL.md)不会提交或发布。[批量发布](source/pilot/skills/bridgepilot-release/SKILL.md)不触发升级或共享，按原有范围及授权执行。

### BP 自身发布

开发收口时按[原生版本规则](doc/0_architecture/design/package-version-lifecycle.md)将 BP 自身前三段编码成第四段并写回根 VERSION，同时准备 CHANGELOG 的完整 BP 版本段和对应 BF 版本段。BF 版本取 `source/forge/Cargo.toml`，版本标题无需预填发布日期。按变化完成必要验证和工厂镜像同步，需构建全工作区时在根执行 `cargo build --locked --release --workspace --target-dir .build/bridgeforge/cargo`。

仅在开发仓明确调用 `$git-sync release` 才按[发布流程](source/forge/templates/skills/git-sync/references/release.md)发布。只读核对官方项目 `freakybridge/BridgePilot`、main、完整版本、说明和历史标签。复用普通同步，源码到达后创建指向固定提交的 `bp-v<四段版本>` 注释标签和 `BridgePilot <四段版本>` GitHub Release。仅发布源码与说明，无自定义附件。发布不改版本或说明，不构建、不安装，不触发共享。缺少必要输入时报告并停止，独立组件另行授权。
