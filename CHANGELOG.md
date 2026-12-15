# Changelog

## [BP 15.1.2.15102]

BP 从 `15.1.1.15101` 升至 `15.1.2.15102`，采用 BF `28.1.2` 源码。修复自然语言指定单仓升级时可能跳过个人维护的问题。正式升级每批维护一次个人环境，重新开启 Memory 并核实同步和定时任务。

- `bridgepilot-maintenance 0.12.1 → 0.12.2`。内嵌升级 Skill 先确定“当前项目”的实际根，再切换到专用检出。指定单仓、多仓和全量共用升级流程，预览保持只读。

## [28.1.2] - BP 15.1.2.15102

BF 从 `28.1.1` 升至 `28.1.2`。下游维护说明明确默认使用 BP。用户明确要求独立 BF、不更新个人环境或本轮不共享时，仍可单独升级项目。BP 不可用时不自动降级。

## [BP 15.1.1.15101]

BP 从 `15.1.0.15100` 升至 `15.1.1.15101`，采用 BF `28.1.1` 源码。修复纯骨架升级后产品仍沿用旧版号、无法直接发布的问题。正式发布仍不构建、不改版本。

- `bridgepilot-maintenance 0.12.0 → 0.12.1`。内嵌升级 Skill 逐仓核对产品版本与变更说明，受管文件无变化时也检查遗漏。

## [28.1.1] - BP 15.1.1.15101

BF 从 `28.1.0` 升至 `28.1.1`。Agent 升级采用 BP 四段版本的下游时，按实际安装身份更新产品第四段并补齐对应变更说明。保留业务前三段及子包版本。单独运行安装器不会改写产品版本和变更说明。

## [BP 15.1.0.15100]

BP 从 `15.0.2.15002` 升至 `15.1.0.15100`，采用 BF `28.1.0` 源码。由 Agent 升级时，单仓和批量流程都会检查项目文档里重复、过期或冲突的公共规则，即使受管文件已是最新版本。

- `bridgepilot-maintenance 0.11.0 → 0.12.0`。内嵌的批量升级 Skill 逐仓执行文档核对，分别报告安装与文档结果。

## [28.1.0] - BP 15.1.0.15100

BF 从 `28.0.2` 升至 `28.1.0`。Agent 自动修订可确认的公共流程转述，保留项目特有要求，遇到不明确的冲突时报告。预览只列建议，单独运行安装器不会改写项目自有说明。

## [BP 15.0.2.15002]

BP 从 `15.0.1.15001` 升至 `15.0.2.15002`，采用 BF `28.0.2` 源码。任务消耗预估只报告 token 数量，现有命令和预算上限保持不变。

## [28.0.2] - BP 15.0.2.15002

BF 从 `28.0.1` 升至 `28.0.2`。移除周额度换算、校准及缺少系数时的追问。升级时自动清除已识别的旧版 `weekly-quota.md`，保留用户修改过的同名文件。

## [BP 15.0.1.15001]

BP 从 `15.0.0.15000` 升至 `15.0.1.15001`，采用 BF `28.0.1` 源码。澄清产品与子包的独立判级规则，现有命令和版本编码保持不变。

## [28.0.1] - BP 15.0.1.15001

BF 从 `28.0.0` 升至 `28.0.1`。主版本升级必须说明失效的公开用法和迁移要求。内部重构、流程精简或依赖升版不单独触发主版本升级。

## [BP 15.0.0.15000]

BP 从 `14.0.0.14000` 升至 `15.0.0.15000`，采用 BF `28.0.0` 源码。开发收口时准备完整版本、变更说明和必要成品。正式发布只同步源码并发布已有内容，不再构建、测试、打包、安装或改写版本。

- `bridgepilot-maintenance 0.10.0 → 0.11.0`。随工具分发的批量发布入口不再授权构建。下游仍要求构建或缺少必要成品时，跳过受影响的项目并说明原因。

## [28.0.0] - BP 15.0.0.15000

BF 从 `27.0.0` 升至 `28.0.0`。组合版本第四段提前至开发阶段确定。普通同步按仓库状态跳过无操作步骤，正式发布复用同一 Git 流程。验收只补查变化及证据缺口，合并更新相关记录和索引。

## [BP 14.0.0.14000] - 2026-12-15

BP 从 `13.0.0.13000` 升至 `14.0.0.14000`，采用 BF `27.0.0` 源码。正式安装改用统一构建后的 `install --update`。**每次安装或升级都会重新开启 Memory 共享，包括版本无变化和曾主动关闭的设备。** 程序核实账号及私有仓库后立即双向同步，并核验每 15 分钟的计划任务。只需升级项目、不希望启用共享时，请使用独立 BF。

- `bridgepilot-maintenance 0.9.0 → 0.10.0`。私有入口按当前来源刷新。升级每批发现一次原生项目，已接入项目允许修复被修改的公共区，仍需完整分区边界和接入证据。旧 `install --apply` 只引导私有入口，不执行整个用户级升级。

## [27.0.0] - 随 BP 14.0.0.14000 分发

BF 从 `26.5.0` 升至 `27.0.0`。强制覆盖受管资产，支持一次传入多个项目。取消历史版本匹配、逐项退役选择、磁盘安装备份和旧审核状态字段。重新启用共享须核实原设备和仓库身份。独立 BF 安装不触发共享。

- 公共 AGENTS 统一开发启动条件，消除需求确认和托管流程中的歧义。
- `bridge-utility 0.7.0 → 0.8.0`。统一安装事务、旧副本识别与内存回滚，移除 `--retire`、`--preserve` 及旧审核接口。Memory 冲突保护与数据备份保留。

## [BP 13.0.0.13000] - 2026-12-14

BP 从 `12.0.0.12000` 升至 `13.0.0.13000`，采用 BF `26.5.0` 源码。**首次安装和升级不再逐台询问 Memory 共享授权。** 新设备会核实 GitHub 账号 `freakybridge`，立即与该账号的 `bridgeforge-codex-memories` 私有仓库双向同步，成功后每 15 分钟运行一次。已主动关闭的设备保持关闭。

- `bridgepilot-maintenance 0.8.0 → 0.9.0`，无参数 `memory` 现在会自动接入从未配置及仅手动同步的设备。需要只读检查时请用 `memory --dry-run` 或 `memory --check`。

## [26.5.0] - 随 BP 13.0.0.13000 分发

BF 从 `26.4.0` 升至 `26.5.0`。`sync_memory ensure` 新增 `--account`，仅在登录账号与预设仓库所有者相符时接入。保留既有手动启用和冲突处理方式，单独安装 BF 不启动共享。

## [BP 12.0.0.12000] - 2026-12-14

BP 从 `11.0.0.11000` 升至 `12.0.0.12000`，采用 BF `26.4.0` 源码。安装和升级默认开启跨电脑 Memory 共享。首次确认私有仓库与持续授权后每 15 分钟双向同步，主动关闭后保持关闭。

- `bridgepilot-maintenance 0.7.0 → 0.8.0`，增加 `memory` 入口。分开核验私有 Skill、同步结果、计划任务及最近后台成功时间。未获授权、冲突或设备异常时单独报告。

## [26.4.0] - 随 BP 12.0.0.12000 分发

BF 从 `26.3.2` 升至 `26.4.0`。`sync_memory ensure` 核实设备和私有仓库，首轮成功后复用或补建任务，拒绝覆盖异常任务。单独安装 BF 不开启共享。

- `bridge-utility 0.6.0 → 0.7.0`，支持指定 Git 路径，区分计划任务查询失败与 XML 异常，核对触发器与操作。

## [BP 11.0.0.11000] - 2026-12-14

**升级会覆盖用户级 `AGENTS.md`，不保留副本。** 如需保留个人修改，请在运行 `$bridgepilot-update` 前自行另存。只更新项目骨架时，可单独使用 BF 的 `--project`。

BP 从 `10.4.0.10400` 更新到 `11.0.0.11000`，随版提供 BF `26.3.2` 源码。即使只指定一个项目，BP 也会按统一模板更新当前用户的偏好。

- `bridgepilot-maintenance 0.6.0 → 0.7.0`，每批升级按统一偏好模板创建或覆盖用户级文件，内容一致时不重写。只读预览不落盘。

## [26.3.2] - 随 BP 11.0.0.11000 分发

BF 从 `26.3.1` 更新到 `26.3.2`，修正维护手册和 `--replace-preferences` 帮助。单独调用 `--user` 仍默认保留已有偏好。

## [BP 10.4.0.10400] - 2026-12-14

BP 从 `10.3.0.10300` 更新到 `10.4.0.10400`，随版提供 BF `26.3.1` 源码。用户级自有资产统一放在 `<CODEX_HOME>/bridgeforge/`。首次安装或常规升级时，若缺少 `source/`，从官方 main 重新克隆。验证新检出和入口后，默认用户环境可按预览指纹直接退役原 `~/.bridgepilot-source`，不搬迁、不合并、不保留副本。旧目录有本地改动、独有提交、未识别文件或占用时保留并报告。仅预览或批量发布不重建或清理源码。

- `bridgepilot-maintenance 0.5.0 → 0.6.0`，新增 `source` 的检查、预览及按指纹退役入口，升级与发布 Skill 共用新位置。自定义 `CODEX_HOME` 不自动处理默认用户目录的旧检出。
- `bridge-utility 0.5.0 → 0.6.0`，共用按句柄核验和删除的能力，统一用户级安装临时锁位置。

## [26.3.1] - 随 BP 10.4.0.10400 分发

BF 从 `26.3.0` 更新到 `26.3.1`。修正处理失效联接时的临时路径和冲突提示，复用文件身份和占用校验，保持项目清理范围以及 Memory 位置和授权不变。

## [BP 10.3.0.10300] - 2026-12-14

BP 从上次正式版 `10.1.0.10100` 经 `10.2.0` 开发版更新到 `10.3.0.10300`，随版提供 BF `26.3.0` 源码。**BP、BF 用户级安装不再保存恢复副本，核验通过的旧安装备份也会清除。** 执行失败时会尝试在进程内回滚，成功后不能撤销，强制中断后无法从安装副本恢复。项目和工厂安装的备份规则不变。

升级按清单自动退役已淘汰的骨架原版文件，对有修改或无法核实的候选询问“退役 / 保留”。使用默认 Codex 目录时也检查用户主目录中登记的旧路径。升级不再分析旧文件之间的引用，仍调用旧路径的外部脚本可能需要更新。

- `bridgepilot-maintenance 0.4.0 → 0.5.0`，更新升级入口，核对并退役历史私有 Skill 安装备份及空闲安装锁。用户级安装结果的 `backup` 为空。
- `bridge-utility 0.3.0 → 0.5.0`，共用恢复清单核验、临时锁及目录联接检查，普通清理保留程序占用保护。

## [26.3.0] - 随 BP 10.3.0.10300 分发

BF 从正式版 `26.1.0` 经 `26.2.0` 开发版更新到 `26.3.0`。使用历史摘要匹配退役文本，修复带 UTF-8 BOM 和 CRLF 的原版脚本被误判为修改版的问题。用户升级清理核验通过的旧恢复目录、空闲锁和有依据的空目录。仅移除已登记且失效的旧联接，保护目标内容、现用安装及原生 Memory。

## [BP 10.2.0] - 开发记录，未单独发布

BP 从 `10.1.0.10100` 升至开发版 `10.2.0`，配套 BF `26.2.0`。升级默认列出并退役已淘汰的骨架原版文件。仅对有修改或无法核实的候选询问“退役 / 保留”。旧会话或外部脚本若仍调用已删除的文件，需要更新调用入口。

- `bridgepilot-maintenance 0.4.0 → 0.4.1`，更新内置升级 Skill，按 CLI 删除清单汇报结果，去除人工排查引用的步骤。
- `bridge-utility 0.3.0 → 0.4.0`，移除批量任务查询和进程命令行采集，任务校验接口改为接收单个任务名。普通清理仍保护运行中的程序。

## [26.2.0] - 开发记录，未单独发布

BF 从 `26.1.0` 升至 `26.2.0`。新增旧版 Hook、脚本和设置模板的可信摘要，按安装范围和原版证据生成删除清单，不再用引用关系、进程列表或历史调用决定资产是否淘汰。保留占用与链接保护、写前复查、备份及回滚。安装 Memory 工具不启用共享。

## [BP 10.1.0.10100] - 2026-12-14

BP 从 `10.0.0.10000` 升至 `10.1.0.10100`，随版提供 BF `26.1.0` 源码。批量升级分别报告 BP 自身、用户环境和每个项目的安装及清理状态。CLI 负责识别、备份、退役和复查。Agent 调用命令、询问“退役 / 保留”并报告结果。选择只在本次升级生效。原生项目发现与发布范围不变。

- `bridgepilot-maintenance 0.3.0 → 0.4.0`，安装命令支持对旧清单和修改过的旧锁明确退役或保留。旧清单不参与选仓。
- `bridge-utility 0.2.0 → 0.3.0`，两个安装入口共用决定校验、状态输出、文件占用检查和按句柄退役。共用 Windows 任务查询与进程枚举。

## [26.1.0] - 随 BP 10.1.0.10100 分发

BF 从 `26.0.1` 升至 `26.1.0`。修复含 UTF-8 BOM 的旧 Skill 登记被忽略的问题，隔离受阻项，自动识别证据充分的已完成发布资料。新增 `--preserve`，保留 `--retire`。旧人工核查参数不再放行删除。保留个人偏好和原生 Memory，安装同步工具不会开启共享。

## [BP 10.0.0.10000] - 2026-12-14

BP 从 `9.0.0.9000` 升至 `10.0.0.10000`，随版提供 BF `26.0.1`。批量升级先更新 BP，再从 Codex 本机项目发现已接入 BF 的下游。默认范围不再受个人文件限制。需要缩小范围时指定项目名、绝对路径或完整仓库地址。未指定项目的批量发布改为先列出合格候选并确认，不能自动发布全部。旧入口缺清单时按[旧版首次切换](https://github.com/freakybridge/BridgePilot/blob/bp-v10.0.0.10000/INSTALL.md#旧版首次切换)更新，无需补登记。

- `bridgepilot-maintenance 0.2.0 → 0.3.0`，选仓改用原生候选、标签及受管公共区证据，替换旧清单匹配与批次指纹。旧版指纹不能复用。
- `bridge-utility 0.1.1 → 0.2.0`，增加两产品共用的 AGENTS 公共区边界校验。

## [26.0.1] - 随 BP 10.0.0.10000 分发

BF 从 `26.0.0` 升至 `26.0.1`，修复当前受管公共区仅换行不同却被判为未知的问题。统一识别与安装依据，合并配置引用检查，并将退役文件的空父目录纳入预览和回滚。

## [BP 9.0.0.9000] - 2026-12-14

BP 从 `8.0.0.8000` 升至 `9.0.0.9000`，随版提供 BF `26.0.0`。批量升级和指定项目升级现在都会维护一次本机 BF 用户级环境。原来依赖“只更新下游”的调用方请直接使用 [BF 项目安装](https://github.com/freakybridge/BridgePilot/blob/bp-v9.0.0.9000/INSTALL.md#bf-项目安装和升级)。普通升级不启用共享或注册定时任务。

- `bridgepilot-maintenance 0.1.0 → 0.2.0` 新增 BP 安装预览、指纹应用、备份和旧空锁退役。保留直接安装和检查两个私有 Skill 的入口。
- `bridge-utility 0.1.0 → 0.1.1` 修复删除时校验和移除分开操作的竞态。对同一句柄复核内容并移除，拒绝占用、联接和多硬链接。

## [26.0.0] - 随 BP 9.0.0.9000 分发

BF 从 `25.0.0` 升至 `26.0.0`。原先 `--user` 会覆盖已有偏好，现在默认保留并报告差异。明确替换时须在预览和应用时都传 `--replace-preferences`。检查个人工具和旧入口，允许独立补齐同步器。新增历史资产分级、成对校验、当次退役选择和恢复核对。清空骨架运行产物后可重新检查和升级。

## [BP 8.0.0.8000] - 2026-12-14

BP 从 `7.0.0.7000` 升至 `8.0.0.8000`，随版提供的 BF 源码从 `24.1.0` 升至 `25.0.0`。两个产品都移除了旧命令入口。升级前请先处理在途任务，按 [INSTALL.md](INSTALL.md) 备份旧环境并重新安装。GitHub 提供标签源码，本次不附带预编译程序。

- BP 保留 `$bridgepilot-update` 和 `$bridgepilot-release`。使用个人仓库地址清单，按本机候选、真实 Git 根、仓库身份及实际推送端点匹配。固定批次后逐仓复核。升级和发布分别授权。
- 退役 orchestrator 六包、旧启动程序、任务调度、对话接管、SQLite 档案、换机同步、批量普通同步和清理。新增 `bridgepilot-maintenance 0.1.0`，只负责选仓和私有 Skill 安装。BP 自身发布使用项目原生流程，取消发布准备命令。
- BP 与 BF 共用 `bridge-utility 0.1.0`。根 VERSION 和组件版本独立维护。旧数据不自动迁移或删除。首次安装和恢复见 [INSTALL.md](INSTALL.md#bp-批量维护)。

退役的 BP 包包括 `bridgepilot-orchestrator 0.21.0`、`bridgepilot-execution 0.2.1`、`bridgepilot-install 0.13.0`、`bridgepilot-storage 0.1.2`、`bridgepilot-tasks 0.1.1` 和 `bridgepilot-transfer 0.1.1`。

## [25.0.0] - 随 BP 8.0.0.8000 分发

- BF 由原八包合为 `bridgeforge 25.0.0`。四个程序分别负责安装升级、写入保护、清理和可选的用户级原生 Memory 共享。锁定依赖，最低 Rust 1.88。旧程序和脚本接口退役。
- 单一清单管理公共模板、用户偏好和已知退役目标。统一预览、指纹、备份、回滚与复查。下游安装成品，退役已确认归属的旧源码投影。保留项目私有内容。
- 保留 12 个公开 Skill、2 个内部流程和写前、写后两类项目 Hook。原生计划附修改文件和行数估算，分发约束并入 develop。单项目 autopilot 沿用 GPT-6.3 Astra 持续模式和估算预算，取消独立 Goal 和原生预算硬停止。取消会话启动提醒及重复扫描。
- 普通 `$git-sync` 默认授权全部正常改动与待推提交，不重复确认、不主动升版。正式发布仍需明确授权。两种模式由同一 Skill 调用原生工具，保留暂存和推送前的敏感检查、版本第四段、部分发布和失败接续。
- 仅用户决定运行资料保留项。清理只保留 `.runtime/` 第一层 `keep-` 条目，保护必要成品和全部依赖。经核实的旧配置及下载目录可纳入升级事务迁移。不得使用旧版清理器。
- 修复安装目标已是最新版时漏执行目录迁移的问题。显式选择 `--migrate-runtime` 后，即使没有文件变更，安装器也会按预览指纹迁移目录，失败时回滚。安装和 Memory 恢复副本均禁止覆盖已有的不同内容。
- 修复新模块目录许可漏检。复制、移动、重命名目录以及 `git init`、`git clone` 指定源码目录时，检查已有的项目许可。连续命令中也会识别前面声明创建的目录。
- 原生 Memory 由每台电脑单独授权，共享原始字节，保留机器专属内容。支持冲突副本、离线重试和中断恢复。用户可选择 Windows 定时运行。

原有的 `bridgeforge-cli 24.1.0`、`bridgeforge-core 12.1.0`、`bridgeforge-skeleton 0.11.0`、`bridgeforge-checks 0.3.1`、`bridgeforge-workflow 0.20.0`、`bridgeforge-factory 0.16.0`、`bridgeforge-hook 18.0.0` 和 `bridgeforge-memory 0.2.1` 不再单独分包。

## [BP 7.0.0]

- GitHub Release 保留版本标签与更新说明，源码由 GitHub 提供。使用旧版预编译附件的用户请下载对应标签源码，按根目录 INSTALL.md 编译；需要便携包时可在本地运行 `bp bundle`。
- orchestrator 0.21.0 和 bridgepilot-install 0.13.0 的 `release-prepare` 生成零附件发布计划。
- 组合版本纳入 Forge 24.1.0，支持按确认的范围发布和恢复中断的 GitHub Release。

## [24.1.0] - 随 BP 7.0.0 分发

- `git-sync` 和 `git-sync release` 沿用本次显式调用的授权，向平台申请权限时说明原始指令、仓库、目标分支和可能的写操作。
- bridgeforge-workflow 0.20.0 新增发布范围指纹和文件选择。发布保留其他任务的暂存内容，可安全快进；推送和 GitHub 写入结果不明时先查远端，同一标签、提交和页面一致时可复用。

## [BP 6.0.1]

- 组合版本纳入 Forge 24.0.1，更新代码清理和版本判级说明。

## [24.0.1] - 随 BP 6.0.1 分发

- `code-cleanup` 与 develop D3 删除清理范围内的全部测试代码和测试专用辅助代码，包括长期回归测试。同时删除过度防御性代码，处理过期、错误和繁琐的注释。
- `develop` 收口按每个产品或包的公开契约独立判级，要求写明版本变化和具体依据。

## [BP 6.0.0]

- 组合版本纳入 Forge 24.0.0。下游发布的源码从托管平台的标签下载，BP 自身继续交付安装包。

## [24.0.0] - 未发布

- 通用下游驱动按项目配方完成构建，创建标签和发布说明。退役三个独立附件 `source.tar`、`versions.json` 和 `SHA256SUMS.txt` 的生成与上传。旧配方的 `include` 和 `artifacts` 字段可继续保留。

## [BP 5.0.0]

- 产品发布时将所采用的 BP 整体版本编码为第四段并写回产品版本文件，子包仍使用三段版本。BP 安装与显式回退兼容已有三段产品包。

## [23.0.0] - 未发布

- 骨架升级将固定 BP 产品来源写入已有发布驱动收据；正式发布在提交之前写回四段产品版本，预检只读。同一业务版本与同一 BP 组合重复发布仍使用同一标签。

## [BP 4.0.0]

- 发布直接读取已准备的 BP 版本和发布说明。批量任务按单项目收据报告源码推送确认和发布命令结果。

## [22.0.0] - 未发布

- 移除 `bridgeforge-lifecycle`、旧开发账本、Forge 代管的语言包升版和配置迁移。普通 Git 同步继续校验提交说明，正式发布沿用项目原生入口。
- 退役 Forge Git pre-commit 及其自动注册。骨架升级按计划备份并退役旧的受管脚本，项目独立 Hook 保留。
- 正式发布使用项目原生版本和构建入口，仅保留仓库状态、提交和推送确认。旧发布记录不参与决策；GitHub 和 GitLab 执行写操作后直接报告命令结果，远端内容未复核。

## [BP 3.0.1]

- fix: 修复发布分类说明与 Windows PowerShell 构建模块路径

## [21.0.1] - 未发布

- fix: 在 Windows PowerShell 构建子进程中排除 PowerShell 7 随附的模块目录，保留自定义模块路径，修复发布构建中找不到 `Get-FileHash` 的问题。
- fix: 发布入口首次调用前根据待提交代码生成分类说明。已有代码提交、仅文档待提交时，原生发布器沿用代码提交的分类。
- [repo] Forge 21.0.0 → 21.0.1，workflow 0.16.3 → 0.16.4。

## [BP 3.0.0]

- feat: 统一代码清理入口并退役旧过度防御 Skill

## [21.0.0] - 未发布

- [product] 公共代码清理统一使用 `code-cleanup`，支持单独清理本对话或指定改动中的临时测试、过度防御代码和冗余注释。develop D3 直接调用，summary accept 复用临时测试规则。原 `avoid-overdefensive-programming` 调用名退役；升级时核对两个历史安装位置，仅移除已知官方文件。
- [repo] Forge 20.1.3 → 21.0.0。core 11.5.3 → 11.6.0、skeleton 0.9.1 → 0.10.0、factory 0.14.1 → 0.15.0 支持分发、校验和生成 Skill 退役规则。

## [BP 2.7.3]

- fix: 支持发布版本分析中的 merge 提交分类

## [20.1.3] - 未发布

- fix: Forge 项目发布与 BP 自身发布的版本分类均接受 `merge:` 和带 scope 的合并提交；普通合并按 patch，破坏性标记沿用各自原有规则，累计历史仍取最高档位，未知类型继续阻断。
- [repo] Forge 20.1.2 → 20.1.3、workflow 0.16.2 → 0.16.3、BP install 0.10.3 → 0.10.4 为兼容修复；同步自身 dogfood，BP 主版本由后续原生发布流程确定。本轮不提交、推送或发布，不安装真实下游工具。

## [BP 2.7.2]

- fix: 修复原生发布版本分析的 Windows 超长命令

## [20.1.2] - 未发布

- fix: 原生项目发布的版本分析通过 Git 标准输入传递完整变更路径集合，修复大量路径导致的 Windows 命令行超长；保留同一次历史遍历、合并提交简化、消息顺序和现有版本判定，带换行或末尾回车的历史路径仍按原始参数传递。
- [repo] Forge 20.1.1 → 20.1.2、workflow 0.16.1 → 0.16.2 为兼容修复；同步自身 dogfood，BP 主版本与其他组件不变。本次未提交、推送或发布，真实下游与 runtime 发布接续未验证。

## [BP 2.7.1]

- chore: 删除本仓库全部独立与源码内测试代码

## [20.1.1] - 未发布

- [repo] 按用户明确授权删除本仓库全部 `scripts/tests/` 文件及 `source/` 内的测试代码、测试模块注册、测试夹具与专用插桩，同步移除失效构建入口；本次为一次性仓库清理，不改变 `summary accept` 默认保留长期回归测试的通用规则。
- [repo] Forge 20.1.0 → 20.1.1，core 11.5.2 → 11.5.3、checks 0.3.0 → 0.3.1、skeleton 0.9.0 → 0.9.1、lifecycle 0.8.7 → 0.8.8、workflow 0.16.0 → 0.16.1、memory 0.2.0 → 0.2.1、hook 17.2.0 → 17.2.1、factory 0.14.0 → 0.14.1 为测试退役维护版本。
- [repo] BP 子包 tasks 0.1.0 → 0.1.1、storage 0.1.1 → 0.1.2、execution 0.2.0 → 0.2.1、transfer 0.1.0 → 0.1.1、install 0.10.2 → 0.10.3、orchestrator 0.18.0 → 0.18.1 同步测试退役；BP 主版本保持 2.7.0，本次未发布。

## [BP 2.7.0]

- feat: 验收通过后清理有明确依据的临时测试

## [20.1.0] - 未发布

- [product] `summary accept` 验收通过后，删除 `scripts/tests/**` 和 `source/**` 中与本次验收相关、有明确依据的临时测试及其专属引用；保留长期回归测试，用途无法确定时保留并报告依据与原因。普通 summary、switch 和只读调用不清理测试。
- [repo] 同步共享 Skill 的自身 dogfood 与内置 Template 资产；BF 20.0.1 → 20.1.0 为兼容新增，core 11.5.1 → 11.5.2 更新内置规则，BP 与其他组件版本不变，本次未发布。

## [BP 2.6.1]

- fix: 修复官方旧版 Skill 从 .agents 迁移时的识别阻断

## [20.0.1] - 未发布

- [product] 补齐 cleanup Skill 从 `.agents/skills/` 迁移到 `.codex/skills/` 所需的官方旧版哈希及精确 Git 来源，修复正常旧文件被误判为未知内容的升级阻断；继续保留本地修改与自定义内容保护。
- [test] 增加真实旧版 cleanup 夹具，覆盖迁移成功、失败原字节回滚、自定义文件保留及旧文件修改后阻断。
- [repo] BF 20.0.0 → 20.0.1、core 11.5.0 → 11.5.1；BP 主版本与其他组件版本不变，本次未发布。

## [BP 2.6.0]

- feat: Forge 项目 Skill 统一迁回 .codex/skills，并提供保留自定义内容的受管迁移。

## [20.0.0] - 未发布

- [product] Forge 自带项目 Skill 的安装接口改为 `.codex/skills/`；维护源与稳定资产 ID 保持，旧 `.agents/skills/` 中有正式历史哈希证明的文件纳入精确迁移事务，未知内容和本地修改保留并阻断对应迁移。
- [product] 新旧路径与缺失旧别名均绑定计划指纹、备份和回滚；成功后只清理已迁移文件的空父目录，自定义 Skill、额外内容和其他业务改动保留。Skill 元数据仍扫描两个根。
- [product] 同步自身 dogfood、BP 升级／清理调用、安装说明和实际 Skill 发现测试；延续原生发布恢复及 pending guard 保护。
- [repo] Forge 19.0.4 → 20.0.0（项目安装路径不兼容变更），core 11.4.4 → 11.5.0、skeleton 0.8.0 → 0.9.0、workflow 0.15.4 → 0.16.0、factory 0.13.1 → 0.14.0；BP install 0.10.1 → 0.10.2 同步包内调用，BP 主版本由原生适配器选择。

## [BP 2.5.5]

- fix: 补齐提交前身份失败现场的受管工具升级路径，保留原生候选和接续记录。

## [19.0.4] - 未发布

- fix: project-sync 的显式身份恢复更新复用完整原生证明，在双锁与计划指纹下保护 state/source/guard 和写集外源码，禁止 retirement、原生版本归属与配方变化；默认 pending guard 保护保持。
- [repo] BF 19.0.3 → 19.0.4、workflow 0.15.3 → 0.15.4、core 11.4.3 → 11.4.4（受管更新指引）；BP 由原生适配器选择修复版本。

## [BP 2.5.4]

- fix: 修复作者身份补齐后的原生发布接续，保留候选并验证配置差异。

## [19.0.3] - 未发布

- fix: 原生发布在缺少作者身份而提交前失败后，支持显式受管恢复；通过精确重建旧 Git 配置哈希兼容现存记录，保留候选、原 attempt 与 commit guard。
- fix: 恢复仅接纳可证明的身份配置追加，以及不同服务主机的精确 HTTP(S) origin 下 generic provider 追加；远端、分支、Hook、签名、固定提交、未知结果及无法证明的配置差异继续阻断。
- [repo] BF 19.0.2 → 19.0.3、workflow 0.15.2 → 0.15.3、core 11.4.2 → 11.4.3（内置恢复指引）；BP 由原生发布适配器选择修复版本，其他组件版本不变。

## [BP 2.5.3]

- fix: 提高清理扫描与执行效率

## [19.0.2] - 未发布

- [product] 优化 cleanup 的文件身份和元数据查询，预处理保留路径，并合并重复扫描；身份查询和去重后的文件句柄预开最多使用 8 个工作线程，所有预检完成后仍按原顺序串行删除，保留占用、漂移、硬链接和 Junction 保护。
- [product] cleanup 输出扫描阶段及耗时，并在结果中记录扫描、执行耗时，避免只在结束时返回统计。
- [repo] core 11.4.1 → 11.4.2、workflow 0.15.1 → 0.15.2、BF 19.0.1 → 19.0.2 为本地性能修复候选；BP 与 orchestrator 版本不变。

## [BP 2.5.2] - 未发布

- [product] 恢复 bridgepilot-cleanup 的批量编排：默认读取登记下游，各自执行项目 cleanup，支持指定项目及只读 preview，单项目受阻继续其余项目，结束后统一汇总权限项与其他结果。
- [product] 安装或修复 Skill 不触发真实清理；删除规则和保护清单仍由各项目 cleanup 维护，BP 不增加第二套规则，不自动改权限、升级项目或发布。
- [repo] install 0.10.0 → 0.10.1，BP 2.5.1 → 2.5.2 为本地修复候选，更新打包 Skill 与安装导航；BF 和 orchestrator 版本不变。

## [BP 2.5.1]

- fix: 恢复项目产物清理及权限项汇总

## [19.0.1] - 未发布

- [product] 恢复 cleanup：固定清理范围，基于当前原生文件核实并显式保留成品与运行依赖，不恢复旧 JSON；dry-run 保持零写入。
- [product] 待删目录 Junction 作为叶子处理，仅删除链接本身，不遍历目标；预览单列链接及目标，保留范围中的链接保持，未知 reparse 类型和链接祖先继续阻断。
- [product] cleanup 遇到权限不足条目时临时跳过并继续其余范围，结束后一次性汇总未处理路径并提示手动删除；不改权限，有跳过项时明确报告部分完成。
- [product] 公共与工厂 CLI 接回既有句柄删除执行器，保护原生发布驱动及收据；工厂额外保护自身三工具及收据。原生依据变化、待删文件占用、路径越界和未完成事务继续阻断。
- [repo] core 11.4.0 → 11.4.1、workflow 0.15.0 → 0.15.1、factory 0.13.0 → 0.13.1，BF 19.0.0 → 19.0.1 为本地修复候选；BP 版本不变。

## [BP 2.5.0]

- feat: 为 D3 工程清理接入过度防御清理 Skill

## [BP 2.4.0]

- feat: 随项目分发 Forge 工作流并迁移用户级运行时

## [19.0.0]

- [product] 通用 Forge Skill、引用和维护入口随项目骨架安装。项目准备和升级以固定官方来源和公共产物收据为准。
- [product] develop 的工程清理调用公共 Skill `avoid-overdefensive-programming`，按本次代码改动核对防御分支及其失败语义。
- [product] 用户级统一指令和原生 Memory Hook 独立维护。专用 Memory 执行器接管已知注册，确认项目安装后按旧归属记录退役通用用户级 Forge。
- [repo] core 11.4.0、factory 0.13.0、hook 17.2.0、memory 0.2.0、skeleton 0.8.0、workflow 0.15.0 纳入本次候选。

## [BP 2.3.0]

- feat: 为 develop 新增独立工程清理阶段

## [BP 2.2.2]

- fix: 明确回复表格的编号列要求

## [BP 2.2.1]

- [product] 修复 BP 同版本源码重建因 PE 时间戳、CodeView PDB GUID 不同而被误拦截的问题：核验全部安装字节与包资产后保留等价的现有程序，不覆盖当前文件或回退记录；实际程序、launcher、组件及资产变化仍阻断同版本复用。
- [product] 源码更新收据缺失或过期时，构建补验成功返回 `reused_after_build` 并修复收据，后续同提交零构建复用；正常安装与无写入复用分别记录，完整 SHA256、用户修改保护和中断恢复保持有效。

## [BP 2.2.0]

- [product] Forge 维护转为 BP 按路径读取的内部 MAINTENANCE.md，保留初始化、规划、apply 和恢复流程；不再分发 bridgeforge-codex 的 SKILL.md 或菜单元数据。
- [product] 旧入口通过原受管目录事务迁移，保留稳定登记身份、未知／用户修改保护及恢复能力；本机候选迁移只更新该目录和对应账本记录，保留其他 Skills 与用户指令。新增账本漂移和恢复目标字节保护。
- [repo] BF 17.3.0 → 18.0.0：移除公共可调用入口属于不兼容变化；BP 2.1.1 → 2.2.0、install 0.9.1 → 0.10.0：接入内部维护流程的兼容能力。开发验证、本机安装和用户验收通过；正式发布以受管事务的远端核验为准。

## [18.0.0]

- [product] 退役公开可调用的 bridgeforge-codex Skill；同名受管目录改为分发 MAINTENANCE.md、引用资料和 updater，BP 从明确路径读取内部维护流程。移除旧 SKILL.md 和菜单元数据属于不兼容入口变更。
- [product] 继续使用原分发事务和稳定身份保护旧安装；新增目录与账本写入指纹校验，外部修改或旧日志证据不足时保留现场。定向本机迁移不更新其他 Skills、用户指令或真实下游。

## [BP 2.1.1]

- [product] 修复批量同步名单脚本读取 Windows `\\?\` 本机绑定时生成无效 SQLite URI 的问题；规范化设备前缀后保持只读查询、项目筛选和缺库拒绝行为。
- [repo] install 0.9.0 → 0.9.1；BP 2.1.0 → 2.1.1 为本机候选修复，不覆盖已安装候选身份，未正式发布。

## [BP 2.1.0]

- [product] 将 `bridgepilot-git-sync` 及其只读项目名单脚本纳入 BP 精确资产表、程序安装、用户级 Skill 投影与 `skill-status`；安装后可由 Codex 发现批量同步入口，安装本身不执行同步或发布。
- [product] 新包包含十五项资产，保留历史十三项包识别；新入口共享漂移保护和事务恢复，回退到不支持该入口的程序时阻断，保留用户文件与档案。
- [repo] install 0.8.0 → 0.9.0、orchestrator 0.17.0 → 0.18.0；BP 2.0.2 → 2.1.0 为兼容新增的本地候选，未正式发布。Forge 版本与公共分发不变。

## [BP 2.0.2]

- [repo] BP 本地扩展 `bridgepilot-git-sync` 的 release 报告固定展示各项目主程序旧／新版本及全部变化子包旧／新版本，比较上次正式发布与本次正式发布；明确复用、缺基线和失败候选规则。源码与当前用户级副本同步，不改变发布流程、名单脚本或安装器。

## [BP 2.0.1]

- [repo] 移除 BP 项目级 `git-sync` 镜像及其工厂生成登记，统一使用 BF 用户级共享入口，避免技能菜单重复。BF 模板源、共享分发和受管 Git 程序入口保持不变；factory 0.12.4 → 0.12.5。

## [BP 2.0.0] - 2026-11-04

- [product] BP 专用升级入口由 `bridgeforge-update` 改为 `bridgepilot-update`，默认先更新本机 BP 程序和全部专用 Skills，核验成功后逐个升级全部登记下游；支持明确子集、暂停和控制权检查。旧可调用名称退役且默认范围改变，按不兼容入口变更升主版本；默认不提交、推送或 release。
- [product] 旧名称由受管安装事务迁移，保留稳定资产 ID、旧包识别和原字节恢复；未知、被用户修改或跨 home 的入口拒绝覆盖。迁移后拒绝回退到不能维护新入口的程序。
- [product] 相同官方来源、安装身份和全部受管字节核验匹配时复用本机安装，不重新调用 Cargo、打包或替换文件。只读预览不安装、不构建、不写收据；本机更新失败不进入下游写入。
- [repo] install 0.7.2 → 0.8.0、orchestrator 0.16.0 → 0.17.0；Forge 17.3.0 不变。当前为开发候选，不表示已发布或已更新用户安装。

## [BP 1.3.0]

- feat: 安装完整发布入口并支持 GitLab 发布

## [17.3.0] - 2026-11-04

- [product] 骨架安装／升级把项目发布规则、真实驱动及来源收据纳入同一精确计划和事务；缺入口时在安装阶段报告，重复安装复用同一公共 Rust 驱动，避免逐仓编译。
- [product] 原单入口 release 增加明确实例身份的 GitLab 平台支持，复用固定提交、版本准备和接续流程；通过项目 Generic Package 摘要及 Release 链接核验资产，未知写入持久化后先核销，保留原 GitHub 行为。
- [product] 项目原生驱动按显式源码／产物范围生成确定性归档和版本清单，原生版本及内部精确依赖变更在源码事务内处理；现有项目启动方式不变。
- [repo] Forge CLI 17.2.1 → 17.3.0、core 11.2.1 → 11.3.0、workflow 0.13.1 → 0.14.0，均为兼容能力新增；factory 0.12.3 → 0.12.4 修复准备阶段旧清单版本阻断并交付可复用公共收据；BP install 0.7.1 → 0.7.2 兼容可选平台身份并更新包内升级说明。当前为开发候选，安装、真实发布与验收状态以 TODO-055 记录为准。

格式参考 [Keep a Changelog](https://keepachangelog.com/) — 语义化版本按 SemVer：

- **major (X)** — 破坏性变更 / 范式重写
- **minor (Y)** — 新功能（新 hook / 新 skill / 新 rule / 新模板）
- **patch (Z)** — 兼容代码修复 / refactor；是否升版先看实际代码净差异，纯验收文档不触发升版

**层标签**（每条 entry 前缀，让下游一眼看懂该不该 sync，语义见 `AGENTS.md` 项目级专区）：

- `[product]` — 改了 `templates/` / `skills/`，会下沉到下游 → 下游 sync-from-upstream 时**应当**拉取
- `[repo]` — 只改了 bridgeforge-codex 自身配置 / 工具，不下沉 → 下游无关
- `[meta]` — 只改了 `doc/` / `README` / `SKILL.md` 等说明 → 一般无关
- 混合改动并列标，如 `[product][meta]`

> **追溯说明**：v0.1.0 - v0.7.0 基于 git log 历史回溯标记，**git tag 仅从 v0.8.0 开始打**。早期未启用版本号管理是 setup_agent 自打脸问题（要求下游用但自己没用），v0.8.0 修补。

## [BP 1.2.2]

- [product][repo] 修复无代码变化时被文档提交消息触发升版的问题：BP 先比较相对正式发布基线的实际代码净差异，再对相关代码提交判级；验收文档、TODO、索引及普通 Markdown 说明不触发升版，运行 Skill／模板等行为输入仍计入代码影响。
- [product] 无代码变化且版本已发布时，同步源码增量并只读核验原正式 Release、原标签提交、发布标记与全部资产摘要；不依赖本地发布缓存或产物，不重新打包上传。收据中的 commit 保持原发布提交，synchronization_commit 单列本次源码同步提交。
- [repo] 组件：Forge CLI 17.2.0 → 17.2.1、core 11.2.0 → 11.2.1、workflow 0.13.0 → 0.13.1、factory 0.12.2 → 0.12.3、install 0.7.0 → 0.7.1。均为兼容修复；BP 主版本由本次 release 按实际代码修复自动判定，orchestrator 0.16.0、Hook 17.1.0 及其余包不变。不表示用户环境已经安装新版。

## [17.2.1] - 2026-11-03

- [product] 完整发布区分代码净差异和文档同步，支持保持版本号、固定标签与原资产的正式发布复用，并保留推送失败接续和远端篡改拒绝。

## [BP 1.2.1]

- docs: 记录单入口完整发布修复验收与正式发布证据

## [BP 1.2.0]

- [product][repo] 修复完整发布缺少自动升版及推送后才发现旧标签冲突的问题：新增项目原生源码准备协议，BP 根据正式发布基线、累计约定式提交与当前提交消息判定版本，受控更新 VERSION／发布说明后重新构建；候选版本复用，异常版本占用在提交推送前拒绝。
- [product][repo] 发布恢复保留源码事务和旧尝试，完整应用版本后的提交前源码修正可重新准备；已推送且误用更早正式版本的尝试，只有核验旧发布归属与祖先关系后才能建立新候选。不覆盖标签或资产，不恢复旧版本账本。
- [repo] 组件版本：core 11.1.0 → 11.2.0（源码准备协议）；workflow 0.12.1 → 0.13.0（版本事务与发布前核验）；factory 0.12.1 → 0.12.2（组合运行时）；Forge CLI 17.1.1 → 17.2.0（原生自动版本流程）；install 0.6.0 → 0.7.0 与 orchestrator 0.15.0 → 0.16.0（BP 版本适配与内部入口）。Hook 保持 17.1.0，其余包不变。BP 主版本由本次受管 release 按累计改动确定，不在发布前伪称完成。

- [repo] BP 私有本地扩展 `bridgepilot-git-sync` 新增 `release` 模式，默认覆盖全部登记下游，也支持指定子集；逐项目复用单次完整发布入口及远端核验，单项目失败保留现场并继续其他独立项目。普通模式保持提交推送语义。该扩展尚未纳入 BP 安装包，不改变程序版本或宣称已经发布。

## [17.2.0] - 2026-11-03

- [product] 原生发布增加源码版本准备协议、受控版本事务、发布前版本占用检查及旧版本误用的受限恢复；普通 Git 同步保持不升版。
- [repo] core 11.2.0、workflow 0.13.0、factory 0.12.2；Forge CLI 17.2.0，Hook 保持 17.1.0。BP 适配器 install 0.7.0、orchestrator 0.16.0。

## [BP 1.1.1] - 2026-11-03

- [product][repo] 修复提交前失败后的完整发布接续：修正输入后核验 Git 检查点，保留旧尝试原始状态与产物，再准备当前输入；提交成功但推送失败时固定已有提交，只接续推送，已发布阶段继续严格防漂移。
- [repo] 维护性发布包含旧测试链路退役：删除 29 个旧测试／辅助文件，保留当前功能与安全回归，并补齐当前模板、真实运行时和原生来源证明 fixture。
- [repo] 修复派生测试锁文件反复渲染时的表位置漂移，保证版本收口的清单事务可幂等完成；保留事务尾漂移检查。
- [repo] BP 1.1.0 → 1.1.1；组合包引用 BF 17.1.1（source-reference）与 orchestrator 0.15.0（embedded）。不覆盖 bp-v1.1.0，不表示用户环境已安装新版 BF 或 BP。

## [17.1.1] - 2026-11-03

- [product] Forge CLI 17.1.0 → 17.1.1，修复 release 的失败恢复；不增加第二发布入口，不降低标签、产物、固定提交或输入身份校验。
- [repo] workflow 0.12.0 → 0.12.1：补齐阶段、Git／推送目标检查点、原始尝试归档与条件写入；factory 0.12.0 → 0.12.1：工厂发布入口消费修复后的协调器，并修复合并 Cargo 表时保留旧文档位置造成的派生锁不幂等。Hook 17.1.0 与 orchestrator 0.15.0 保持原版本。

## [BP 1.1.0] - 2026-11-03

- [product][repo] `git-sync release` 成为单次 CLI 完整发布入口：接入远端、必要原生构建与打包、提交推送固定源码、正式 GitHub Release 和远端资产核验由同一次调用完成。普通同步保持原行为。
- [repo] BP 原生适配器复用十三项 payload 的 bundle，并发布 package.json；采用 `bp-v1.1.0` 独立 BP 标签，不改写历史 v13.x 等标签。组件为 BF17.1.0（source-reference）与 orchestrator0.15.0（embedded），不代表用户环境已安装 BF。
- [product] 严格解析裸 release 和未知参数；发布未完成不会降级为 synced。相同输入重复调用复用准备结果，上传或发布响应未知先查询；短暂上传故障仅补缺失资产一次，仍失败则保留接续记录。
- [meta] 固定四类暂停条件及最短路径，修正用户级／项目级 Skill 分裂和此前将完整发布授权缩窄为源码同步的记录。
- [repo] 用户级旧官方仓库 URL 仅在 GitHub 证明与当前仓库同一 ID 时接受重命名；即使提交相同也经既有 home 备份／替换事务转为 canonical 来源，正常更新不增加网络查询。

## [17.1.0] - 2026-11-03

| Package | Before | After | Reason |
|---|---|---|---|
| bridgeforge-core | 11.0.1 | 11.1.0 | 新增原生发布资产协议，公共投影剔除项目专属发布入口 |
| bridgeforge-workflow | 0.11.1 | 0.12.0 | 新增单次完整发布编排、GitHub 核验、失败接续与严格解析 |
| bridgeforge-factory | 0.11.1 | 0.12.0 | 工厂 CLI 接通完整发布并声明能力 |
| bridgeforge-cli | 17.0.1 | 17.1.0 | 公共 CLI 完整发布能力与统一入口 |
| bridgeforge-hook | 17.0.1 | 17.1.0 | 随 BF 产品保持公共运行产物版本一致 |
| bridgepilot-install | 0.5.1 | 0.6.0 | 新增 BP 原生发布资产适配器 |
| bridgepilot-orchestrator | 0.14.1 | 0.15.0 | 接通内部 release-prepare 入口 |

BP 主产品 1.0.1 → 1.1.0：新增完整发布能力；其余内部包版本不变。既有 1.0.1 源码提交保持历史事实，本发布包含该清单迁移成果，不复用 1.0.1 表示不同的程序字节。

### 自上次 GitHub 正式 Release v13.1.0 的累计版本

旧 Release 名称沿用当时 BF 13.1.0 的编号，其 BP core 实为原单包 orchestrator 0.5.0。现在 BP 主产品采用独立 1.x 版本线，不把 13.1.0 当作 BP 主程序降版。

| Package | v13.1.0 中版本 | 本次版本 | 累计原因 |
|---|---|---|---|
| bridgeforge-cli / bridgeforge-hook | 13.1.0 | 17.1.0 | Template-only、原生版本解耦、清单迁移与完整发布 |
| bridgeforge-core | 10.2.0 | 11.1.0 | 原生模板规则、编译来源、资产布局及发布协议 |
| bridgeforge-factory | 0.10.1 | 0.12.0 | 原生产物准备、版本核验与完整发布入口 |
| bridgeforge-workflow | 0.9.2 | 0.12.0 | 退役旧配置账本、轻量同步、原生发布与接续 |
| bridgeforge-skeleton | 0.5.2 | 0.7.1 | Template-only、源码及清单布局迁移 |
| bridgeforge-checks | 0.2.2 | 0.3.0 | 检查退出旧 JSON、原生 TODO 合同 |
| bridgeforge-lifecycle | 0.8.3 | 0.8.7 | 原生版本／安装边界与旧发布入口退役 |
| bridgepilot-orchestrator | 0.5.0 | 0.15.0 | 六包拆分、SQLite、独立安装及版本、完整发布适配 |
| bridgepilot-tasks | 新增 | 0.1.0 | 独立任务模型 |
| bridgepilot-storage | 新增 | 0.1.1 | 独立 SQLite 存储及档案隔离 |
| bridgepilot-execution | 新增 | 0.2.0 | 独立执行与核验 |
| bridgepilot-transfer | 新增 | 0.1.0 | 独立同步及换机 |
| bridgepilot-install | 新增 | 0.6.0 | 独立安装、三产品身份及发布资产适配 |

bridgeforge-memory 保持 0.1.1。本表依据 v13.1.0 标签中的原生 Cargo manifests 与本次候选逐包核对，不将中间源码推送冒充 GitHub 安装包发布。

## [BP 1.0.1] - 2026-11-03

- [repo] Forge 分发清单迁至 `source/forge/bridgeforge-manifest.json`；清单源码路径仍相对 BridgePilot 仓库根解析，分发目标、资产身份与历史哈希语义保持不变。
- [repo] 同步 BP 仓库识别、安装与档案隔离保护；旧根清单只保留防覆盖识别，不作为清单读取回退。
- [meta] 更新安装恢复说明：旧 updater 从原生安装入口获取新源码，不复制清单回根目录。
- 组合版本：BP 1.0.0 → 1.0.1，BF 17.0.0 → 17.0.1，orchestrator 0.14.0 → 0.14.1。内部路径迁移与保护修复不改变命令接口和分发格式；本条不代表已经发布或安装。

## [17.0.1] - 2026-11-03

- [product][repo] 统一 Forge 清单路径，更新生成、运行时识别、Hook 触发和共享安装的内容漂移检查；同步公共源码 dogfood。

| Package | Before | After | Reason |
|---|---|---|---|
| bridgeforge-core | 11.0.0 | 11.0.1 | 统一清单路径、旧布局保护识别与运行时定位 |
| bridgeforge-skeleton | 0.7.0 | 0.7.1 | 工厂基线与暂存树识别同步新路径 |
| bridgeforge-lifecycle | 0.8.6 | 0.8.7 | 保留既有入口的工厂识别语义 |
| bridgeforge-workflow | 0.11.0 | 0.11.1 | Git 工作流工厂识别同步新路径 |
| bridgeforge-factory | 0.11.0 | 0.11.1 | 工厂入口与受管准备识别同步新路径 |
| bridgeforge-cli | 17.0.0 | 17.0.1 | CLI 委派与 Skill 检查识别同步新路径 |
| bridgeforge-hook | 17.0.0 | 17.0.1 | 新清单路径触发指令检查 |
| bridgepilot-storage | 0.1.0 | 0.1.1 | 新旧源码布局均拒绝作为用户档案库 |
| bridgepilot-install | 0.5.0 | 0.5.1 | 新路径配置与新旧源码安装覆盖保护 |
| bridgepilot-orchestrator | 0.14.0 | 0.14.1 | 纳入安装与档案保护修复 |

## [BP 1.0.0] - 2026-11-03

首次 BP 主产品源码发布，组件组合为 BF17.0.0／orchestrator0.14.0。既有16.x谱系归BF，不作为BP的前一版本；用户级安装和下游部署另行执行。

- [repo] BP 主产品版本独立为 1.0.0；BF 继续使用原生 CLI manifest 的 17.0.0 候选，orchestrator 由 0.13.0 候选调整为 0.14.0，安装包不再将 orchestrator 版本当作 BP 版本。
- [repo] BP 便携包及安装身份使用 schema 2，显式记录组件版本与交付方式；保留旧 schema 1 的 0.x 读取，按 orchestrator 版本检查迁移。launcher protocol 2 兼容两种安装身份，旧 launcher 的升级与 home claim 纳入恢复事务；跨版本命名空间回退到旧 reader 明确阻断。
- [product][repo] BF 产品版本读取、manifest 和自检从 BP 根 VERSION 解耦；公共与工厂执行器分别核对对应来源指纹，工厂检查公共运行产物时使用公共投影。
- [repo] bridgepilot-install 由 0.4.0 候选调整为 0.5.0，反映不兼容的原生包／安装协议变化。其余前序候选包不重复升版；本次源码发布不更新用户级安装。

## [17.0.0] - 2026-11-03

本节为 BF17.0.0 及同次源码交付的累计改动；17.x 版本谱系归 BF，不作为 BP 主版本。

### Changed

- [product][repo] **BREAKING:** 下游 `.codex` 递归 JSON 统一为 `hooks.json`；退出项目分发合同、版本配置、开发账本、目录覆盖、Hook 旁文件和骨架版本戳，不迁移旧配置续用。
- [product][repo] **BREAKING:** Forge 配置化 develop、release/setup/migration、项目本地公共工具构建及旧自动 cleanup 明确退役；普通受管 Git 同步保留，版本与发布回到项目原生文件与构建流程。BP 旧账本认证明确拒绝，CLI 不再宣称该能力。
- [product] 新增编译期公共源码／锁文件来源证明、Template-only 基线及删除后事务验证；保护并发外部改动、原生 Hook、Skill 和提交扩展，未知 JSON 或运行工具归属不明时阻断。
- [repo] BP／Forge 正式维护源统一位于仓库 `source/orchestrator/` 与 `source/forge/`，补齐 BP 源码安装更新、项目列表及独立清理入口的安装与恢复保护。
- [meta] 四个真实下游已完成 23 份 JSON＋4 个戳的精确退役，原生 Hook 回归、重复更新、Git／业务保护及独立终审通过；2026-11-03 用户验收。真实 GUI、Vault 复制及用户级安装不冒充通过。

### Native package versions since 16.1.0

| Package | Before | After | Reason |
|---|---|---|---|
| bridgeforge-core | 10.2.0 | 11.0.0 | 旧指纹迁移行为退役，新增原生模板规则与编译来源证明 |
| bridgeforge-skeleton | 0.6.0 | 0.7.0 | 基线退出项目旁文件，增加模板及暂存树校验 |
| bridgeforge-checks | 0.2.2 | 0.3.0 | 目录与指令检查退出旧 JSON，TODO 规则原生化 |
| bridgeforge-workflow | 0.9.2 | 0.11.0 | Template-only 事务与普通 Git，退出配置化开发发布／清理入口 |
| bridgeforge-factory | 0.10.1 | 0.11.0 | 新模板规则生成、工厂镜像边界及无旁文件构建 |
| bridgeforge-lifecycle | 0.8.5 | 0.8.6 | 修复同 owner 严格嵌套输入冗余判定，保持冲突保护 |
| bridgepilot-execution | 0.1.0 | 0.2.0 | 旧账本交付认证明确退役，不伪称 Released |
| bridgepilot-install | 0.2.0 | 0.5.0 | 源码更新、入口保护及三版本安装身份和launcher迁移累计变化 |
| bridgepilot-orchestrator | 0.10.0 | 0.14.0 | 项目目录、源码更新、认证退役及BP／组件版本输出分离 |
| bridgeforge-cli / bridgeforge-hook | 16.1.0 | 17.0.0 | 显式原生版本，分发不兼容的BF工具协议，与BP主版本解耦 |

bridgeforge-memory 0.1.1、bridgepilot-tasks／storage／transfer 0.1.0 保持；不重复升级无行为变更的包。此版本是源码发布，四下游工作区仍保留已验收的 16.1.0 本地候选，不自动升级、提交或推送下游。

## [16.1.0] - 2026-11-02

### Added

- [product][repo][meta] 提供 BP 私有骨架升级独立入口

### Release analysis

- Product: 新增 BP 私有 bridgeforge-update 独立入口，由 BP 统一维护双入口的安装、绑定、内容校验与中断恢复；保留原有入口、安装格式和升级编排，增加旧版回退保护，不进入 Forge 共享分发。属于兼容新增，主程序升级至16.1.0；子包已受管收口，不重复升版。
- `bp-execution`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `bp-install`: 0.1.0 -> 0.2.0 (Add a BP-owned independently discoverable upgrade skill with joint install, recovery and rollback protection)
- `bp-storage`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `bp-tasks`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `bp-transfer`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `checks`: 0.2.2 -> 0.2.2 (no_package_version_change)
- `core`: 10.2.0 -> 10.2.0 (no_package_version_change)
- `factory`: 0.10.1 -> 0.10.1 (no_package_version_change)
- `lifecycle`: 0.8.5 -> 0.8.5 (no_package_version_change)
- `memory`: 0.1.1 -> 0.1.1 (no_package_version_change)
- `orchestrator`: 0.9.0 -> 0.10.0 (Expose independent upgrade skill capability and validate the two-entry installation lifecycle)
- `skeleton`: 0.6.0 -> 0.6.0 (no_package_version_change)
- `workflow`: 0.9.2 -> 0.9.2 (no_package_version_change)

## [16.0.0] - 2026-11-02

### Changed

- [product][repo][meta] 拆分 BP 总管职责包并修复受管登记 **BREAKING:**

### Release analysis

- Product: 将原 bridgepilot-orchestrator 大包拆为六个独立私有 Cargo 包，Rust 导入和包职责边界不兼容；保留 bp/bp-launcher 命令、档案格式和安装合同，同时修复 Forge 配置迁移被撤回历史阻断的问题。已验收的拆分及显式 split 生命周期要求稳定主程序升级至16.0.0。
- `bp-execution`: unreleased -> 0.1.0 (First independently registered crate extracted from the former BP monolith; preserve runtime and serialized contracts with explicit Rust import boundaries.)
- `bp-install`: unreleased -> 0.1.0 (First independently registered crate extracted from the former BP monolith; preserve runtime and serialized contracts with explicit Rust import boundaries.)
- `bp-storage`: unreleased -> 0.1.0 (First independently registered crate extracted from the former BP monolith; preserve runtime and serialized contracts with explicit Rust import boundaries.)
- `bp-tasks`: unreleased -> 0.1.0 (First independently registered crate extracted from the former BP monolith; preserve runtime and serialized contracts with explicit Rust import boundaries.)
- `bp-transfer`: unreleased -> 0.1.0 (First independently registered crate extracted from the former BP monolith; preserve runtime and serialized contracts with explicit Rust import boundaries.)
- `checks`: 0.2.2 -> 0.2.2 (Refresh unchanged package coverage after the shared Cargo workspace membership and private BP dependency declarations changed; no package source or interface change.)
- `core`: 10.2.0 -> 10.2.0 (Refresh unchanged package coverage after the shared Cargo workspace membership and private BP dependency declarations changed; no package source or interface change.)
- `factory`: 0.10.1 -> 0.10.1 (Refresh unchanged package coverage after the shared Cargo workspace membership and private BP dependency declarations changed; no package source or interface change.)
- `lifecycle`: 0.8.4 -> 0.8.5 (Fix configuration migration adapter filtering of verified release withdrawal declarations, preserving complete candidate history.)
- `memory`: 0.1.1 -> 0.1.1 (Refresh build coverage for shared workspace membership changes only; memory source, dependency component and native version are unchanged. Preserve 0.1.1.)
- `orchestrator`: 0.8.0 -> 0.9.0 (Extract BP services into five independent crates; retain command package identity and binary interface while Rust module imports move to their owning crates.)
- `skeleton`: 0.6.0 -> 0.6.0 (Refresh unchanged package coverage after the shared Cargo workspace membership and private BP dependency declarations changed; no package source or interface change.)
- `workflow`: 0.9.2 -> 0.9.2 (Refresh unchanged package coverage after the shared Cargo workspace membership and private BP dependency declarations changed; no package source or interface change.)

## [15.0.0] - 2026-11-02

### Added

- [product][repo][meta] 发布 SQLite 任务状态与 BP 私有升级入口 **BREAKING:**

### Release analysis

- Product: Publish the accepted BP status and SQLite migration: deterministic six-column status with stable task numbers, SQLite as the sole online task archive with explicit legacy migration and private snapshot recovery, unified protected BP installation and the private bridgeforge-update skill. Preserve the previously published Forge 14.0.0 implementation and all reconciled development history. The online archive protocol change requires product 15.0.0.
- `checks`: 0.2.2 -> 0.2.2 (Refresh build coverage for unchanged source and native dependencies after the shared locked SQLite dependency merge; preserve current package version.)
- `core`: 10.2.0 -> 10.2.0 (Refresh unchanged core build coverage after adding the locked SQLite dependency to the shared Cargo lock; no core source or API change.)
- `factory`: 0.10.1 -> 0.10.1 (Refresh build coverage for unchanged source and native dependencies after the shared locked SQLite dependency merge; preserve current package version.)
- `lifecycle`: 0.8.4 -> 0.8.4 (Refresh build coverage for unchanged source and native dependencies after the shared locked SQLite dependency merge; preserve current package version.)
- `memory`: 0.1.1 -> 0.1.1 (Refresh build coverage for unchanged source and native dependencies after the shared locked SQLite dependency merge; preserve current package version.)
- `orchestrator`: 0.5.0 -> 0.8.0 (Extend the BP-owned unified Skill with initialization, project registration and explicit handoff modes; add protected user-skill projection and recovery, bounded prerequisite installation with persistent unknown outcomes, and native skill discovery diagnostics. Preserve archive format and legacy portable packages.; Replace the online JSON task archive with SQLite, add deterministic six-column CLI status, stable task numbers, native event tracking and explicit migration.; Correct observed desktop status when a separate native server is notLoaded: retain historical turns, read Goal without mutation and label current observation limits explicitly.; Preserve unknown stop outcomes for active desktops with historical terminal turns, and deduplicate observation only against the latest receipt so Goal state cycles remain current.; Add the BP-private bridgeforge-update skill, its owned package asset and BP routing; Forge product capability was withdrawn as a one-time recovery.)
- `skeleton`: 0.6.0 -> 0.6.0 (Refresh build coverage for unchanged source and native dependencies after the shared locked SQLite dependency merge; preserve current package version.)
- `workflow`: 0.9.2 -> 0.9.2 (Refresh build coverage for unchanged source and native dependencies after the shared locked SQLite dependency merge; preserve current package version.)

## [14.0.0] - 2026-11-01

### Added

- [product][repo][meta] 发布 Forge 14.0.0 并完善公共换行策略

### Release analysis

- Product: 公共骨架新增 Windows bat/cmd 的 CRLF 规则，统一规则合并、零写入证明和发布归属识别，保留项目附加规则；本轮用户明确指定正式版本目标为 14.0.0。
- `checks`: 0.2.2 -> 0.2.2 (消费骨架依赖变化，按真实内容由受管流程处理依赖覆盖刷新，不预设升版。)
- `core`: 10.2.0 -> 10.2.0 (no_package_version_change)
- `factory`: 0.10.1 -> 0.10.1 (工厂消费新骨架及发布归属实现，完成必要调用方验证与依赖覆盖衔接。)
- `lifecycle`: 0.8.3 -> 0.8.4 (发布归属按合同剥离公共换行规则，避免新增公共例外被误计为项目业务变更，同时保留项目差异识别。)
- `memory`: 0.1.1 -> 0.1.1 (no_package_version_change)
- `orchestrator`: 0.5.0 -> 0.5.0 (no_package_version_change)
- `skeleton`: 0.5.2 -> 0.6.0 (公共属性合同新增 bat/cmd CRLF 例外，增量合并保留项目规则，并统一为无文件写入的可证明属性校验。)
- `workflow`: 0.9.2 -> 0.9.2 (同步工作流消费新骨架及生命周期实现，完成必要调用方验证与依赖覆盖衔接。)

## [13.1.0] - 2026-11-01

### Added

- [product][repo][meta] 发布 BridgePilot 跨项目总管并完成产品更名

### Release analysis

- Product: 在保持 Forge 工程入口与既有档案读取能力的基础上，新增 BridgePilot 个人跨项目总管、受控调度、原生归类、开发发布核验、私有档案同步、明确换机交接及可恢复安装升级；Forge 与 orchestrator 分层维护，完成用户明确选择的产品、仓库和源码目录更名。既有 Forge 工具和资产标识保持，GitHub 仓库身份不变，历史任务与 Run 保留；下游适配及物理双机、自然唤醒未验证边界已记录，不据此宣称全部业务验收完成。
- `checks`: 0.2.1 -> 0.2.2 (Preserve package identity while moving maintenance sources under source/forge and adapting owned paths without changing installed interfaces.; Refresh dependency and build coverage for the compatible core process ownership API; no package source behavior changed.)
- `core`: 10.0.2 -> 10.2.0 (Add explicit physical-to-logical Forge source projection and isolated factory membership while retaining installed paths.; Expose the existing owned no-window process-tree API for the private BridgePilot executor without changing its lifecycle behavior.)
- `factory`: 0.10.0 -> 0.10.1 (Preserve package identity while moving maintenance sources under source/forge and adapting owned paths without changing installed interfaces.; Refresh dependency and build coverage for the compatible core process ownership API; no package source behavior changed.)
- `lifecycle`: 0.8.2 -> 0.8.3 (Preserve package identity while moving maintenance sources under source/forge and adapting owned paths without changing installed interfaces.; Refresh dependency and build coverage for the compatible core process ownership API; no package source behavior changed.)
- `memory`: 0.1.0 -> 0.1.1 (Preserve package identity while moving maintenance sources under source/forge and adapting owned paths without changing installed interfaces.; Refresh dependency and build coverage for the compatible core process ownership API; no package source behavior changed.)
- `orchestrator`: unreleased -> 0.5.0 (Introduce private project/task archives, confirmation gates, native-client outbox, owned stdio execution, explicit pause and strict unknown-result reconciliation.; Enforce one execution wall-time budget across handshake, task start and stop acknowledgement; terminate only the owned job at the limit and preserve late or missing results as unknown.; Add bounded resident scheduling, owned worker launch identities, deliberate native writer handoff and evidence-bound read-only report review. Preserve explicit project scope, unknown-state blocking and publication authority.; Add native project membership reconciliation, observed thread heartbeat registration and task-bound managed development/publication evidence verification.; Fix completed-run native client display handoff, retry only pre-RPC local grouping intents under unrelated project contention, and avoid unchanged archive writes while waiting for existing client handoff.; Correct the inline concurrency regression fixture to use the repository-root runtime test directory regardless of Cargo package working directory.; Add opt-in private archive transport, explicit single-controller machine handoff and verified portable installation with recovery. Existing archives remain readable; enrolling custody requires a reader supporting custody-v1.; Separate backup enrolment from controller release and verify early terminal server PID reuse with original launch, supervisor, native-history and OS image evidence; preserve process identities during reconciliation.; Support verified same-identity GitHub repository rename while preserving project history and active-run gates.)
- `skeleton`: 0.5.1 -> 0.5.2 (Preserve package identity while moving maintenance sources under source/forge and adapting owned paths without changing installed interfaces.; Refresh dependency and build coverage for the compatible core process ownership API; no package source behavior changed.)
- `workflow`: 0.9.1 -> 0.9.2 (Preserve package identity while moving maintenance sources under source/forge and adapting owned paths without changing installed interfaces.; Refresh dependency and build coverage for the compatible core process ownership API; no package source behavior changed.)

## [13.0.3] - 2026-10-31

### Fixed

- [product][repo][meta] 修复共享输入配置变更误扩发布范围

### Release analysis

- Product: 按变更的共享输入映射计算发布影响，避免无关包被整体纳入版本覆盖检查；保留实际归属、依赖传播和原有门禁，属于兼容修复。
- `checks`: 0.2.1 -> 0.2.1 (no_package_version_change)
- `core`: 10.0.2 -> 10.0.2 (no_package_version_change)
- `factory`: 0.10.0 -> 0.10.0 (自身源码未变，验证工厂适配层在构建失败和输入漂移时不执行发布，仅刷新依赖覆盖。)
- `lifecycle`: 0.8.1 -> 0.8.2 (修复局部共享输入配置误扩全包检查，保留实际归属、依赖传播和事务保护；兼容修复。)
- `memory`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `skeleton`: 0.5.1 -> 0.5.1 (no_package_version_change)
- `workflow`: 0.9.1 -> 0.9.1 (自身源码未变，验证受影响 Git 同步调用方的目录漂移与最终写入保护，仅刷新依赖覆盖。)

## [13.0.2] - 2026-10-31

### Fixed

- [product][repo][meta] 修复旧测试目录中项目报告导致的骨架升级阻塞

### Release analysis

- Product: 修复已支持骨架升级对旧测试目录中项目报告的误阻断，仅迁移通过既有校验的公共记录与精确命名样本，其余普通文件和报告目录原地保留。保留可见链接、异常类型、公共记录损坏、目标冲突、源文件漂移和回滚保护；无接口或配置不兼容变化。core 已完成受管开发收口与必要验证，用户已验收并授权本次发布，真实下游只读预览通过且未执行升级。
- `checks`: 0.2.1 -> 0.2.1 (Revalidate the unchanged consumer against the corrected core dependency closure; preserve its version when content is unchanged.)
- `core`: 10.0.1 -> 10.0.2 (Keep project reports and opaque report directories in the legacy test-record directory; relocate only validated managed records and event samples, retaining visible-link, type and malformed-input guards.)
- `factory`: 0.10.0 -> 0.10.0 (Revalidate the unchanged consumer against the corrected core dependency closure; preserve its version when content is unchanged.)
- `lifecycle`: 0.8.1 -> 0.8.1 (Revalidate the unchanged consumer against the corrected core dependency closure; preserve its version when content is unchanged.)
- `memory`: 0.1.0 -> 0.1.0 (Revalidate the unchanged consumer against the corrected core dependency closure; preserve its version when content is unchanged.)
- `skeleton`: 0.5.1 -> 0.5.1 (Revalidate the unchanged consumer against the corrected core dependency closure; preserve its version when content is unchanged.)
- `workflow`: 0.9.1 -> 0.9.1 (Revalidate the unchanged consumer against the corrected core dependency closure; preserve its version when content is unchanged.)

## [13.0.1] - 2026-10-31

### Fixed

- [product][repo][meta] 修复骨架升级对项目自有 Hook 文件的保留

### Release analysis

- Product: 修复已支持骨架升级对混合旧工具目录的误阻断：只退役通过既有校验的公共工具，原地保留项目自有 Hook 文件及其忽略规则，并在并发新增项目文件时回滚忽略规则退役。补齐两份已发布公共源码的精确历史证明，保持公共工具校验、项目 Hook 独立维护及原配置接口。已完成子包受管收口、必要验证与 StratusAgent 真实升级验收，本次发布只升级主程序。
- `checks`: 0.2.1 -> 0.2.1 (Revalidate the unchanged consumer against the corrected core/workflow dependency closure; let managed closure retain its version when content is unchanged.)
- `core`: 10.0.0 -> 10.0.1 (Preserve opaque project files and their ignore policy while retiring only receipt-proven public runtime files.)
- `factory`: 0.10.0 -> 0.10.0 (Revalidate the unchanged consumer against the corrected core/workflow dependency closure; let managed closure retain its version when content is unchanged.)
- `lifecycle`: 0.8.1 -> 0.8.1 (Revalidate the unchanged consumer against the corrected core/workflow dependency closure; let managed closure retain its version when content is unchanged.)
- `memory`: 0.1.0 -> 0.1.0 (Revalidate the unchanged consumer against the corrected core/workflow dependency closure; let managed closure retain its version when content is unchanged.)
- `skeleton`: 0.5.1 -> 0.5.1 (Revalidate the unchanged consumer against the corrected core/workflow dependency closure; let managed closure retain its version when content is unchanged.)
- `workflow`: 0.9.0 -> 0.9.1 (Keep private Hook registration independent from public retirement and roll back ignore retirement when project files appear concurrently.)

## [13.0.0] - 2026-10-31

### Changed

- [product][repo][meta] 统一产品清单并保持独立管理边界 **BREAKING:**

### Release analysis

- Product: 合并根 bridgeforge-manifest.json 并移除旧源清单及两个零散配置来源；消费者与安装入口改用分区合同，旧更新器需一次入口刷新。保留管理边界，下游仅生成项目清单；另按追加授权保存BridgePilot演进计划，尚不实施。
- `checks`: 0.2.0 -> 0.2.1 (Dependency coverage refresh only; package source unchanged.; Adapt instruction contract fallback to project_skeleton; installed downstream contract remains unchanged.)
- `core`: 9.0.0 -> 10.0.0 (Replace separate user instruction manifest input with unified product manifest and expose validated section readers.)
- `factory`: 0.8.1 -> 0.10.0 (Consolidate factory source-layout and artifact-roots sidecar inputs into managed-skeleton asset_history and inline content.; Replace three source manifests with one sectioned source and update atomic generation, snapshots and shared installer. Full unchanged final-candidate factory regression passed 37 tests before a test-only PowerShell module-import correction; retain those logs and rerun manifest plus shared-distribution checks.)
- `lifecycle`: 0.8.0 -> 0.8.1 (Dependency coverage refresh only; validate managed contract input binding.; Recognize unified factory source marker without changing downstream lifecycle semantics.)
- `memory`: 0.1.0 -> 0.1.0 (No source change; refresh dependency coverage after core input contract migration.)
- `skeleton`: 0.4.0 -> 0.5.1 (Add optional embedded asset history and inline asset content validation; preserve file-backed contracts and exact retirement protection.; Recognize unified factory source marker; downstream schema and asset ownership remain unchanged.)
- `workflow`: 0.7.0 -> 0.9.0 (Support inline asset content in project synchronization while preserving existing file-backed assets and gitignore merge behavior.; Read project synchronization sources exclusively from unified manifest project_skeleton section; downstream writes remain project-only.)

## [12.0.0] - 2026-10-30

### Added

- [product][repo][meta] 精简发布流程并固定项目 Hook 独立维护边界 **BREAKING:**

### Release analysis

- Product: 精简发布范围核验并复用开发收口；退役 project-hook-migration、项目 Hook 自动构建及旧策略入口，固定项目自有 Hook 独立维护边界；保留项目注册、程序、settings.json 和备份。旧迁移命令及公共构建 API 不再提供，使用方需自行维护项目 Hook，构成主程序不兼容变化。
- `checks`: 0.2.0 -> 0.2.0 (源码未变，仅刷新 skeleton 依赖覆盖并验证布局检查，不重复升级版本)
- `core`: 9.0.0 -> 9.0.0 (no_package_version_change)
- `factory`: 0.8.0 -> 0.8.1 (自身源码未变，仅刷新 lifecycle/workflow 依赖覆盖并验证工厂发布调用链，不重复升级版本; 工厂投影只合并公共 Hook，不再自动改写项目注册；显式退役已删除公共源码镜像)
- `lifecycle`: 0.7.0 -> 0.8.0 (发布预览新增可追溯版本覆盖与实际检查范围，修正 scoped 发布证明范围并细化缺口诊断；既有定向验证保持有效; 源码内容已有受管收口，本次仅刷新 skeleton 依赖覆盖并验证累计骨架归属，不重复升级版本)
- `memory`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `skeleton`: 0.3.0 -> 0.4.0 (删除旧项目 Hook 构建与验证 API，公共基线只校验骨架资产；项目注册、源码和程序独立维护)
- `workflow`: 0.6.0 -> 0.7.0 (修复接管重建时 settings.json 及备份可能进入删除候选的问题，保留内容与写入前漂移保护; 删除项目 Hook 迁移模块与计划收据字段，取消自动编译、注册改写和私有产物搬移；保留事务漂移与公共产物验证)

## [11.0.0] - 2026-10-30

### Added

- [product][repo][meta] 清理构建余留并精确保留当前成品 **BREAKING:**

### Release analysis

- Product: cleanup 改为仅保留当前成品及对应收据，其他 build 内容默认清理；修复真实占用、只读文件和合法字面文件名判断，构建入口显式指定 .build 输出目录。
- `checks`: 0.2.0 -> 0.2.0 (Refresh unchanged consumer coverage against the compatible core cleanup fix; no consumer source or public API change.; Refresh unchanged consumer coverage against the compatible readonly cleanup fix; no consumer source or public API change.; Refresh unchanged consumer coverage against the compatible cleanup literal-path fix; no consumer source or public API change.; Validate necessary dependent build coverage; no independent source change.)
- `core`: 8.0.0 -> 9.0.0 (Fix cleanup false blocking on project cwd/arguments and protected dependency executables; retain target handles, locks and image protections.; Allow authorized readonly cleanup targets through the verified Windows deletion handle without changing attributes; preserve protected hardlinks, access checks, locks and failure reporting.; Validate literal enumerated cleanup paths without manifest glob restrictions; preserve project boundaries, protected paths, native names and ancestor reparse checks for files and directories.; Cleanup build keep-list deletes non-current outputs and retains registered products and receipts.)
- `factory`: 0.7.0 -> 0.8.0 (Refresh unchanged consumer coverage against the compatible core cleanup fix; no consumer source or public API change.; Refresh unchanged consumer coverage against the compatible readonly cleanup fix; no consumer source or public API change.; Refresh unchanged consumer coverage against the compatible cleanup literal-path fix; no consumer source or public API change.; Cleanup build keep-list deletes non-current outputs and retains registered products and receipts.)
- `lifecycle`: 0.7.0 -> 0.7.0 (Refresh unchanged consumer coverage against the compatible core cleanup fix; no consumer source or public API change.; Refresh unchanged consumer coverage against the compatible readonly cleanup fix; no consumer source or public API change.; Refresh unchanged consumer coverage against the compatible cleanup literal-path fix; no consumer source or public API change.; Validate necessary dependent build coverage; no independent source change.)
- `memory`: 0.1.0 -> 0.1.0 (Refresh unchanged consumer coverage against the compatible core cleanup fix; no consumer source or public API change.; Refresh unchanged consumer coverage against the compatible readonly cleanup fix; no consumer source or public API change.; Refresh unchanged consumer coverage against the compatible cleanup literal-path fix; no consumer source or public API change.; Validate necessary dependent build coverage; no independent source change.)
- `skeleton`: 0.3.0 -> 0.3.0 (Refresh unchanged consumer coverage against the compatible core cleanup fix; no consumer source or public API change.; Refresh unchanged consumer coverage against the compatible readonly cleanup fix; no consumer source or public API change.; Refresh unchanged consumer coverage against the compatible cleanup literal-path fix; no consumer source or public API change.; Validate necessary dependent build coverage; no independent source change.)
- `workflow`: 0.5.0 -> 0.6.0 (Refresh unchanged consumer coverage against the compatible core cleanup fix; no consumer source or public API change.; Refresh unchanged consumer coverage against the compatible readonly cleanup fix; no consumer source or public API change.; Refresh unchanged consumer coverage against the compatible cleanup literal-path fix; no consumer source or public API change.; Cleanup build keep-list deletes non-current outputs and retains registered products and receipts.)

## [10.0.0] - 2026-10-30

### Added

- [product][repo][meta] 落实三目录管理、构建缓存与安全清理 **BREAKING:**

### Release analysis

- Product: 严格三目录成为默认合同，工厂与下游受管工具、项目 Hook 及测试编译路径迁移，旧布局需要受管升级，属于主程序不兼容变化；同时交付持久构建缓存、安全历史编译清理和经验证的版本撤回识别。补正工厂基线入口使用已安装合同，定向验证正常、漂移和缺失合同场景，实际完整基线 clean。已发布上限为 9.1.0，选择 10.0.0，不复用撤回版本。
- `checks`: 0.1.0 -> 0.2.0 (默认启用严格三目录及固定运行子目录检查，旧布局需迁移。)
- `core`: 7.1.0 -> 8.0.0 (严格三目录合同改变受管产物路径，新增安全清理、迁移及构建输入身份处理。)
- `factory`: 0.5.0 -> 0.7.0 (工厂工具和构建产物采用严格目录；发布使用持久缓存与分组锁，跳过已撤回发布的占用版本。)
- `lifecycle`: 0.6.0 -> 0.7.0 (新增可验证正式撤回及已发布版本上限保护，适配三目录输入排除与输出路径。)
- `memory`: 0.1.0 -> 0.1.0 (源码未改；受管预览确认 core 依赖及构建覆盖发生必要变化，由受管计划判定是否需要升版。)
- `skeleton`: 0.2.0 -> 0.3.0 (受管工具与项目 Hook 改用分类目录，并验证、迁移和退役旧入口。)
- `workflow`: 0.3.0 -> 0.5.0 (安装与同步落实新目录合同，新增保留当前程序的历史编译清理。)

## [9.1.0] - 2026-10-29

> **已撤回（2026-10-29）**：用户决定废止本次发布，恢复 `31d1451ca5f32a6c4ed129e439e9fb5f9f210070` 的原始 9.0.0 产品内容。当前版本为 9.0.0；以下 9.1.0 内容仅保留为历史记录，不再作为安装目标。三个由 Agent 负责的正式下游已直接迁入 9.0.0，CausisRiskSuite 由用户自行完成。详情见[撤回与恢复记录](doc/1_delivery/legacy-seven-upgrade/requirements_2026-10-29_four-projects.md#910-撤回与-900-恢复2026-10-29)。

### Added

- [product][repo][meta] 新增四项目旧骨架临时升级工具

### Release analysis

- Product: 新增工厂独立临时升级命令，仅允许四个已核实仓库从 7.0.4/7.0.5 升级至 9.x；复用同步事务并绑定来源与 Git 身份，保留普通入口 8.0.0 支持下限、项目配置、漂移检查及回滚。四个隔离 worktree 已验证升级、重复执行零改动和保护文件一致性，TODO-047 已获用户验收。factory 与 workflow 沿用已完成的兼容新增子包版本，本次仅升级主程序。
- `checks`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `core`: 7.1.0 -> 7.1.0 (no_package_version_change)
- `factory`: 0.5.0 -> 0.6.0 (Add a temporary four-repository upgrade command with explicit identity and confirmation checks.)
- `lifecycle`: 0.6.0 -> 0.6.0 (no_package_version_change)
- `memory`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `skeleton`: 0.2.0 -> 0.2.0 (no_package_version_change)
- `workflow`: 0.3.0 -> 0.4.0 (Add explicitly scoped legacy update planning with source identity witnesses; retain normal support floor and transaction guards.)

## [9.0.0] - 2026-10-29

### Changed

- [product][repo][meta] 精简骨架能力与开发同步流程 **BREAKING:**

### Release analysis

- Product: 自 8.0.1 以来累计退役 C01 发布候选准备、C02 批量升级、C03 提案专项检查及无消费者的公开规划接口，骨架支持下限收紧至 8.0.0，并移除同仓库并行 git-sync 互斥保证；这些已接受的不兼容变化要求主程序升级至 9.0.0。同期统一 summary、develop 和 git-sync 共用流程，增加先接入远端再分析发布的协议，减少重复准备和分析，同时保留版本覆盖、历史连续性、当前输入漂移及提交保护。子包沿用已完成的受管收口版本，本次 release 不再次升子包。
- `checks`: 0.1.0 -> 0.1.0 (依赖构建覆盖随受影响包更新；checks 自身内容未变，仅重验，不申请功能升版)
- `core`: 7.1.0 -> 7.1.0 (no_package_version_change)
- `factory`: 0.2.0 -> 0.5.0 (Revalidate unchanged package against the cleaned lifecycle implementation and current dependency/build identity; do not repeat its version bump.; 退役批量升级和提案检查公开入口，受管投影支持已核验资产退役删除; Add staged validation and direct development apply routing; Expose remote-context synchronization capability and preserve factory materialization and failure paths)
- `lifecycle`: 0.2.0 -> 0.6.0 (Remove retired public Rust planning exports and unreachable legacy preview orchestration; preserve active CLI, history guards and regression coverage.; 取消旧实时配置迁移和无消费者公开包装，保留历史校验并修正当前新项目首次配置角色; Share final-candidate task evidence and preserve scoped validation and transaction guards; Expose cumulative product constraints and reuse immutable history while ignoring only terminal session metadata)
- `memory`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `skeleton`: 0.1.0 -> 0.2.0 (受支持骨架下限收紧为 8.0.0，旧项目与未知身份在写入前拒绝)
- `workflow`: 0.1.2 -> 0.3.0 (Revalidate unchanged package against the cleaned lifecycle implementation and current dependency/build identity; do not repeat its version bump.; 退役发布准备与状态接口，保留直接同步发布的核心快照、漂移保护及单项目 8.x 流程; Refresh unchanged caller dependency coverage for lifecycle; no independent source change; Add remote-only integration, plan release once after remote integration, and retire git-sync mutual exclusion)

## [8.0.1] - 2026-10-28

### Changed

- [meta] 记录轻量流程验收并移除临时止血指引

### Release analysis

- Product: 记录 TODO-044 用户验收与 8.0.0 发布事实，删除已获单独授权的工厂临时止血指引，恢复已发布的新轻量开发流程；公共模板、Hook 和子包源码不变。
- `checks`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `core`: 7.1.0 -> 7.1.0 (no_package_version_change)
- `factory`: 0.2.0 -> 0.2.0 (no_package_version_change)
- `lifecycle`: 0.2.0 -> 0.2.0 (no_package_version_change)
- `memory`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `skeleton`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `workflow`: 0.1.2 -> 0.1.2 (no_package_version_change)

## [8.0.0] - 2026-10-28

### Changed

- [product][repo][meta] 精简开发与发布流程并保留版本保护 **BREAKING:**

### Release analysis

- Product: 发布轻量开发与版本覆盖新合同，要求本次必要检查选择并退役旧长期证书能力，保留Git版本事务与Hook保护
- `checks`: 0.1.0 -> 0.1.0 (源码未直接变化，按当前依赖与构建身份补齐版本覆盖，不重复升版)
- `core`: 7.0.1 -> 7.1.0 (新增受管构建快照借用与来源核验接口，兼容现有调用方并减少重复捕获)
- `factory`: 0.1.3 -> 0.2.0 (切换任务检查选择与版本覆盖能力合同，退役旧长期证书写入标签并复用已捕获快照)
- `lifecycle`: 0.1.4 -> 0.2.0 (开发分析要求选择必要检查，版本记录改为内容依赖构建覆盖，永久退役长期认证硬门槛并保留事务保护)
- `memory`: 0.1.0 -> 0.1.0 (源码未直接变化，补齐共享依赖和构建身份覆盖，保留原生Memory行为与版本)
- `skeleton`: 0.1.0 -> 0.1.0 (源码未直接变化，补齐依赖构建覆盖并保留骨架资产和Hook保护，不重复升版)
- `workflow`: 0.1.1 -> 0.1.2 (适配任务选择的受管夹具和版本覆盖诊断，保留发布计划复用及输入漂移保护)

## [7.0.5] - 2026-10-27

### Fixed

- [product][repo][meta] 修复换行导致的开发收口与发布误判

### Release analysis

- Product: 兼容修复：develop 与 release 共用 Git 证明的换行内容摘要，保守兼容旧证据并保留真实变更及事务漂移保护
- `checks`: 0.1.0 -> 0.1.0 (本次公共实现、投影或检查输入更新后受管重验，包内容未直接修改，由工具判定仅重验，不重复升版)
- `core`: 7.0.1 -> 7.0.1 (本次公共实现、投影或检查输入更新后受管重验，包内容未直接修改，由工具判定仅重验，不重复升版)
- `factory`: 0.1.2 -> 0.1.3 (工厂入口声明与公共 CLI 一致的换行证据能力)
- `lifecycle`: 0.1.3 -> 0.1.4 (修复开发与发布的换行证据误判，保留历史认证、实际变化和事务保护)
- `memory`: 0.1.0 -> 0.1.0 (本次公共实现、投影或检查输入更新后受管重验，包内容未直接修改，由工具判定仅重验，不重复升版)
- `skeleton`: 0.1.0 -> 0.1.0 (本次公共实现、投影或检查输入更新后受管重验，包内容未直接修改，由工具判定仅重验，不重复升版)
- `workflow`: 0.1.1 -> 0.1.1 (本次公共实现、投影或检查输入更新后受管重验，包内容未直接修改，由工具判定仅重验，不重复升版)

## [7.0.4] - 2026-10-26

### Fixed

- [product][repo][meta] 修复跨会话开发证据与共享锁导致的发布误阻断

### Release analysis

- Product: 修复跨会话身份导致的开发证据误失效及无关共享锁文件连带阻断，补齐声明构建输入和发布写入前保护，保留旧认证安全校验；支持零写入外部分析预览，已通过真实 Stratus 补验与两轮 dry-run。
- `checks`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `core`: 7.0.1 -> 7.0.1 (既有 core-unit 检查输入显式包含本次修改的生命周期与工作流源码，仅重新验证；包内容与版本保持不变。; 补齐 core-unit 对新增 development_inputs 模块的显式检查输入并实际重验；包内容与版本保持不变。)
- `factory`: 0.1.1 -> 0.1.2 (工厂入口声明可移植开发证据及只读外部分析能力，使用修复后的公共生命周期实现。)
- `lifecycle`: 0.1.2 -> 0.1.3 (修复会话元数据导致的证据误失效、共享锁依赖范围及声明构建输入覆盖；保留真实验证和事务保护。)
- `memory`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `skeleton`: 0.1.0 -> 0.1.0 (既有 skeleton-unit 检查输入包含更新后的 templates/managed-skeleton.json，仅重新验证；包内容与版本保持不变。)
- `workflow`: 0.1.0 -> 0.1.1 (在 git-sync 计划复用和正式写入前保留并核验声明构建目录快照，防止被忽略成员变化绕过发布检查。)

## [7.0.3] - 2026-10-26

### Fixed

- [product][meta] 明确开发收口与完成状态判定

### Release analysis

- Product: 修复 develop 小修、额外包及失败中断场景的收口遗漏和完成状态表达；保留既有验证与 release 门槛，工程验证和受管重验已通过并获得用户验收。
- `checks`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `core`: 7.0.1 -> 7.0.1 (no_package_version_change)
- `factory`: 0.1.1 -> 0.1.1 (Revalidate the registered develop Skill and distribution inputs after completion-state workflow clarification; factory source and API are unchanged.)
- `lifecycle`: 0.1.2 -> 0.1.2 (no_package_version_change)
- `memory`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `skeleton`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `workflow`: 0.1.0 -> 0.1.0 (no_package_version_change)

## [7.0.2] - 2026-10-25

### Fixed

- [product][repo][meta] 修复骨架升级后的发布收口兼容性

### Release analysis

- Product: 修复骨架升级后旧收口算法和 Windows 换行转换导致的 release 兼容误判；保留真实业务变化阻断，已通过回归并获得用户验收。
- `checks`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `core`: 7.0.1 -> 7.0.1 (Revalidate affected evidence after lifecycle compatibility, test policy or public projection changes; no package API or source change.)
- `factory`: 0.1.1 -> 0.1.1 (Revalidate affected evidence after lifecycle compatibility, test policy or public projection changes; no package API or source change.)
- `lifecycle`: 0.1.1 -> 0.1.2 (Compatible closure algorithm upgrade and formal-release certificate reuse with Git-normalized input identity; retain changed inputs and Python environment gates.)
- `memory`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `skeleton`: 0.1.0 -> 0.1.0 (Revalidate affected evidence after lifecycle compatibility, test policy or public projection changes; no package API or source change.)
- `workflow`: 0.1.0 -> 0.1.0 (Revalidate affected evidence after lifecycle compatibility, test policy or public projection changes; no package API or source change.)

## [7.0.1] - 2026-10-25

### Fixed

- [product][repo][meta] 修复骨架路径迁移后的发布分类

### Release analysis

- Product: 修复同一受管资产路径迁移被误判为业务发布输入，保留 seed、项目区域及未知文件的归属检查；补齐实际 project-sync 到 release-preview 的累计迁移回归并修正固定版本测试。属于兼容修复，lifecycle 已完成 0.1.0 到 0.1.1 的开发收口。
- `checks`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `core`: 7.0.1 -> 7.0.1 (Revalidate existing package evidence after managed projection/build input changes; no package source or public contract change.)
- `factory`: 0.1.1 -> 0.1.1 (Revalidate existing package evidence after managed projection/build input changes; no package source or public contract change.)
- `lifecycle`: 0.1.0 -> 0.1.1 (Compatible repair of verified managed-asset relocation classification; preserves project ownership and release closure checks.)
- `memory`: 0.1.0 -> 0.1.0 (no_package_version_change)
- `skeleton`: 0.1.0 -> 0.1.0 (Revalidate existing package evidence after managed projection/build input changes; no package source or public contract change.)
- `workflow`: 0.1.0 -> 0.1.0 (Revalidate existing package evidence after managed projection/build input changes; no package source or public contract change.)

## [7.0.0] - 2026-10-25

### Changed

- [product][repo][meta] 拆分源码子包并统一版本收口与分发 **BREAKING:**

### Release analysis

- Product: Extract the accepted nine-package source workspace, change public Rust import and build paths, relocate Skills, isolate public and factory distribution, and retire legacy semantic asset migration.
- `checks`: unreleased -> 0.1.0 (New independent package for existing checks plus extracted instruction and encoding rules.; Revalidate unchanged package against the updated core projection dependency; no independent package implementation or interface change.)
- `core`: 6.0.0 -> 7.0.1 (Extract former core business modules into dedicated packages; public Rust import paths and API ownership change.; Read the unchanged downstream hook ignore template from templates/hooks/.gitignore.)
- `factory`: unreleased -> 0.1.1 (New private factory package for manifests, source projection, dogfood, runtime preparation and Git transaction adaptation.; Bind manifest generation and factory Git plans to the relocated hook ignore template; preserve asset identity and install target.)
- `lifecycle`: unreleased -> 0.1.0 (New independent package for native package discovery, mixed version roles, provenance, development closure and release planning.; Revalidate unchanged package against the updated core projection dependency; no independent package implementation or interface change.)
- `memory`: unreleased -> 0.1.0 (New independent package preserving native Memory synchronization, remote ownership and background worker behavior.; Revalidate unchanged package against the updated core projection dependency; no independent package implementation or interface change.)
- `skeleton`: unreleased -> 0.1.0 (New independent package preserving skeleton baselines, merge semantics and project Hook isolation.; Revalidate unchanged package against the updated core projection dependency; no independent package implementation or interface change.)
- `workflow`: unreleased -> 0.1.0 (New independent package preserving public Git/project synchronization, artifact preparation and retirement transactions.; Revalidate unchanged package against the updated core projection dependency; no independent package implementation or interface change.)

## [6.0.0] - 2026-10-24

### Added

- [product][repo][meta] 分离子包开发收口与主程序发布并强化运行时保护 **BREAKING:**

### Release analysis

- Product: 子包版本改由 develop 验证收口，release 仅升级主程序并阻断未收口子包、公告全部累计版本变化；同时交付已验收的工厂运行时准备、Hook 路径防护、收据正确性和扫描优化。新发布门槛与旧发布分析合同不兼容，按已确认模型升级主版本。

## [5.0.1] - 2026-10-23

### Fixed

- [product][repo][meta] 修复累计骨架差异归属并补充回归验证

### Release analysis

- Product: 统一累计发布差异与骨架归属的正式发布比较起点，修复已提交骨架误报未归属及已提交项目定制遗漏；保留合同校验与未知输入阻断，并补充回归和验收记录。

## [5.0.0] - 2026-10-23

### Added

- [product][repo][meta] 统一发布模型并接续历史分界 **BREAKING:**

### Release analysis

- Product: Retire synchronized publishing and content-free package bumps; require the product-packages contract and integrate its one-time historical cutover into governed updates.

## [4.0.2] - 2026-10-23

### Changed

- [product][repo][meta] 批量复用历史对象并减少发布输入重复读取

### Release analysis

- Product: 优化现有发布与共享归属补正的实现：批量读取已登记历史输入，单次分析按 blob OID 复用不可变内容，并复用固定 HEAD 分类器；保留基线、归属、当前输入、指纹、版本、锁、Hook 与 Git 事务语义。可选内存诊断仅用于观测，不改变默认发布行为。

## [4.0.1] - 2026-10-23

### Fixed

- [product][repo][meta] 修复历史共享源码归属补正与迁移记账

### Release analysis

- Product: 修复历史 Cargo 静态共享源码仅补路径而缺失 shared_inputs 的问题，分别证明历史与当前消费者；保留显式输入角色、已发布基线与原子指纹保护，并修复推导声明误触发业务变更及旧配置缺省共享字段兼容。

## [4.0.0] - 2026-10-23

### Added

- [product][repo][meta] 默认启用测试布局检查并精简工厂开发收口 **BREAKING:**

### Release analysis

- Product: [product] 默认启用公共测试布局规则，无配置项目原来可提交的嵌套错放 tests 路径现在会阻断；保留 schema 1 差异配置、受管例外和 A 模式，按需读取避免普通提交额外 Git 进程。[repo][meta] 工厂开发按影响范围分层验证和复用证据，发布准备不再是开发完成前置。

## [3.1.0] - 2026-10-23

### Added

- [product][repo][meta] 合并 artifact-layout 通用检查并优化同步身份查询

### Release analysis

- Product: Adds project-owned artifact-layout policy, staged impact checks and advisory edit integration; retains the approved A workflow and Git protections, with batched identity queries removing measured synchronization regression.

## [3.0.1] - 2026-10-22

### Fixed

- [product][repo][meta] 发布同步确认、指纹与历史源码归属修复

### Release analysis

- Product: 修复 stat 假脏导致的发布分析指纹漂移、统一同宿主执行与单次确认合同，修复历史 Cargo 外置源码归属和迁移基线补正，并衔接旧升级协议；保持既有发布策略与公开接口兼容。

## [3.0.0] - 2026-10-22

### Added

- [product][repo][meta] 发布 schema4 双策略及 Rust Python 支持 **BREAKING:**

### Release analysis

- Product: 发布合同统一为schema4，schema1–3退出日常发布并要求受控迁移；两种策略共用Rust/Python，构成已接受的配置使用要求变化。

## [2.7.0] - 2026-10-21

### Added

- [product][repo][meta] 复用公共更新产物并精简项目更新事务

## [2.6.2] - 2026-10-21

### Fixed

- [product][repo][meta] 补认历史项目级文件发布归属

## [2.6.1] - 2026-10-20

### Changed

- [product][repo][meta] 优化骨架维护构建复用与 Git 同步编排

## [2.6.0] - 2026-10-19

### Added

- [product][repo][meta] 支持 Rust 与 Python 通用包生命周期发布

## [2.5.2] - 2026-10-19

### Fixed

- [product][repo][meta] 修复 Rust 新包发布并减少同步重复检查

## [2.5.1] - 2026-10-17

### Fixed

- [product][repo][meta] 修复 Rust 独立发布的历史锁迁移校验范围

### Changed

- [product][repo][meta] 保存 git-sync 历史锁迁移排障与换机交接

## [2.5.0] - 2026-10-16

### Added

- [product][repo][meta] 增加 git-sync 首次配置引导并修复 Cargo 隐式成员发现

## [2.4.0] - 2026-10-16

### Added

- [product][repo][meta] 支持显式配置的 Rust 独立包发布与依赖升版传播

## [2.3.1] - 2026-10-12

### Changed

- [product][repo][meta] 缩短同步编排并增加内部耗时

## [2.3.0] - 2026-10-11

### Added

- [product][repo][meta] 统一待办收口与归档判定并归位严格 JSON 解析器

## [2.2.2] - 2026-10-11

### Changed

- [product][repo][meta] 分离同步内容职责并完成 Memory 基线验收

## [2.2.1] - 2026-10-11

### Changed

- [product][repo][meta] 收拢共享解析构建与同步收尾并优化索引解析

## [2.2.0] - 2026-10-10

### Added

- [product][repo][meta] 新增独立构建产物缓存并完成工厂职责重构

### Changed

- [product][repo][meta] 保存工厂重构清单与换机交接

## [2.1.0] - 2026-10-09

### Added

- [product][meta] 新增重构扫描并精简开发验证流程

## [2.0.3] - 2026-10-09

### Fixed

- [product][repo][meta] 解耦 Git 同步和可选升版的开发验收依赖

## [2.0.2] - 2026-10-09

### Fixed

- [product][repo][meta] 完善旧项目发布接入诊断并保留版本基线保护

## [2.0.1] - 2026-10-09

### Fixed

- [product][repo][meta] 普通 Git 同步仅提交并要求显式 release 才升版

## [2.0.0] - 2026-10-08

### Added

- [product][repo][meta] 重构经验沉淀与轻量发布，退役会话快照 **BREAKING:**

## [1.23.1] - 2026-10-08

### Changed

- [product][repo][meta] 复用工厂构建产物并统一 release 升版入口

## [1.23.0] - 2026-10-08

### Added

- [product][repo][meta] 分离日常同步与显式发布并按累计改动统一升版

## [1.22.0] - 2026-10-02

### Added

- [product][repo][meta] 新增自主任务托管与周额度预算

## [1.21.0] - 2026-10-02

### Added

- [product] 统一任务预算的 token 与周额度百分比输出；confirm 维护唯一估算规则，开发、托管和协作流程复用分配置系数与整包合计。
- [product] 支持本机临时系数和有效样本校准约定，区分账户周额度与购买 credits；个人经验值不进入公共分发。

## [1.20.0] - 2026-10-02

### Added

- [product] 新增 `autopilot` Skill：单项目自然语言或多对话链接输入，在新对话继承确认结果、完成开工预检、统一调度与验收；复用已有 Skill 和 Hook，默认本地未提交交付。
- [product] 统一任务包预算与恢复规则：一次整体 token 停止阈值、时间仅估算、在途超额明确披露、局部阻塞继续独立任务，保持原生 Goal 生命周期和累计消耗。
- [meta] 增加托管调用示例、需求验收记录与行为验证场景；正式用户分发仍遵守 canonical main 来源约束。

## [1.19.0] - 2026-09-27

### Added

- [product][repo][meta] 管理用户级AGENTS统一分发与备份回滚

## [1.18.0] - 2026-09-27

### Added

- [product] 用户级 `~/.codex/AGENTS.md` 采用仓库统一模板；获准维护时相同内容不写，不同内容备份后覆盖。受管 Rust 校验与暂存接入现有分发事务，成功保留旧文件，失败或中断回滚；项目 AGENTS 公共区与专区规则不变。
- [product][meta] 新增用户指令独立资产清单、分发收据及旧薄入口过渡步骤；说明本地编辑覆盖、备份位置和新会话加载边界。

## [1.17.8] - 2026-09-08

### Fixed

- [product][repo][meta] 修复 Skill 账本 BOM 读取误报

## [1.17.7] - 2026-09-08

### Fixed

- [product] Skill 账本检查兼容 UTF-8 BOM，避免误报合法账本无法读取；保留损坏 JSON、格式错误和 Skill 内容漂移检查，不改写用户账本。

## [1.17.6] - 2026-09-08

### Changed

- [meta] 记录正式安装与原生记忆自动同步验收

## [1.17.5] - 2026-09-08

### Fixed

- [product][repo][meta] 修复原生记忆自动同步并支持项目 Hook 独立依赖

## [1.17.4] - 2026-09-08

### Fixed

- [product] Native Memory 自动恢复损坏的后台任务与 pending 登记并保留原件；Windows 使用进程出生时间识别 PID 复用，避免长期误判任务仍在运行。
- [product] SessionStart 接入去重失败提醒；状态损坏或基线缺失不再显示健康，busy 不再抹掉失败收据；基线更新中断可按可信收据恢复。

## [1.17.3] - 2026-09-08

### Fixed

- [product] Native Memory 在 Windows 原子替换文件时使用规范化长路径，避免深层同步快照误报路径不存在。
- [repo] Memory 后台句柄测试隔离其他并行测试的句柄继承，并等待探针进程完全退出后清理。

## [1.17.2] - 2026-09-08

### Fixed

- [product] 独立项目 Hook 支持 build.rs 在本次临时 OUT_DIR 生成的源码，按编译依赖清单捕获实际引用文件并核验自检期间内容稳定；继续拒绝工程外文件、输出目录外文件及链接绕过，旧单文件模式不放宽。

## [1.17.1] - 2026-09-08

### Fixed

- [product] 项目 Hook 保留路径统一按大小写无关方式校验，阻止 `.CARGO` 等写法绕过工作区、待写入文件与暂存区检查；相似但不同的名称仍可使用。

## [1.17.0] - 2026-09-08

### Added

- [product] 项目 Rust Hook 支持项目自有 Cargo.toml、Cargo.lock 和完整源码目录，额外依赖无需修改骨架；保留旧单文件模式，独立工程输入纳入构建指纹、暂存区检查和漂移阻断，继续锁定构建、Windows 无窗口入口及事务安装。

## [1.16.0] - 2026-09-07

### Added

- [product][repo][meta] 增加持续高耗能提醒并统一待办记录入口

## [1.15.0] - 2026-09-07

### Added

- [product] Stop Hook 按主对话持久记录连续高耗能回合：GPT-6 Astra 的 High 及以上强度，或 Fast，每满 10 轮显示一次非阻断提醒；重复回调不重计，普通档和未知状态中断连续性。只读获取实际回合设置，不自动调整模型、强度或速度，不调用额外模型。Fast 日志适配失败时记录未知。

## [1.14.22] - 2026-09-07

### Changed

- [product] todo 固定写入项目 `doc/0_architecture/TODO-INDEX.md`，沿用已有格式和编号；缺失时创建并登记索引，重复事项精确更新，未确认想法仅记录待确认，不再分流创建 Bug 或 delivery 文档。

## [1.14.21] - 2026-09-07

### Changed

- [meta] 记录持续高耗能设置提醒待办

## [1.14.20] - 2026-09-07

### Fixed

- [product][repo][meta] 固化原生 Memory 本机索引与同步边界

## [1.14.19] - 2026-09-07

### Fixed

- [product][repo][meta] 将 Codex 自维护的根 `MEMORY.md`、`memory_summary.md`、`raw_memories.md` 固化为本机文件：新快照、远端发布、三方基线和冲突选择均排除它们，恢复时事务保留本机字节；旧快照继续完整验真后兼容投影，其余 Memory 文件保持不透明字节合并同步。

## [1.14.18] - 2026-09-06

### Fixed

- [product][repo][meta] 精简骨架协作流程并修复快照与Hook检查

## [1.14.17] - 2026-09-06

### Fixed

- [product] develop 的 L 级顺序任务默认由主对话复用调研并实施，取消固定的调研、实现 Agent 交接，保留独立审计；普通任务的交付收据区分无需审计与必需审计尚未完成。
- [product] sync-docs 默认由主对话定位文档，仅在独立任务及授权、预算允许时委派，保留只读预览和原文核对边界。
- [meta] 课题五复用现有行为用例与交付记录；规则一致性与模型行为分别验收，预算及 summary 简化仍待证据。

## [1.14.16] - 2026-09-06

### Fixed

- [product] Hook 调度器保留 Map 标脏与重建失败的诊断、失败码和直接检索回退提示，其余编辑检查与快照仍继续；同一编辑事件的编码和指令公共检查只执行一次，保留全部目标的专项检查。
- [product] apply_patch 虚拟事件保留逐文件、逐修改块的新侧内容与新增行范围，使坏味道软提醒覆盖实际新增代码，不从删除内容、未改动上下文或跨块拼接制造提示。
- [product] 跨项目写入拦截说明真实的目标项目执行路径，不再要求用户确认后原样重复重试；现有安全判定保持。
- [meta] 课题四复用定向测试与交付记录，区分扫描次数、小夹具耗时及尚未完成的真实自动触发验证。

## [1.14.15] - 2026-09-06

### Fixed

- [product] 快照与启动状态使用同一次 Git 查询，保留 HEAD、未知状态和无上游的区别；快照文件以独占创建避免同秒覆盖，自动清理仅作用于可识别的自动状态记录，保留手动交接和未知旧文件。
- [product] 启动提示与 resume 共用只读交接选择入口；snapshot 使用生成收据的确切路径，resume 核验 HEAD 及下一步相关文件，旧快照缺字段不再被当作状态一致。
- [meta] 课题三复用现有测试与行为场景记录，区分定向验证、模型对照和用户级安装及下游传播。

## [1.14.14] - 2026-09-06

### Fixed

- [product] 将 find-doc 输出规则合并回单文件入口，退役旧格式 reference 及其分发登记，移除旧交付路径、失效 rules 字典与固定检索工具名；状态结论读取实际文档字段和正文，不从目录推断完成。
- [meta] 在既有交付主题记录课题二的检索链修复、定向核验与尚未安装和行为对照的边界。

## [1.14.13] - 2026-09-05

### Changed

- [product] 精简公共 AGENTS，按授权、证据、环境、信息承载和验证组织常驻规范；复用有效决定与证据，取消固定检索工具假设，完整迁移及总结流程由已有 Skill 承接。
- [product] 迁移中断后核验可见的完整决定和源/目标现场，仅重核失效部分；保留全部确认前零写入、完整 manifest、指纹检查和事务回滚，不新增恢复状态。
- [product] 指令检查使用受管公共区完整 hash，不再重复维护公共章节标题清单；保留区域标记、项目标题、编码、围栏和镜像检查。
- [repo][meta] 同步工厂公共区、指令架构说明和上游更新手册，补充个人/骨架组合行为用例；用例静态检查不代表模型行为验证通过。个人 AGENTS 由用户单独授权修改，不纳入骨架分发。

## [1.14.12] - 2026-09-05

### Changed

- [product][repo][meta] 校准骨架执行边界并补齐升级验证

## [1.14.11] - 2026-09-05

### Fixed

- [product] 调研与审计角色严格只读、职责不暗示算力；安全退役机械 Git 子角色，未知内容或项目引用阻断升级，漂移与失败保留原文件。
- [repo] 角色与 Skill 维护约束对齐当前分发登记，移除过期中央 routing 要求。
- [repo][meta] 复用真实合同测试补组合升级与幂等断言，新增隔离行为用例；用例校验不代表模型对照已执行。

## [1.14.10] - 2026-09-05

### Fixed

- [product] 骨架入口先分流咨询、诊断与维护；只读查询和文档预览不触发产品更新或索引刷新。

## [1.14.9] - 2026-09-05

### Fixed

- [product] 精简并统一入口与 Skill 的取证、授权继承、澄清及暂停恢复规则，取消重复开工确认。

## [1.14.8] - 2026-09-05

### Changed

- [meta] 记录原生记忆自动同步全生命周期验收证据

## [1.14.7] - 2026-09-05

### Fixed

- [product][repo][meta] 修复原生记忆后台同步的句柄继承与关闭超时

## [1.14.6] - 2026-09-05

### Fixed

- [product][repo][meta] 修复原生记忆 Hook 的 PowerShell 启动语义

## [1.14.5] - 2026-09-05

### Fixed

- [product][repo][meta] 迁移原生记忆旧版官方 Hook

## [1.14.4] - 2026-09-05

### Fixed

- [product][repo][meta] 修复原生记忆快照排序兼容与自动同步

## [1.14.3] - 2026-09-05

### Fixed

- [product][repo][meta] 修复受管 Markdown 多表误判

## [1.14.2] - 2026-09-05

### Fixed

- [product][repo][meta] 修复干净工厂同步跳过运行时自愈

## [1.14.1] - 2026-09-04

### Fixed

- [product][repo][meta] 项目 Map 移入 runtime 并退役 Git 跟踪

## [1.14.0] - 2026-09-04

### Added

- [product][repo][meta] 自动维护项目地图并迁移原生 Memory 状态

## [1.13.0] - 2026-09-04

### Added

- [product] 新增由 Rust Hook 自动维护的项目地图：根据当前项目事实生成 `.codex/find-doc.map.md` 与 `.codex/sync-docs.map.md`，使用输入指纹、原子写入和字节级幂等避免无意义改写。
- [product] PostEdit 仅登记相关输入变脏，Stop 与 SessionStart 静默补齐地图；同时提供严格的 `project-map ensure-current` 路由供 Skill 即时修复，失败只在严格调用时返回错误。
- [product][repo][meta] `$find-doc` 与 `$sync-docs` 改为消费自动索引并保留无索引降级路径；旧手写地图按已确认迁移策略整体重建，不再要求用户维护映射，同时补齐 Template/dogfood、架构说明与回归测试。

## [1.12.6] - 2026-09-04

### Fixed

- [product] 修复原生 Memory 同步升级后遗失旧状态的问题：首次受权运行会从历史 `memory-sync` 目录安全迁移远端授权、合法基线、pending 与当前活动冲突，并以完成收据保证幂等，禁止复活已解决的旧冲突或复制 worker、锁、健康状态及冲突历史。
- [product] Hook runtime 收据改为在迁移、授权、pending 登记和隐藏 worker 启动全部成功后才完成；新增 dispatch attempt、配置/触发/运行三层状态，`memory-sync status` 改为纯只读。
- [repo][meta] 同步 Template/dogfood、版本、架构说明及无网络回归，锁定 SessionStart、Stop、SessionEnd 的既有命令、超时与异步合同。

## [1.12.5] - 2026-09-04

### Fixed

- [product][repo][meta] 修复原生 Memory Hook 的 Windows 路径分隔符误报

## [1.12.4] - 2026-09-03

### Fixed

- [product][repo][meta] 修复目录级 AGENTS 文档检查并记录构建诊断

## [1.12.3] - 2026-09-03

### Fixed

- [product] 修复文档结构检查误拒绝 `doc/AGENTS.md`、导致 Git 提交被拦截的问题；允许普通文件形式的目录级指令，同名目录、其他未允许的文件和第七层目录仍会被拒绝。
- [repo] 同步工厂镜像、产品版本及分发清单，补充 flat / milestone 布局与非法顶层条目的回归测试。

## [1.12.2] - 2026-09-03

### Fixed

- [product][repo][meta] 修复项目 Hook 登记与 Codex 配置兼容性

## [1.12.1] - 2026-09-03

### Fixed

- [product] 项目 Rust Hook 登记迁入项目所有的 `.codex/project-hooks.json`；原生 `hooks.json` 不再携带 Codex 不接受的骨架顶层字段。升级事务支持旧登记迁移、双份冲突阻断和输入漂移检查，暂存区校验读取独立登记。
- [repo][meta] 同步 dogfood、锁文件中的产品版本、说明和兼容性回归；不改变用户级 Hook 信任及项目业务实现。

## [1.12.0] - 2026-09-03

### Added

- [product][repo][meta] 支持项目自有 Rust Hook 的事务安装

## [1.11.0] - 2026-09-03

### Added

- [product] 项目自有 Rust Hook 使用显式注册，在受管锁定 workspace 的隔离快照中编译；二进制、注册、收据纳入升级事务，校验输入漂移及 Windows 无控制台入口，不回退 Python。
- [repo][meta] 同步工厂镜像并增加构建、注册、输入流和所有权回归；Assist 业务移植仅在隔离测试 worktree，正式下游迁移与发布仍须完成后续确认。

## [1.10.0] - 2026-09-03

### Added

- [product][repo][meta] 新增项目知识库层并保障升级资产保留

## [1.9.0] - 2026-09-03

### Added

- [product][repo] 新增固定第六层 `doc/5_project_knowledgebase/`：初始化与升级提供空目录，知识正文和话题索引保持项目所有权；允许 legacy Rule / Memory 经逐源确认迁入，仍校验索引、路径、hash 和事务回滚。
- [product][meta] 明确知识资料不套用交付验收或自动归档规则；公共 AGENTS、索引与迁移指引同步。兼容性基线保持 1.8.6。

## [1.8.10] - 2026-09-02

### Fixed

- [product][repo][meta] 统一上游反哺授权边界

## [1.8.9] - 2026-09-02

### Changed

- [product][repo] 将项目改动与上游反哺的授权边界纳入公共 AGENTS：仅获本项目授权时不得夹带上游或其他项目写入；反哺必须先说明影响、收益与风险并获明确授权，未授权仅记录后续候选。工厂公共区同步，兼容基线保持 1.8.6。
- [meta] 补充反向回灌文档中的公共规则入口；新增公共区与工厂镜像一致性回归，并核对迁移后下游公共区包含该规则。

## [1.8.8] - 2026-09-02

### Fixed

- [product][repo][meta] 修正旧骨架脚本分类与注册退役

## [1.8.7] - 2026-09-02

### Fixed

- [product][repo][meta] 固定升级基线并保护旧项目资产

## [1.8.6] - 2026-09-02

### Fixed

- [product] 固定升级分界线为 1.8.6：低基线直接重建最新骨架，基线及以上兼容更新，不随发布抬高分界线。
- [product] 旧 Markdown 缺少新版受管章节或沿用同列数旧表头时可升级，保留项目索引和自有内容；歧义继续阻断。
- [product] 两条升级路径均要求旧 Rule/Memory 逐文件确认；未确认不创建项目锁文件，Apply 前重新核对完整源清单。

## [1.8.5] - 2026-09-02

### Changed

- [product][repo][meta] 完成骨架 Rust 化并修复同步与迁移架构问题

## [1.8.4] - 2026-09-02

### Fixed

- [product] 修复 Memory 冲突覆盖期间新增内容、显式参数绕过授权、Git attributes 改变快照字节、TOML 表重复和过期冲突标记；恢复保留原目录备份。
- [product] 修复相似前缀 Hook 注册误删、退役目录阻断后续升级、Git 推送目标判定及项目 Skill 检查路径；编码检查读取真实 index 字节，敏感文件保护枚举完整文件，异步测试不再推断成功。
- [product][repo] 项目、Git 和批次状态使用系统持有锁，修复异常退出遗留锁、并发回收与批次锁归属；公共故障禁止通过 retry 绕过 restart。
- [product] 用户级 Home、CLI、Skills 和 ledger 采用统一持久提交点；提交后旧映像占用只延后备份清理，不拆分回滚组件。
- [meta] 补充十七项架构问题的针对性回归、独立复核和传播记录；真实下游与跨电脑验证继续单独标记。

## [1.8.3] - 2026-09-02

### Fixed

- [product] 修复工厂 git-sync 自动升级 Cargo 版本后运行产物和构建收据失效、被 pre-commit 阻断的问题：提交前在隔离快照中构建并自检，将版本、清单、二进制和实测收据纳入同一回滚事务。
- [product] 支持 Windows 正在运行的同步器安全替换，旧映像暂存在受管运行缓存，下次维护按哈希清理；保留 stdin、输出、退出码和超时语义。
- [meta] 补齐构建失败、输入漂移、提交失败回滚及真实 CLI / pre-commit / 本地远端完整同步回归。

## [1.8.2] - 2026-09-02

### Fixed

- [product][repo] 修复 Rust 下发入口：doctor 明确检查产品 runtime；统一合法单戳识别、旧戳事务退役、同版本修复与终态验证；最低 Rust/Cargo 版本声明修正为 1.88。
- [product][repo] 旧项目同步不再解析旧 manifest 或凭旧 hash 删除；未知普通文件按精确路径确认。Rule / Memory 支持迁入 AGENTS 项目区、Hook 注册和文档索引，并与最新公共基线、删除决定统一组合和回滚。
- [product][repo] 三种 Memory 生命周期事件统一登记并复用隐藏 worker；保护 pending 与 worker 所有权并发，消费后续事件。gh 验证失败时以既有 Git 凭证重试 private 校验，不写入或回显凭证。
- [product][repo] 修正 Memory 运行授权把目录当远端文件的参数错误；同步、队列及用户 Hook 配置改用进程退出自动释放的操作系统文件锁，消除过期锁回收竞态。
- [product][meta] 同步安装恢复步骤、当前 JSON 收据与状态、schema 4 和 summary 原生 Memory 只读边界；不提供旧版本 JSON 兼容。

## [1.8.1] - 2026-09-02

### Fixed

- [product][repo][meta] 修正原生 Memory 读取边界：`$summary` 在两种模式下检索并阅读相关记忆正文，必要时追溯历史记录，结合当前上下文与已有约束提出 Rule / Hook / AGENTS.md 建议；保留原生 Memory 零写入及建议待用户采纳的边界。同步器继续只处理不透明字节快照。
- [product] 统一 `$summary` 入口与验收流程的写入范围，仅更新当前交付既有记录的验收状态与收据。

## [1.8.0] - 2026-09-01

### Changed

- [product][repo][meta] BridgeForge 工厂与下发骨架全面退役 Python：Hook、pre-commit、project-sync、Git 同步、批量计划、Native Memory、归档、检查器和工厂测试统一由 Rust workspace 与 `bridgeforge` CLI 承载，仓库 `.py` 文件归零。
- [product][repo] schema 4 受管合同新增两个生成资产：`init`、`adopt`、`update` 在产品写入前用锁定 Cargo 源码构建并自检 `bridgeforge-hook` 与 `bridgeforge`，二进制及可核验收据进入同一回滚事务。
- [product][repo] `$git-sync` 的 Conventional Commit/SemVer、原生 manifest/lock、CHANGELOG、完整 index 与自动写入回滚迁入 Rust；pre-commit 同时验证 worktree 和 staged index，factory dogfood 复用同一 current baseline。
- [product][repo][meta] Native Memory 改为 Rust 隐藏 worker、opaque-byte 快照、普通 Git 父子历史和三方冲突证据；用户级配置安装使用事务回滚，并在启用及 GitHub 同步时验证 private 仓库。
- [product][repo][meta] Rust 源码统一进入 `templates/hooks/` 与 `.codex/hooks/`；旧 `hook-runtime`、Python wrappers、测试与 `codex.hook-runtime*` 资产 ID 退役，项目自有 Hook 继续使用 `project_*/` 扩展目录。
- [product][repo][meta] 版本同步配置由零散的根 `.bridgeforge-version.json` 归入 `.codex/bridgeforge-version.json`；Skill 分发清单继续保留为独立根入口。

### Fixed

- [product][repo] project-sync apply 与独立 build-assets 共用项目级全程事务锁；git-sync 在读取状态和 fetch 前取得 Git common-dir 锁，使主仓库与关联 worktree 串行同步。
- [product][repo] Hook 状态和测试收据写入失败明确报告，命令执行薄适配统一接入共享超时执行器；Native Memory 恢复只复制经过 manifest 核验的文件，不夹带未声明缓存或临时文件。
- [product][repo] 已识别的旧 schema 1 build-receipt 在受管更新或构建事务中退役，失败可回滚；未知内容保留并阻断，不做猜测清理。
- [product][repo] 私有单元测试与 Memory 集成测试实体统一迁入 scripts/tests；工厂专用 cfg 显式启用私有测试，下游默认及 all-features 构建不依赖工厂测试目录。
- [repo][meta] 工厂版本配置补齐测试 crate 的 Cargo manifest/lock；旧 CPython 需求卡标为已替代并保留历史，现行开发与验证入口统一指向 Rust。
- [product][repo] 进程超时覆盖 stdin 写入、stdout/stderr 排空和退出等待；Windows 先挂起启动并加入 Job Object，再恢复执行，超时终止整组后代，清理等待最多两秒，保留无窗口和标准流语义。
- [product][repo] 生成资产从已核验的独立源码快照构建；收据写入实际源码、锁文件、执行配方与自检合同哈希，构建期间输入或产物漂移即阻断，不替换已安装资产。
- [product][repo] Git 批量暂存守卫在状态查询启动失败、超时或非零退出时明确阻断；Native Memory 仅接受精确 GitHub HTTPS/SSH 身份，并在同步及冲突恢复前验证私有性，拦截 fetch/push 地址改写到其他仓库。
- [repo] 将受影响的 Rust runtime 集成测试迁入 scripts/tests，使用仅测试可用的进程适配器保留真实本地 Git 收发、冲突与事务回归，不为生产同步保留本地远端绕过。

- [product][repo] 统一 Hook 工具分类与注册覆盖：shell_command、PowerShell、MultiEdit、NotebookEdit、apply_patch 与既有入口执行同一组写保护；Notebook 路径统一规范化，缺失或冲突目标明确阻断；manifest 从注册源重建 handler 合同，避免工具名单与基线验证漂移。
- [product][repo] 修复 Windows 上 `bridgeforge` CLI 被错误编译为 GUI subsystem，恢复 PowerShell 同步等待、标准流和退出码语义；仅后台 `bridgeforge-hook` 保持无窗口 subsystem。
- [product][repo] generated runtime baseline 现在同时核对源码树、锁文件、构建配方与自检收据；pre-commit 通过 receipt schema 引导校验只读复用安装阶段生成的 `.codex/bin`，禁止旧 runtime 审批新源码或提交阶段现场构建。

## [1.7.2] - 2026-09-01

### Fixed

- [repo][meta] 修复旧版受管表头升级

## [1.7.1] - 2026-09-01

### Fixed

- [meta] 缩短交付文档路径以兼容 Windows

## [1.7.0] - 2026-09-01

### Added

- [product][repo][meta] 完成项目资产迁移与原生 Memory 同步闭环

## [1.6.0] - 2026-09-01

### Added

- [product][repo][meta] `$bridgeforge-codex` 增加 legacy `.codex/rules/*.md` 与项目 `.codex/memory/**` 的逐源文件确认式迁移：语义由主对话提出，机器验证完整覆盖、hash、目标职责、受管区组合、Hook 注册、文档索引和整体事务；新资产、latest 基线与旧源退役在一次可回滚事务完成。

### Changed

- [product][repo][meta] 项目升级改为 dynamic latest current-only；任意旧版本只用于识别骨架身份，不再选择旧 schema、旧 manifest 或逐版本兼容路径。
- [product][repo][meta] Native Memory 生命周期 Hook 改为 pending + 单 worker 调度，使用普通父子 Git 历史和逐文件三方合并；死亡锁自动修复，同文件双改保全冲突，五分钟未完成进入 degraded / failed，并对同一状态只告警一次。
- [product][repo] Native Memory 的 private 仓库校验在 `gh` 未安装或登录失效时，无感复用系统 Git 凭证访问 GitHub API；凭证不落盘、不进入日志，仓库身份与 private 硬闸保持不变。

### Fixed

- [product][repo][meta] 修复 Native Memory 冲突决议与旧 Hook 并发时的安全竞态：新远端只有逐字节等于 captured local 才允许把已确认决议重放为其子提交，其他远端变化继续 fail-closed；正常 no-op 等成功路径同时清除过期 active conflict。

## [1.5.34] - 2026-08-31

### Changed

- [product][repo][meta] 收口新版协作骨架并退役项目级 Memory

## [1.5.33] - 2026-08-31

### Fixed

- [product][repo][meta] 将公共 `AGENTS.md` 的开发与验证章节重新编号为连续的 `3` / `4`，同步修正章节交叉引用及指令源检查器的必需标题标记；规则正文与执行语义保持不变。

### Changed

- [meta] 将 AGENTS 信息架构总账同步到当前 `1.5.33` 工作树，并把当前静态验证、`1.5.25` 已安装 runtime 历史收据和仍未执行的用户 / 真实下游验收分层记录，禁止跨版本冒充验证。

## [1.5.32] - 2026-08-31

### Fixed

- [product][repo][meta] 将同步器用户错误输出收敛为稳定中文分类：已知错误返回确定原因和下一步，未知错误使用不含原始异常的通用停止说明；原始错误继续保留在 `machine` 技术收据中，事务、回滚、退出码和既有机器字段保持不变。

## [1.5.31] - 2026-08-31

### Fixed

- [product][repo][meta] 修正 safe-only 骨架升级计划的用户结论：无需确认的计划显示“可直接执行”，只有 risk 或 destructive rebuild 继续显示“等待确认”；机器字段、确认门禁、事务和退出码保持不变。

## [1.5.30] - 2026-08-31

### Fixed

- [product][repo] 将项目结构检查器的文档判断统一到 `lifecycle` / `validation_status` 合同：只有 `active` 事项必须进入当前导航，只有 `completed` / `superseded` 事项生成归档候选；旧 `status` 保持未分类，不再被机器猜成活跃或已完成。

### Changed

- [repo][meta] 逐项核对并分类工厂现有 27 条 Bug 记录，当前导航只保留 `active` 项；已完成或被替代的记录仅进入待确认归档候选，并增加工厂级生命周期与导航一致性测试。

## [1.5.29] - 2026-08-31

### Fixed

- [product][repo] 将 Hook dispatcher 的工具事件 JSON 和 pre-commit 必跑检查改为 fail-closed：空白、损坏、缺字段或未知工具输入直接阻断，检查器缺失或返回任何非零状态时保留退出码并停止提交。

## [1.5.28] - 2026-08-31

### Fixed

- [product][repo] 将 legacy 项目 Memory 排除出骨架事务回滚所有权，阻断任何指向 `.codex/memory/**` 的受管合同或动作，并在并发变化时只回滚同步器自己的修改，避免覆盖用户刚写入的数据。

## [1.5.27] - 2026-08-31

### Changed

- [meta] 删除已传播的 AGENTS 重构候选镜像

## [1.5.26] - 2026-08-31

### Changed

- [meta] 收口 IA-14 发布后运行时验收

## [1.5.25] - 2026-08-31

### Fixed

- [product][repo][meta] 修复模糊大需求的前置澄清路由

## [1.5.24] - 2026-08-31

### Fixed

- [product][repo] 将跨项目模糊需求的范围充分性硬闸上移到公共 `AGENTS.md`，明确它先于仓库读取、工具、测试、写盘和 Skill 路由，修复自然语言请求未调用 `$plan` 时绕过澄清的问题。

## [1.5.23] - 2026-08-31

### Fixed

- [product][repo] 完成 Windows 官方安装器长路径闭环

## [1.5.22] - 2026-08-31

### Fixed

- [product][repo] 缩短官方安装器的临时克隆目录名，并把 `core.longpaths=true` 固化到临时仓库本地配置，确保后续可信源检查和失败清理不重新撞上 Windows 路径长度限制。

## [1.5.21] - 2026-08-31

### Fixed

- [product][repo] 修复 Windows 用户级 Skill 分发长路径

## [1.5.20] - 2026-08-31

### Fixed

- [product][repo] Windows 官方安装器的临时干净克隆显式启用 Git long paths，避免 IA 历史镜像中的长路径阻断用户级 Skill 分发。

## [1.5.19] - 2026-08-31

### Fixed

- [product][repo][meta] 收口 Codex 信息架构与运行时验收

## [1.5.18] - 2026-08-31

### Fixed

- [product][meta] 根据 IA-14 真实会话失败收据收紧 `$plan` 与 `$collab`：仓库级模糊目标先过范围充分性闸，计划阶段不得擅自运行完整回归；无有效确认卡时 `$collab` 不得因只读或任务看似明确而降级绕过。

## [1.5.17] - 2026-08-30

### Changed

- [product][repo][meta] 收口 IA-13 信息架构防复发硬闸：在不新增 Hook 的前提下，为 Skill 入口增加职责预算、退役资产和重复事实源检查，为原生指令增加退役资产与受管引用检查，为活动文档增加失效链接检查；历史 archive 与冻结证据镜像不追溯改写。

## [1.5.16] - 2026-08-30

### Changed

- [product][meta] 收口 IA-12 用户结果语言合同：同步器与 `$git-sync` 使用固定中文结论、待办和下一步，普通阻断 Hook 补齐中文可执行提示；机器 JSON、英文枚举、退出码及编码自检的纯 ASCII 安全诊断保持不变。

## [1.5.15] - 2026-08-30

### Changed

- [product][meta] 建立 IA-11 文档生命周期合同：需求卡和 Bug 分离 `lifecycle` 与 `validation_status`，由 `$confirm`、`$develop`、`$summary`、`$archive-scan` 分阶段写入；下游文档索引获得同一受管说明，归档扫描器优先读取正式字段并把旧状态降级为兼容证据。
- [repo][meta] 完成 IA-11 历史需求卡分类：78 张工厂需求卡全部迁入正式生命周期字段，明确 active、completed 与 superseded，并以仓库回归阻止无分类卡、旧 `status` 和断裂替代关系复发。
- [repo][meta] 完成 IA-11 历史需求卡分类：78 张工厂需求卡全部迁入正式生命周期字段，明确 active、completed 与 superseded，并以仓库回归阻止无分类卡、旧 `status` 和断裂替代关系复发。

## [1.5.14] - 2026-08-30

### Changed

- [product][meta] 收口 IA-10 文档第一阅读路径：根 README 只保留稳定入口，`doc/README.md` 顶部导航当前架构、交付、开放 Bug、项目操作和历史记录；Template 以受管表格行传播公共导航，同时保留下游追加的项目主线。
- [meta] 修正 IA-11 第一组当前事实冲突：统一 Clarify / Focus 自动 Hook 退役结论，移除 `$git-sync` 重建项目 Memory 索引的旧职责，并把 legacy Memory 索引明确降级为非权威历史证据。

## [1.5.13] - 2026-08-30

### Changed

- [product][repo][meta] 将 IA-01 至 IA-09 重构镜像传播到正式工厂源与 dogfood：以原生 `AGENTS.md`、角色配置和按需 Skill reference 形成路由闭环，退役旧 `skill-routing.json` 与 Clarify 自动 Hook，并将 Show State 收口为会话级注入。
- [product][repo][meta] 退役项目级 `.codex/memory/` 运行时与 `$find-memory`，下游既有目录改为 legacy 整树保留并报告逐项目迁移缺口；`$summary` 不再写 Memory，Codex 原生 Memory 同步链保持不变。
- [meta] 重写 README、INSTALL 与文档索引的用户入口，补齐原生指令、Hook 信号和 Memory 边界说明。

## [1.5.12] - 2026-08-30

### Changed

- [product][repo][meta] 退役无可测行为收益的自动 Focus Hook；删除 Template 与 dogfood 脚本及路由，移除常驻 `[focus]` 规则，保留并解耦手动 `$focus` Skill。

## [1.5.11] - 2026-08-28

### Changed

- [repo][meta] 保存 AGENTS 信息架构重构镜像

## [1.5.10] - 2026-08-28

### Changed

- [meta] 固化 V11 Rule 迁移与 Summary 路由

## [1.5.9] - 2026-08-27

### Changed

- [meta] 记录 AGENTS 信息架构审计与中断进度

## [1.5.8] - 2026-08-27

### Changed

- [meta] 记录 Codex 后端异常控制退出调查

## [1.5.7] - 2026-08-27

### Fixed

- [product][repo][meta] 隔离临时 Git 环境并修复批次恢复

## [1.5.6] - 2026-08-27

### Fixed

- [product][repo][meta] 修复行尾假变更触发业务发布

## [1.5.5] - 2026-08-27

### Fixed

- [product][repo][meta] 修复 Windows `core.autocrlf` 下骨架 no-op 被误判为业务发布：下游新增可保留项目例外的默认 LF 策略，project-sync 以 GitHub 等价 LF 字节下发受管文本并跳过相同字节写入，repo-local `git-sync` 对空真实差异设置双重 no-op 硬闸；新增真实 bare remote 全链路回归，确保不提升业务版本、不追加 CHANGELOG、不创建提交。

## [1.5.4] - 2026-08-26

### Fixed

- [product][repo][meta] 修复 Hook UTF-8 Memory 加载

## [1.5.3] - 2026-08-26

### Fixed

- [product][repo][meta] 强制 Hook dispatcher 的 Python 子步骤使用 UTF-8，避免 Windows GBK 在项目 memory 含 `🔍`、`²` 等字符时阻断 SessionStart 上下文注入。

## [1.5.2] - 2026-08-22

### Fixed

- [product][repo][meta] 隐藏 Windows Codex Hook 终端窗口

## [1.5.1] - 2026-08-21

### Fixed

- [product][repo][meta] 保留旧项目映射资产

## [1.5.0] - 2026-08-21

### Added

- [product][repo][meta] 增加下游批量更新并简化升级结果

## [1.4.39] - 2026-08-21

### Added

- [repo] 新增仅供 BridgeForgeCodex 工厂调用的 `$bridgeforge-codex-batch`：按用户本次输入串行升级并保存多个下游项目，隔离单项目异常，在确认共性骨架缺陷后停止分发、落盘修复并全量重跑。

### Changed

- [product] `$bridgeforge-codex` 默认结果改为结论优先：只显示当前结果、需要用户处理的事项和唯一下一步；内部状态码、哈希、资产清单、验证流水与无关提醒仅在用户追问时按范围展开。

## [1.4.38] - 2026-08-21

### Changed

- [repo][meta] 结算 Native Memory Hook 实机验收

## [1.4.37] - 2026-08-21

### Fixed

- [product][repo][meta] 统一跨合同分类并完善 Native Memory Hook

## [1.4.36] - 2026-08-21

### Fixed

- [product][meta] 修复 Windows Codex App 能派发生命周期 hook、但内联 PowerShell `commandWindows` 未进入 Native Memory Python 同步脚本的问题：改用独立 `cmd.exe` wrapper 动态解析当前 Git 根与项目 `.venv`，新增 wrapper/Python/reconcile 三层运行收据，并让状态明确区分 `hookInstalled` 与 `hookRuntimeVerified`；升级时只替换内容完全匹配的官方旧版 handler，人工漂移仍拒绝覆盖。

## [1.4.35] - 2026-08-21

### Fixed

- [product][repo][meta] 修复旧 HEAD 合同缺少发布版本时阻断骨架重建

## [1.4.34] - 2026-08-21

### Fixed

- [product][repo][meta] 保留旧项目重建的文档索引

## [1.4.33] - 2026-08-21

### Fixed

- [product][meta] 修复 `<1.4.31` 旧项目清洁重建把 `doc/README.md` 项目自有标题与非受管索引行替换为空公共模板的问题；重建现在复用 schema 3 `managed_blocks` ownership，仅刷新公共受管行并逐字保留项目索引，避免更新成功后被 `project_structure_check.py` 立即判为未索引。

## [1.4.32] - 2026-08-21

### Changed

- [product][repo][meta] 建立 1.4.31 清洁基线

## [1.4.31] - 2026-08-21

### Changed

- [product][repo][meta] 收敛 current-only 骨架与升级事务

## [1.4.30] - 2026-08-20

### Fixed

- [product][repo][meta] 关闭 1.4.29 核心安全缺口：旧项目保留清单与项目 Hook bundle fail-closed，公共/项目 ownership 使用统一投影，factory manifest 严格识别，git-sync 完整事务回滚，pre-commit 改为只读验证。
- [product][repo][meta] 完成第二期 current-only 清理：移除下游无调用的 factory 检查器与提示脚本，收紧 Skill 树、JSON 与受管路径校验，支持相邻 current 合同安全删除退役 whole 资产，并删除白名单旧接口与现行 Claude 设计残留。

## [1.4.29] - 2026-08-20

### Changed

- [product][repo][meta] 建立干净基线并简化项目重装

## [1.4.28] - 2026-08-20

### Changed

- [product][repo][meta] 删除 1.4.28 以前的历史兼容、retirement 与显式适配谱系，旧项目改走白名单破坏性重建。
- [product] 引入 current-only 项目本地基线，Planner、Apply、`$git-sync` 与 pre-commit 共用同一漂移检查器。
- [product] 保留项目 rules、hooks、`AGENTS.md` 项目区、memory 与 Skills；memory/Skill 只允许机械兼容，不改业务正文。

## [1.4.27] - 2026-08-20

### Fixed

- [product][repo][meta] 完善骨架同步适配事务与三态版本验证

## [1.4.26] - 2026-08-20

### Fixed

- [product][repo][meta] 修复三态 hooks 证明混用版本轴：HEAD 中的 legacy dispatcher 现在只按 HEAD 合同/旧戳版本查询可信发布历史，current-before 仍按冻结工作区合同版本验证；避免已在工作区升级到 1.4.11、但 Git HEAD 仍保留更早受管 dispatcher 的 Causis 现场被误判为未知内容。

## [1.4.25] - 2026-08-20

### Fixed

- [product][repo][meta] 修复显式适配写后复核把新磁盘状态误当作 current-before 的时态别名：proof 现在冻结并绑定受管合同、版本戳和目标的事务前快照，统一 evaluator 明确接收 HEAD provenance、不可变 before snapshot 与 prospective/applied after snapshot；写前漂移、写后重放和 `$git-sync` 收据消费均复用同一证据，禁止再用 prospective stamp 推断旧版本。

## [1.4.24] - 2026-08-20

### Fixed

- [product][repo][meta] 修复 M2 真实更新暴露的 Planner/Apply 风险项预检不一致：Planner 现在先物化完整推荐动作集，非阻断 N 通知不再跳过预检，并与 Apply、显式适配固定点共用 release evaluator；发布历史生成器按每个版本保存 whole、AGENTS public、Markdown section 与 residual 凭证，即使相邻版本内容相同也不再漏记。可信 schema-v1 current-before 可按稳定 Hook ID/明确 Markdown ownership 生成项目基线，HEAD/worktree 均不存在的退休目标使用 no-write attest；未知内容与任一存在/漂移状态继续 fail-closed。

## [1.4.23] - 2026-08-19

### Fixed

- [product][repo][meta] 为精确点名的 G 项增加显式适配事务：Planner 递归展开累计 proof 至统一 evaluator 固定点，Apply/release evaluator 与 `$git-sync` 共用绑定 HEAD、contract、目标前后 hash 和双 fingerprint 的一次性证明；补齐 Stratus retirement 与 proof-only attest、Causis 当前 external handlers 保留和 hooks 骨架描述历史凭证，未选、漂移、跨项目、ordinary gap、未登记描述或未消费证明继续零写阻断。

## [1.4.22] - 2026-08-19

### Fixed

- [product][repo][meta] 统一骨架迁移证明与项目运行时

## [1.4.21] - 2026-08-19

### Fixed

- [product][repo][meta] 所有骨架脚本与 Hook 统一使用当前项目 CPython 3.11+ `.venv`；只有 init/adopt 且 `.venv` 完全缺失时允许一次 PATH bootstrap，创建后立即切换，update 与稳态操作禁止回退。用户级 Native Memory handler 改为按当前 Git 根动态定位项目 `.venv`，不再持久化调用项目的 Python 绝对路径；共享 Hooks repair/setup 增加用户级互斥、锁内重读、CAS、冲突与回滚收据。
- [product][repo][meta] 独立审计后封闭所有 runtime 旁路：lifecycle 无效 runtime 返回失败，abandoned mutex fail-closed，`$git-sync`、`$find-memory`、dispatcher 与 pre-commit 均只接受目标项目 `.venv`；repair/setup/decline 在共享锁内重读 config 与 ledger，并补齐多版本、错误 prefix、PATH fallback 和锁边界回归。
- [product][repo][meta] 独立审计后封闭所有 runtime 旁路：lifecycle 无效 runtime 返回失败，abandoned mutex fail-closed，`$git-sync`、`$find-memory`、dispatcher 与 pre-commit 均只接受目标项目 `.venv`；repair/setup/decline 在共享锁内重读 config 与 ledger，并补齐多版本、错误 prefix、PATH fallback 和锁边界回归。

## [1.4.20] - 2026-08-19

### Fixed

- [product][repo][meta] 用户级与项目级 `hooks.json` 收敛为统一 managed/external zones：BridgeForge handler 使用稳定 ID、独占 group 且每个 event/matcher/stage 唯一；可信重复或混组可确定性拆分，未知或漂移 handler 零写 fail-closed。Planner、hooks merger、release evaluator 与 Native Memory health 共用同一 ownership parser，外部 handler 保持不变。

## [1.4.19] - 2026-08-19

### Changed

- [product][repo][meta] `codex.precommit` region ownership 收敛为唯一当前 marker 与当前 hash：当前 contract 不再保存 asset/region 历史 hash，重建器不再读取历史 region contract，同步器不再识别旧 marker。项目显式适配为当前 canonical region 后，release evaluator 严格验证当前区块并将无当前 marker 的 HEAD 保守归类为 `mixed`；项目扩展继续逐字保留。

## [1.4.18] - 2026-08-19

### Changed

- [product][repo][meta] 根 `AGENTS.md` ownership contract 收敛为唯一 `agents_zones` 规则；当前同步器不再按旧标题、旧 section layout 或 trusted legacy hash 自动迁移无分区文件，而是零写列为显式适配项。已分区项目继续只替换可信公共区并逐字保留项目区，release evaluator 对无分区 HEAD 保守归类为 `mixed`。

## [1.4.17] - 2026-08-19

### Fixed

- [product][repo][meta] 受管 region 的历史凭证改为按稳定 asset id 读取每个历史版本自己的 contract、source 与 markers，并为每个受支持版本登记精确 hash；marker 演进不再让合法旧区域失去 lineage，项目专区继续排除在受管 hash 之外并原样保留。

## [1.4.16] - 2026-08-19

### Fixed

- [product][repo][meta] release evaluator 先验证可信 schema v1 HEAD contract 的历史 hash 与最低支持旧戳，再将旧 whole-file / region ownership 确定性映射到 schema v2 稳定 asset；缺失、歧义或未授权整文件接管继续在 Planner 阶段零写 fail-closed。

## [1.4.15] - 2026-08-19

### Fixed

- [product][repo][meta] Planner、Apply 与 `$git-sync` 的骨架 transition 改为直接调用同一个 `evaluate_release_transition()`；Planner 以零写 prospective snapshot 提前执行严格预检，失败在首次计划输出稳定 `G*` 清单，禁止再出现 plan `ready`、apply 才阻断的双标准。

## [1.4.14] - 2026-08-19

### Changed

- [product][repo][meta] 收紧同步事务并退役旧兼容链

## [1.4.13] - 2026-08-19

### Removed

- [product][repo][meta] 彻底退役旧 `$bridgeforge` 用户级兼容 manifest、冻结 payload、过渡入口和旧 Codex/Claude ledger 迁移链；用户级 Skill 分发只保留 `bridgeforge-codex-manifest.json` 正式清单，旧用户改为重新安装当前产品。
- [product][repo] 正式 updater 不再借旧 ledger 接管已存在目录；未被当前账本管理的同名 Skill 一律按 unmanaged conflict 阻断，避免兼容 transition 误删 active Skill 并留下 ghost ledger record。

## [1.4.12] - 2026-08-19

### Fixed

- [product][repo][meta] 将 native Memory 的本地 hook 修复与远端双向 reconcile 解耦：首次明确长期授权后，授权范围未变化时自动维护 hook 与双向同步，不再由项目骨架更新顺手触发完整数据同步。
- [product][repo] 自动同步每次校验结构化授权、固定 Memory 范围、远端身份与 private 状态；可信旧 `approved` 在原目录和原仓库不变时无感迁移，授权漂移继续 fail closed。
- [product][repo][meta] 统一项目同步与 `$git-sync` 的 ownership transition 证明：hooks merge 与 managed Markdown 按各历史版本自己的 contract 受管投影分类，项目内容继续保留；新版本与同版本受管修复都必须通过零写 release preflight，失败则回滚并输出逐文件 `G*` 清单。

## [1.4.11] - 2026-08-18

### Fixed

- [product][repo][meta] 修复 ctx-budget 退役注释冲突

## [1.4.10] - 2026-08-18

### Fixed

- [product][repo][meta] 删除 `hooks.json` user-prompt dispatcher 对已退休 `context budget` 的失真说明，使正确清理旧 ctx-budget 能力的下游不再被误判为 handler 冲突；保留完整 handler fail-closed 比较和历史 migration lineage。

## [1.4.9] - 2026-08-18

### Fixed

- [product][repo][meta] 退役核心 target_cleanup hook

## [1.4.8] - 2026-08-18

### Changed

- [product][repo][meta] 将仅服务 Rust/Cargo 构建缓存且包含删除副作用的 `target_cleanup.py` 从核心默认骨架退役；新项目不再安装或调度，可信官方旧副本经唯一风险确认删除，修改版与项目扩展版原样保留并提示迁移为项目专属 hook。

## [1.4.7] - 2026-08-18

### Fixed

- [product][repo][meta] 完善骨架迁移与合法 no-op 分类

## [1.4.6] - 2026-08-18

### Fixed

- [product][repo] 旧 `AGENTS.md` 遇到未知标题、漂移区块、残留正文或未闭合 fence 时，逐项输出带来源行号、摘要、原因、推荐归属与动作的 `action_required_items`；原文件和旧骨架版本戳保持不变，仅逐字相同或可信映射内容可自动去重迁移。
- [product][repo] `$git-sync` 在 contract 更新但 merge 目标未改动时，改为验证当前 `.codex/hooks.json` 的受管 dispatcher 投影；受管项完全符合新 contract 且项目 handler 原样保留时允许合法 no-op，缺失、漂移、重复或未报告改动继续 fail-closed。

## [1.4.5] - 2026-08-17

### Fixed

- [product][repo][meta] 修复骨架契约迁移分类

## [1.4.4] - 2026-08-17

### Fixed

- [product][repo][meta] 修复 `$git-sync` 在骨架 ownership contract 跨版本迁移后错误使用新 contract 解析 HEAD 旧资产的问题：可信历史 contract、`release_version` 与双版本戳进入稳定 asset-id transition classifier；纯官方迁移保持 `skeleton-only`，同批独立项目文件归类 `mixed`，无法证明无损的 legacy AGENTS、资产 hash、marker、公共区或 lineage 异常继续 fail-closed。

## [1.4.3] - 2026-08-17

### Fixed

- [product][repo][meta] 统一 bridgeforge-codex 用户命名

## [1.4.2] - 2026-08-17

### Fixed

- [product][repo][meta] 建立分层命名契约：用户调用统一为 `$bridgeforge-codex`，菜单与聊天显示统一为 `bridgeforge-codex`；保留 GitHub `BridgeForgeCodex` 与既有技术标识兼容。

## [1.4.1] - 2026-08-17

### Fixed

- [product][repo][meta] 统一 bridgeforge-codex 显示名

## [1.4.0] - 2026-08-17

### Changed

- [product][repo][meta] 将活跃用户可见产品名统一为小写连字符 `bridgeforge-codex`，并通过 `agents/openai.yaml` 固定 Codex 菜单显示名；保留 GitHub 仓库名 `BridgeForgeCodex`、内部 `bridgeforge_codex` 技术标识和历史发布记录。

## [1.3.0] - 2026-08-17

### Added

- [product][repo][meta] 完成 BridgeForgeCodex 重构与项目专区治理

## [1.2.0] - 2026-08-17

### Changed

- [product][repo][meta] 根 `AGENTS.md` 改为 BridgeForge 公共区与项目级专区双 marker ownership；公共区只接受当前/历史发布 hash，项目专区、嵌套 AGENTS 与项目 hook 保持项目所有。
- [product][repo] 同步器保留 `section_layout` 兼容旧无 marker 项目，禁止 whole historical replace 覆盖项目区；marker 歧义或公共区漂移 fail-closed，并继续阻断旧 rule 退休与版本戳。
- [product][repo] `instruction_source_check.py` 增加编辑后提示、工作树与 staged blob 公共区校验，阻断 edit-stage-restore 绕过；`version_release.py` 可区分 public / project / mixed 改动。

## [1.1.0] - 2026-08-16

### Changed

- [product][repo][meta] 退役未被 Codex 运行时加载的 8 个公共 Markdown path-rule 与工厂 overlay；有效红线迁入原生 `AGENTS.md`，流程、SOP 和设计说明分别迁入 skill 与 doc。
- [product][repo] 新增 `instruction_source_check.py` 硬闸，检查 AGENTS 必需章节与大小、Template/工厂公共区一致性、伪 Markdown `paths:` 自动加载声明与旧规则索引；旧 `rule_index_check.py` / `rule_size_check.py` 只作兼容入口。
- [product][meta] schema 保留 `0.86.0+` 及 1.0.0 trusted hash lineage；官方旧 rule 可退役，已修改下游文件必须原样保留为 gap，收据逐文件列出人工迁移目标且不写新戳。
- [product][repo] 规则退役增加 AGENTS 原生迁移依赖闸，并补齐“自动加载”位于 `Markdown paths` 之前的伪加载声明识别；AGENTS 存在迁移 gap 时，旧 rule 必须保留且版本戳不得推进。

## [1.0.0] - 2026-08-16

### Changed

- [product][repo][meta] 建立 Template 公共 AGENTS/Rules 单一事实源与工厂 Overlay：根 `AGENTS.md` 仅保留三个项目定制区及工厂 rule 索引，8 个公共 rule 精确 dogfood；新增编辑后提示、pre-commit/测试硬拦和普通下游 no-op 的一致性检查。
- [product][repo][meta] Codex-only 模板根由 `templates/codex/**` 扁平化为 `templates/**`；同步器、schema、dogfood hooks、活跃文档与测试统一使用新路径，同时保留全部 `0.86.0+` 旧 source/hash lineage。
- [product][repo][meta] **BREAKING:** 产品更名为 BridgeForgeCodex，并收口为 Codex-only：新入口为 `$bridgeforge-codex`，技术标识、用户级 ledger、项目版本戳和发布脚本统一使用 `bridgeforge_codex` 命名。
- [product][repo] 新增旧 `$bridgeforge` 两步迁移桥：Codex skill shelf 仅保留薄入口，完整产品原子安装到独立 `~/.bridgeforge-codex`；可信旧 home、ledger/hash ownership 资产使用统一 fingerprint 风险卡清理并支持失败回滚。
- [product][repo] 项目同步器支持 `0.86.0+` 旧戳单次风险迁移、双戳/非法戳阻断和 stamp-last。
- [product][repo] 修复历史 AGENTS 章节中已渲染项目名被 worktree 目录名误判为本地漂移；只归一化标准 clone 命令中的同值项目名，迁移后保留真实项目名，章节其他改写仍 fail-closed。
- [product][repo][meta] 加固旧 updater → 新 updater 两阶段交接：兼容 manifest 冻结旧 Codex/Claude 受管 skill payload，防止旧进程提前删除或改写；新 updater 仅在旧 ledger hash 与磁盘实际 hash 一致时事务升级活跃 Codex skill，并继承 native memories consent；dirty 旧 home 保留为 gap，禁止误删人工改动。
- [product][repo] 恢复 Codex 原生 memories 与项目 `.agents` 布局迁移编排，统一在 Python 3.11+ preflight 后进入整轮单次确认；旧 memory 状态目录与 hook marker 事务迁移为 BridgeForgeCodex 新标识。
- [repo][meta] 发布 fixture 由静态版本计数升级为逐个构造并实迁 Git 历史中全部可达的 `0.86.0+` 基线；Codex-only 上游同步与反向回灌 playbook 改写为当前单事务协议。
- [product][repo][meta] 退役 Claude 模板、项目入口、switch、finalizer、setup junction 与 harness parity；退役脚本的历史 hash 保留在 Codex schema lineage，parity 设计与交付材料迁入 `doc/4_archive/`。

## [0.95.0] - 2026-08-16

### Added

- [product][repo][meta] 重组 Codex AGENTS 为项目约束、BridgeForge 协作骨架、开发与 Debug 五章；新增精确历史标题的 fail-closed 布局迁移、三个项目必填区的 `project_readiness` 双状态硬闸，并完整退役双宿主 `[ctx-budget]` hook。
- [product][meta] 统一 `$confirm` / `$develop` 的验证轮次口径：L 级一次申请含合理缓冲的现实预算上限；工具中断和代码未变的补跑只计时间 / token，不重复消耗验证轮次。
- [product][repo][meta] 统一测试代码到 `scripts/tests/**`：BridgeForge 工厂迁移现有 harness，新项目由结构硬闸禁止顶层 `test/`、`tests/`，既有下游只收到迁移行动清单而不被自动移动；同时新增 doc 五层索引结构检查与只读归档候选提示。

## [0.94.4] - 2026-08-16

### Fixed

- [product][repo][meta] 防止 BridgeForge 覆盖下游 Rule 语义

## [0.94.3] - 2026-08-16

### Fixed

- [product][repo][meta] 修复 A 激进吸收误删高定制下游 Rule 语义：`architecture.md` 改为只在缺失时创建的 seed；普通受管标题漂移/缺失一律保留为 gap，仅显式 additive 标题允许安全追加；项目同步器与四份发布脚本统一使用 fence-aware Markdown 扫描，apply 在版本戳前验证结构并保护 seed 字节，当前版本 no-op 不再重复写戳。

## [0.94.2] - 2026-08-16

### Fixed

- [product][repo][meta] 按稳定键合并受管索引

## [0.94.1] - 2026-08-15

### Fixed

- [product][repo][meta] 修复受管区块末尾空行与更新校验

## [0.94.0] - 2026-08-15

### Added

- [product][repo][meta] 增加 BridgeForge 上游区块吸收模式

## [0.93.0] - 2026-08-15

### Added

- [product][repo][meta] 增加 BridgeForge 可执行就绪清单

## [0.92.1] - 2026-08-15

### Changed

- [product][repo][meta] 优化骨架 skill 运行开销

## [0.92.0] - 2026-08-15

### Added

- [product][repo][meta] 优化 BridgeForge 下游更新延迟与阶段收据

## [0.91.1] - 2026-08-15

### Changed

- [product][repo][meta] 重构 Codex 骨架事务与迁移防线

## [0.91.0] - 2026-08-15

### Added

- [product][repo][meta] 新增 Codex 项目骨架唯一事务执行器 `bridgeforge_project_sync.py` 与逐资产 `managed-skeleton.json` schema v2：统一 `init/adopt/update` 的 safe/risk/gap、aggregate fingerprint 重检、memory 迁移、事务回滚、canonical 验证、ready-only stamp-last 和 JSON receipt；自动迁移 lineage 从 Git 发布史覆盖全部 `0.86.0+` 实际版本。
- [repo] 新增 BridgeForge 产品改动 rule，并扩展 skill metadata hook，硬拦 Codex 分发、routing、global entry 与双 AGENTS 登记漂移。

### Changed

- [product] `/bridgeforge` 的 Codex 手册收敛为薄编排；switch 改用 command bundle 根 `scripts/bridgeforge_switch.py`，Codex 项目内重复副本通过已发布 hash 受控退役；`create-worktree` 登记为第二个 global entry。
- [product][repo] shared manifest 重建器同时维护 asset contract 的跨发布历史 lineage；`--check` 改为严格零写入，schema template 与 dogfood 由同一生成结果同步。
- [product][meta] harness parity 结案全部 expected-missing、Codex-only 与 adapter 分类；11 条 Bug 分别记录源码、传播、fixture、真实下游与 runtime 状态。

### Fixed

- [product][repo] `version_release.py` 同时理解历史 schema v1 与 Codex schema v2 ownership，避免 `$git-sync` 把合法的新骨架 contract 误判为不支持配置；四份模板/dogfood 镜像同步并由真实 downstream runner 验证。
- [product][repo][meta] 独立审计补齐全部实际 `0.86.0+` 发布 lineage、memory move risk 分类、root reparse/path escape、validator exit-code 与 metadata fail-closed 防线；低/高定制真实样本均完成回滚、apply、gap 保留和二次幂等验证。

### Removed

- [product][repo] 退役 Codex 未注册 no-op `model_policy_check.py`、`version_check.py`、项目内 `bridgeforge_switch.py` 副本及不可达的旧 model/subscription fixture；人工修改副本保留为 gap。

## [0.90.0] - 2026-08-15

### Added

- [product][repo][meta] 将 BridgeForge 更新收口为单次确认

## [0.89.0] - 2026-08-15

### Changed

- [product][meta] `/bridgeforge` 的 `init`、`adopt`、`update`、`switch` 统一为 safe/risk/gap accumulator：常规路径零业务确认，确定性风险动作只展示一张汇总卡，人工修改与低置信项保留为 `completed_with_gaps`；apply 前重跑 planner 并核对 aggregate fingerprint，拒绝风险动作后 safe 项仍继续。
- [product] Codex 原生 memories consent 复用既有 schema-v1 managed ledger 的 `consents.native_memories=approved|declined`，shared updater 验证并跨刷新保留；拒绝态不调用 GitHub、不改 config/hooks，Claude ledger 禁止 consent。已批准且仍启用的安装仅在只读健康检查发现漂移时运行非持久 `maintain`，修复受管 hook/remote 并 reconcile；legacy 无 consent 的不完整安装只记 gap。
- [product] 新增参数面封闭的 `bridgeforge_user_maintenance.ps1`，持久权限入口仅允许 manifest refresh，禁止从用户 hooks 配置执行 Python；遗留 `.agents/` 迁移新增 confirmed/fingerprint 重检并把未知内容保留为 gap；`stall_warning.py` 仅对冻结历史 hash 的受管副本退役，人工修改副本不再强删。

## [0.88.4] - 2026-08-15

### Fixed

- [product][repo][meta] 修复 create-worktree Desktop 协议启动

## [0.88.3] - 2026-08-15

### Fixed

- [product][meta] 修复 `create-worktree` 在 Codex 执行器中直接启动 WindowsApps `codex.exe` 被拒绝的问题：改用 Windows 注册的 `codex://threads/new?path=...` 协议激活 Codex Desktop，并保留协议启动失败时的部分成功保护与可复制重试命令。

## [0.88.2] - 2026-08-15

### Fixed

- [product][repo][meta] 修复 create-worktree 沙箱半创建

## [0.88.1] - 2026-08-15

### Fixed

- [product][meta] 修复 `create-worktree` 在默认沙箱中可留下“Git 登记已写入、仓库外目录消失”的半创建状态：调用前强制整条脚本申请提升权限，并将 `codex.exe` 无法启动的异常统一报为可诊断的部分成功退出码 `3`。

## [0.88.0] - 2026-08-15

### Added

- [product][repo][meta] 完善 create-worktree 调用体验

## [0.87.2] - 2026-08-15

### Changed

- [product][meta] 将 `create-worktree` 的 Codex UI 展示名从“创建永久 Worktree”简化为与 skill 名完全一致的 `create-worktree`。

## [0.87.1] - 2026-08-15

### Changed

- [product][meta] `create-worktree` 补齐与 `summary` 一致的用户可调用 metadata，支持 `/create-worktree <工作树名> <分支名> [基准分支]` 位置调用；第三项省略时按本地 `main` 后 `master` 的顺序选择基准。

## [0.87.0] - 2026-08-15

### Added

- [product][repo][meta] 新增 Codex-only `$create-worktree` 用户级 skill：在配置的永久根目录下创建无槽位 Git worktree 与独立 `codex/` 分支，并在 Git 验证后注册 Codex Desktop；同步确定性 Windows 脚本、临时仓库端到端测试与 shared-skill 分发验证。

### Changed

- [product][repo] skill metadata 门卫向后兼容既有 `user_invocable` / `argument` 格式与 OpenAI 当前标准 frontmatter，Codex/Claude 模板及 dogfood hook 同步更新。

## [0.86.7] - 2026-08-15

### Fixed

- [repo][meta] 修复 finalizer 写戳超时

## [0.86.6] - 2026-08-15

### Fixed

- [product][repo] 退役存量 memory 重复 hook

## [0.86.5] - 2026-08-15

### Fixed

- [product][repo][meta] 修复 Codex 存量下游升级时把已由 dispatcher 取代的 `memory_rebuild_then_lint.py` 误判为第三方 hook 并保留，导致新旧 memory 链重复执行；merge 仅退役 `.codex/hooks/` 与 `.codex/scripts/` 下的历史受管命令，同名项目工具继续保留，并补充 apply 级回归。

## [0.86.4] - 2026-08-15

### Fixed

- [repo][meta] 修复 Codex memories 快照同步

## [0.86.3] - 2026-08-15

### Fixed

- [product][repo][meta] 修复 Codex 原生 memories 合法空远端快照被误判为同步失败，以及 Git `core.autocrlf` 在发布或读回时改写 opaque memory 字节的问题；reconcile 现在以 `noop` 清除 pending、记录同步收据且不创建空的用户级 memories 目录，读写两端均强制逐字节处理，并以真实 bare Git remote 覆盖空快照、LF/CRLF 混合内容、冲突裁决与损坏快照回归。

## [0.86.2] - 2026-08-14

### Fixed

- [product][repo][meta] 增加 memory 迁移与版本戳硬闸

## [0.86.1] - 2026-08-14

### Fixed

- [product][repo][meta] 修复原生 memories 的 venv 引导

## [0.86.0] - 2026-08-14

### Added

- [product][repo][meta] 完善双 memory 加载与云同步机制

## [0.85.0] - 2026-08-14

### Added

- [product][repo][meta] Codex 项目 memory 新增确定性 SessionStart 上下文注入、UserPromptSubmit metadata 加权候选、成功 Read 后 used 回执和 `.runtime/memory_usage.jsonl` 诊断事件；`$find-memory` 保留为深度检索兜底。
- [product][repo][meta] 新增可选的 Codex 原生 `~/.codex/memories/` 私有 GitHub 整树同步：`$bridgeforge` 经用户确认后开启三项原生开关、幂等合并用户 hooks，并以单一 parentless 最新快照、`--force-with-lease`、SessionStart/Stop/SessionEnd 最终一致触发支持换机恢复。

### Changed

- [product][repo][meta] 退役 Codex `~/.codex/projects/<hash>/memory/` junction 假路径及其 runtime；项目 `.codex/memory/` 与 Codex 原生 memories 明确分离，Claude junction 保持原状。

## [0.84.3] - 2026-08-13

### Fixed

- [product][repo] 支持治理多个 Rust workspace

## [0.84.2] - 2026-08-12

### Fixed

- [product][repo][meta] 加固共享 skill 更新事务

## [0.84.1] - 2026-08-12

### Fixed

- [product][repo][meta] 修正下游骨架所有权边界

## [0.84.0] - 2026-08-12

### Added

- [product][repo][meta] 自动化 git-sync 版本发布

## [0.83.0] - 2026-08-12

### Added

- [product][repo][meta] `$git-sync` 在确实创建新提交时按 Conventional Commits 自动升级版本：`feat` 升 minor，breaking change 升 major，`fix/docs/refactor/chore/perf` 升 patch；同步根 `VERSION`、受支持的原生 manifest/lock 与根 `CHANGELOG.md`，歧义时安全阻断。
- [product][repo][meta] 下游项目正式以根 `VERSION` 作为业务版本唯一事实源；纯 `/bridgeforge` 骨架更新不升级项目版本，骨架与项目混合变更则升级项目版本。

### Changed

- [product][repo][meta] BridgeForge 骨架版本统一为根 `VERSION`，删除 Codex/Claude 模板各自的 VERSION 与 CHANGELOG；旧模板历史已按功能主题去重纳入上方根发布记录，迁移边界为 Codex `0.1.0-0.50.3`、Claude `0.1.0-0.36.3`。

---

## [0.82.3] - 2026-08-04

- `[product][repo][meta]` 封堵 Windows PowerShell 污染 project memory 正文的 stdin 旁路：Codex / Claude writer 禁止 `--content-file -`，只从显式内容文件读取原始字节，拒绝 UTF-8 BOM、非法 UTF-8 与 API 层 BOM，并保持中文、emoji、特殊标点和 CRLF 字节不变；`$summary` 与 portability rule 强制使用项目 `.runtime/` 下由非 shell 编辑工具创建的无 BOM UTF-8 临时文件。新增双宿主回归，验证失败发生在任何项目写入前、目标和索引不变；Codex / Claude 模板升至 `0.50.3` / `0.36.3`，根版本与 BridgeForge 入口升至 `0.82.3`。

## [0.82.2] - 2026-08-03

- `[product][repo][meta]` 收紧 0.82.1 的历史无边界 pre-commit 迁移：不再以 `Step 2`、版本命令和 memory 关键字推断受管前缀；仅当该前缀的 SHA-256 逐字匹配冻结的 0.81 Codex / Claude 模板时才转换。任何多出、缺少或改写的前缀都 exit 2 且零写入，新增“旧段前插入项目命令”回归。Codex / Claude 模板升至 `0.50.2` / `0.36.2`，根版本与 BridgeForge 入口升至 `0.82.2`。

## [0.82.1] - 2026-08-03

- `[product][repo][meta]` 修复 0.82.0 无法接管历史无边界 pre-commit 的迁移缺口：仅当旧 hook 同时含历史 `Step 2: VERSION bump` 起始标记、`scripts/bump_version.py` 调用、末尾 `git add VERSION` 以及 BridgeForge memory 管理签名时，才将该段逐字迁入 `PROJECT_EXTENSION`；任何其他无标记或混合内容仍硬阻断且零写入。新增 Codex / Claude 镜像回归覆盖字节保留与未知 hook 阻断。Codex / Claude 模板升至 `0.50.1` / `0.36.1`，根版本与 BridgeForge 入口升至 `0.82.1`。

## [0.82.0] - 2026-08-03

- `[product][repo][meta]` 下游 `.githooks/pre-commit` 改为显式受管区块合并：BridgeForge 只更新 `BRIDGEFORGE_MANAGED`，项目的 `PROJECT_EXTENSION` 保持逐字不变；缺失、重复、损坏标记或区块外项目代码一律阻断且零写入。init/adopt/update 统一要求先预览、确认后 apply，direct switch 明确保持根 hook 哈希不变；新增下游回归覆盖版本递增扩展保留、旧未标记 hook 阻断和 switch 非触碰边界。Codex / Claude 模板升至 `0.50.0` / `0.36.0`，根版本与 BridgeForge 入口升至 `0.82.0`。

## [0.81.0] - 2026-08-02

- `[product][repo][meta]` 统一所有项目的 memory schema：公共/分类模块 memory 与 `topics/<topic>/summary.md` 共用同一 writer、索引器和冷热策略；topic 仅在独立目标、独立验收、可独立关闭三项同时满足时创建，active topic 对账防重复，显式改名保留 `created_at` 并同步 pinned，完成态进入冷索引。`$summary` 分为阶段记录与“同意验收”两种受限写入模式。Codex / Claude 模板分别升至 `0.49.0` / `0.35.0`，根版本与 BridgeForge 入口升至 `0.81.0`。

## [0.80.0] - 2026-08-01

- `[product][repo][meta]` 退役 `$harvest`：删除共享 skill 源及 Codex/Claude 双平台分发条目，Codex 模板与 dogfood 同步移除三段 agent 路由，现行 README、INSTALL 与设计入口不再引导调用该命令；受管用户级副本会在后续 `/bridgeforge` 更新时按账本安全删除，旧 playbook 明确标记为历史记录，历史 CHANGELOG、需求记录与 harvest inbox 保留为追溯证据。Codex / Claude 模板分别升至 `0.48.0` / `0.34.0`，根版本与 BridgeForge 入口升至 `0.80.0`。

## [0.79.0] - 2026-08-01

- `[product][meta]` `$git-sync` 在运行同步脚本前从真实 diff 固化 1-3 条代码变动效果，并在成功收据中说明新增功能、已修问题或系统行为变化；禁止用文件清单或空话代替效果摘要，也不会因提交后 diff 清空而漏报。根版本与 BridgeForge 入口升至 `0.79.0`。

## [0.78.0] - 2026-08-01

- `[product][repo][meta]` `confirm` 确认卡新增 S/M/L 规模、时间、token、agent 与验证轮次预算；`develop` 在任何确认卡或子 agent 前先执行规模闸，S 级主对话直接开发，M 级默认单线且最多一个子 agent，L 级才进入完整分段交付；规模升档或预计超预算必须先暂停确认，机械镜像和发布元数据不再被误算为业务复杂度。Codex 模板版本升至 `0.47.0`，根版本与 BridgeForge 入口升至 `0.78.0`。

## [0.77.0] - 2026-08-01

- `[product][repo][meta]` 优化 `$git-sync` 延迟：主对话完成只读审查后直接运行唯一 repo-local 同步脚本，取消 `mechanical-sync-worker` 中转与手工 Git 旁路；缺 upstream / push target / 提交消息和版本未 bump 在网络操作前失败，runner 不再额外重建 memory 索引，统一由 pre-commit 按宿主重建；成功输出直接包含 commit、实际 push target、是否执行 push、干净工作区与 `ahead=0 behind=0` 完整收据；分叉、冲突、权限与非快进安全边界保持不变。

## [0.76.1] - 2026-08-01

- `[product][repo][meta]` 修复 Windows 上受保护 `.codex/` 目录使 `hooks_merge.py` 的同目录随机临时文件创建无限重试的问题：合并仍在同一项目文件系统内原子替换目标配置，但临时文件改在项目根 staging；新增回归测试覆盖 staging 目录选择，并同步模板与工厂 dogfood 镜像；补齐 `templates/codex/CHANGELOG.md` 的 0.45.1 发布记录并重建 `shared-skill-manifest.json`，使模板版本记录与分发哈希闭环一致。

## [0.76.0] - 2026-08-01

- `[product][meta]` `$summary` 收口为当前项目的知识归纳入口：以项目 writer 能力而非版本戳决定确定性写入，topic 固定维护唯一 `summary.md`，通用 memory 必须围绕可重复检索的稳定问题聚合；既有碎片只输出合并候选，归档交给 `$archive-scan`，用户级 memory 必须另行确认，并移除 harvest 捕捉、测试重跑和 Git 发布职责。
- `[product][repo]` 项目 memory writer 改为 Codex/Claude 共用的宿主无关实现，并在 Claude 模板与 dogfood 补齐投影；writer 按自身宿主严格限制当前项目 memory 根、原子写入并验证重建索引，BridgeForge 工厂无需伪造 `.bridgeforge_version` 即可 dogfood。

## [0.75.0] - 2026-08-01

- `[product][repo][meta]` Codex 项目 lifecycle hook 全量迁移到唯一注册源 `.codex/hooks.json`：33 个旧 handler 逐项审计后由单 dispatcher 按真实 payload 串行编排，memory 固定 `encoding → rebuild → lint` 且 rebuild 失败跳过 lint；settings/config 非法双源由健康检查与 pre-commit 硬拦。`/bridgeforge` init/update/adopt 增加保留第三方 hook 的确认式 merge 与版本戳事务边界。Claude 注册方式不变。
- `[product][repo][meta]` **Breaking baseline**：BridgeForge 与所有下游 hooks 统一要求 Python ≥3.11。`/bridgeforge` 在任何项目写入前锁定本轮唯一解释器；已有 `.venv` 低版本、损坏或缺解释器时禁止 PATH 回退。merge、dispatcher、health 与三套 pre-commit 均 fail closed，Codex dogfood 与模板统一使用项目 `.venv`。

## [0.74.0] - 2026-07-31

- `[product][repo][meta]` 移除 BridgeForge 对 Codex 模型和思考强度的项目级固定路由：模板与 dogfood 的 `config.toml`、全部 custom agent 不再写 `model` / `model_reasoning_effort`，订阅档位 marker 与路由脚本停止分发，模型策略 hook 不再注册或作为 pre-commit 闸。`$bridgeforge` init/adopt/update 改为保持 Codex 平台默认；named agent 只保留职责边界和 `xhigh` 的用户确认门槛。下游需新会话后生效；已有项目的自主模型覆盖保持由用户决定。

## [0.73.0] - 2026-07-30

- `[product][repo][meta]` 分离下游业务版本与 BridgeForge 骨架版本：`.<host>/.bridgeforge_version` 成为唯一骨架版本戳，init / update 不再创建或覆盖下游根 `VERSION`、`package.json`、`pyproject.toml`、`Cargo.toml`。下游模板注销强制版本 hook，遗留同名 hook 降级为兼容 no-op；状态与 snapshot 只显示骨架版本。BridgeForge 工厂自身改为仅在暂存 `templates/**` 或 `skills/**` 时由本地 pre-commit 强制暂存根 `VERSION`。

## [0.72.0] - 2026-07-30

- `[product][meta]` 移除 Codex / Claude 的 `stall_warning.py`、注册和 `[stall]` 响应契约；下游更新经受管 switch 强制删除两宿主项目级脚本，即使人工修改过也不保留，其他 hook 保持不动。
- `[product][meta]` 下游骨架版本唯一以根 `VERSION` 为准，init / update 同步 BridgeForge 根版本；版本 hook 与状态展示不再读取业务 manifest，业务 `package.json`、`pyproject.toml`、`Cargo.toml` 保持不改。

## [0.71.0] - 2026-07-29

- `[product][meta]` Rule 索引 hook 限定解析入口的“规则文件索引”章节，避免示例与说明中的路径被误收；新增只读 `--audit-all`，供 CI / 人工以无豁免模式复核索引完整性。Codex / Claude 模板与 BridgeForge dogfood 镜像同步，新增下游 fixture 覆盖。
- `[product][meta]` direct switch 现在仅发现首个 YAML frontmatter 中唯一 `bridgeforge_portable_rule: true` 的顶层 Rule，将其记录为无 target ownership 的 `untranslated` 迁移候选；绝不写入目标 Rule 或入口索引。自动 Rule 投影、分段、replacement、memory 路由和 root map 保持拒绝。
- `[product]` Codex `memory_search.py` 将宿主目录局部变量从 `claude_dir` 正名为 `host_dir`；parity 保留该有意命名差异的 `cleanup-only` 登记，并更新说明。

## [0.70.2] - 2026-07-29

- `[product]` 修复共享 BridgeForge 发布清单遗漏 `project_memory_writer.py` 和 `project_memory_recovery.py`：用户级更新包现在完整携带 Codex 下游 `$summary` 与 memory 恢复所需的项目脚本；同步入口版本标识。

## [0.70.1] - 2026-07-29

- `[product][repo][meta]` Codex 下游 `$summary` 新增确定性项目 memory 写入边界：受管项目只能经项目内写入器落到 `.codex/memory/` 并重建索引，禁止隐式回退用户级 `~/.codex/memories`；无参数 `/bridgeforge` 的既有项目维护分支可在明确确认后迁移带精确项目路径字段的遗留 note，并仅把严格为空的 `~/.codex/memory` 作为清理候选。所有公开提示统一为 `/bridgeforge`，不再出现不存在的 `/bridgeforge update`。

## [0.70.0] - 2026-07-28

### Added

- `[product][repo]` Codex / Claude Code 项目级 memory junction 改为双宿主独立的安全状态机：`SessionStart` 仅对正确 junction 静默 no-op，或在系统 memory 缺失且项目 memory 已存在时建链并验证；实目录迁移必须由无参数 `/bridgeforge` 的既有项目维护分支先展示计划并取得明确确认，只复制系统独有文件、跳过同内容文件，同路径内容冲突、错误或断裂 junction、路径异常均 fail-closed。迁移仅在完整性校验通过后删除系统 memory 并建链，禁止创建迁移备份。

### Changed

- `[product][repo]` Codex `SessionStart` 注册从无效的 `.codex/settings.json` 迁至 `.codex/hooks.json`；下游 init / update 按 `command` 身份合并受管 junction hook、保留第三方事件与 hook，并移除旧承载面的 junction 注册；adopt 仅审计 / 报告并延后至 update 处理。

## [0.69.1] - 2026-07-26

### Fixed

- `[product][repo]` 统一 shared-skill 分发文本为 LF：Git 属性强制文本以 LF 检出，GitHub 安装器 clone 时显式禁用 `core.autocrlf`，并在每次 `git-sync` 前按 GitHub 等价字节重建 manifest 哈希。修复 Windows CRLF 工作区生成的 manifest 与 GitHub LF blob 不匹配、导致下游用户级 `/bridgeforge` 安装停止的问题；新增 `core.autocrlf=true` 回归覆盖。

## [0.69.0] - 2026-07-25

### Added
- `[product][meta]` 下游 memory 改为按需创建的 `architecture/`、`engineering/`、`domain/`、`operations/`、`_inbox/` 与 `topics/<topic>/` 分类体系：新项目仅含 `MEMORY.md`；递归索引、检索与重复检测支持主题目录；`completed` / `superseded` topic 只从热区冷却，不物理归档。`summary`、`harvest`、`find-memory` 与 `$bridgeforge` init/update 同步采用该契约；旧项目更新先展示分类迁移计划，未经用户确认不移动 memory。topic rule 仍维持 debate 待决，未实现 `rules/topics/`。

### Changed
- `[meta]` 重写根 `README.md`：移除旧根 skill、六层文档、薄入口安装和归档式 switch 说明，改为当前 shared-skill 安装器、双宿主直接同步、五层文档与按需 memory 的产品入口。

## [0.68.0] - 2026-07-25

### Changed
- `[product][meta]` `$bridgeforge` 从根目录与 `doc/0_architecture/` 收拢到 `skills/bridgeforge/`；入口正文位于 `skills/bridgeforge/SKILL.md`，运行手册位于 `skills/bridgeforge/references/`。用户级安装路径保持 `bridgeforge/SKILL.md` 与 `bridgeforge/references/` 不变，`0_architecture/` 仅保留架构与设计资料。

## [0.67.0] - 2026-07-25

### Changed
- `[product][meta]` 下游文档体系改为 `0_architecture / 1_delivery / 2_bugs / 3_reference / 4_archive`：需求以确认卡、计划、验收和正式 debate 组成单 topic 交付包；`doc/README.md` 以 `delivery_layout: flat|milestone` 决定 `1_delivery/<topic>` 或 `1_delivery/<M>/<topic>`。确认卡取代独立 decision 文档，Bug 有独立闭环，完成事项仅经用户确认后归档。init 新增布局选择，update 对旧目录只提出迁移清单，禁止静默移动；BridgeForge 自身文档、归档扫描器与共享 command bundle 同步迁入该路径。Codex 模板升至 `0.38.0`，Claude 模板升至 `0.28.0`。

## [0.66.0] - 2026-07-25

### Changed
- `[product][meta]` **switch 改为项目双骨架直接同步**：`.codex` 与 `.claude` 长期并存；`/bridgeforge switch <当前宿主>` 以目标目录中的 `.bridgeforge-map.json` 管理可验证的语义组，不再创建、读取或写入项目根 `.bridgeforge/` archive、receipt 或 lineage。仅 clean generated output 可被后续自动更新或删除；人工修改、map 异常、forked projection 和不可转译项保留并报告 `completed_with_gaps`。当前宿主入口强制传递 host guard；支持 portable memory 与 `/permissions` JSON Pointer，hooks、入口、agents 等宿主专属资产不原样复制。可捕获异常精确回滚；强杀/断电后 map/live 不一致保守冲突，不承诺跨文件原子恢复。Claude 模板升至 `0.27.0`，Codex 模板升至 `0.37.0`。

## [0.65.1] - 2026-07-25

### Changed
- `[product][meta]` 将 BridgeForge command bundle 的五份运行手册从根 `references/` 合并至 `doc/0_playbook/`；分发清单只携带该编号子树，需求卡、设计记录、pending 与 archive 继续留在仓库。下游同步后 `/bridgeforge` 与 `/bridgeforge switch <agent>` 的用户入口不变。

## [0.65.0] - 2026-07-25

### Added
- `[product][meta]` **switch 项目级资产语义迁移**：`/bridgeforge switch <claude|codex>` 在检测到旧 live 或目标 archive 时先输出逐项 schema v2 migration manifest 提案并以 exit `2` 零写入停止；主对话逐项展示 source、目标原生 projection、diff、source / target ownership、approval 与 evidence，只有显式确认后才通过底层 `--manifest` 受控执行。成功收据固定写入 `.bridgeforge/migrations/<migration_id>/receipt.json`，持久保存 constraint lineage、hash、adapter 来源和验证证据。

### Changed
- `[product]` switch 的目标基线改为含 `.bridgeforge_version` 的当前目标模板完整安装面；只有 schema v2 receipt 的 ownership + hash 可作 provenance，旧 schema receipt 与 legacy archive 均 fail-closed。archive 仅允许 proven `user-owned` 机械 replay；`constraint-generated` 无注册 adapter 时阻断。`source_owner` / `target_owner` 分离，禁止 ownership 或 hard constraint 降级伪造。
- `[product]` switch 执行改为 source backup → 临时 stage → 输入与 stage exact-tree 重检 → detached source exact-tree 复核 → target move journal 并启用 → live exact-tree 验证 → 归档 → receipt 的可恢复事务；backup copy / restore、detached tree 与 finalized archive 均和 approved source state 对账。archive destination 采用排他 claim，预存/竞态碰撞立即阻断；rollback 只删除本事务 owned archive，空的 `<archive>/<agent>` 父目录也仅在本事务创建时删除，绝不清理他人或既存路径。Windows 路径碰撞、symlink/junction/reparse point 和越界写入均 fail-closed。
- `[product]` **诚实收紧 evidence 边界**：source/target 任一侧为可执行文件或 hook 时要求更高证据，但当前没有代码注册且可验证的 trusted sandbox runner；任何 manifest `evidence.command` 都禁止执行并立即阻断，`contract-smoke` / `native-host` 均返回 `sandbox-unavailable`。因此本版本只支持完成纯文本约束迁移，不以普通 subprocess 或文本确认冒充可执行约束验证。
- `[product]` schema v2 receipt 与 archive 必须按 canonical Windows 路径、双向 inventory 和逐文件 hash 完全对账；三跳 lineage duplicate 仅 stable constraint ID 相同者可 `not-applicable`，禁止按路径或内容相似度跳过。
- `[product]` 移除旧的 memory/settings 逐项参数、cleanup-only 和整包 archive 恢复语义，且不新增任何用户迁移 CLI。
- `[product]` **下游动作**：同步 Codex `0.36.0` 或 Claude `0.26.0` 模板及新版 BridgeForge command bundle；继续使用原 `/bridgeforge switch <agent>` 入口，由 agent 完成 manifest 审核，不要直接调用脚本内部 `--manifest`。

## [0.64.0] - 2026-07-25

### Added
- `[product][repo][meta]` **共享 Skill 双骨架分发**：新增 Windows-only 首次安装器、GitHub `main` manifest 分发与可恢复 updater；Codex/Claude 分别安装至 `~/.codex/skills/` 与 `~/.claude/skills/`，以平台账本识别受管 skill、强制覆盖受管内容、保留第三方同目录内容，并在异常时通过操作日志恢复双端一致状态。首次安装不再处理 `~/.agents/`，只删除已核验且目标为实体上游仓库的 `~/.bridgeforge` junction。

### Changed
- `[product]` `/bridgeforge` 改为从已安装 command bundle 运行，无参数时显式同步共享 skill；运行时不再读取、pull 或 fallback 到 `~/.bridgeforge`、`~/.agents` 或本地工作副本。存量项目的 `.agents/` 只在当前项目 dry-run 并取得确认后迁移；Codex 项目私有 skill 收敛至 `.codex/skills/`。
- `[product]` Codex 模板版本升至 `0.35.0`，Claude 模板版本升至 `0.25.0`，根入口与两份 legacy wrapper 升至 `0.64.0`。

## [0.63.0] - 2026-07-24

### Added
- `[product][repo][meta]` **新增通用 `explain` skill**：显式 `$explain` 或用户明确要求白话、举例、表示未理解时，按“结论 → 白话解释 → 当前话题例子”输出；跟随用户语言并保留条件、不确定性和限制，只解释，不实施或重设计。下游维护契约将其纳入共享 `skills/`；Codex 路由以纯主线程 `main/all` 登记并同步 dogfood manifest；fixture 验证安装说明契约、缺失/漂移检测及已有本地定制不被静默覆盖，真实 agent 安装执行与运行时发现仍待实机验证。Claude 模板版本升至 `0.24.0`，Codex 模板版本升至 `0.34.0`，根版本与两套 BridgeForge 薄入口升至 `0.63.0`。

## [0.62.1] - 2026-07-23

### Changed
- [product][repo][meta] Codex `/bridgeforge` 在 init/update/adopt 首次遇到无 marker 项目时询问并保存项目级订阅档位：明确 200 美元及以上使用高档（Terra+high / implementation Sol+high），其余或不明使用保守档（Terra+medium / implementation Terra+high）。新增项目级路由脚本、动态策略机检、用户级 `~/.codex/config.toml` 读写保护测试和 dogfood 高档 marker；已有 marker 不重复询问，仅按用户主动要求切换。Claude 不变。

## [0.62.0] - 2026-07-15

### Added
- `[product][repo][meta]` **降低 Codex 启动与长对话成本**：`context_warning.py` 改读当前 JSONL token 事件并优先采用日志窗口，新增 8 万经济线、14 万交接线、20 万危险线和缓存失效提示；新增只输出规模、不泄露正文的 `context_cost_report.py`；memory 热索引增加 6000 字符预算和单条摘要截断。

### Changed
- `[product][meta]` **标准化全部 19 个 BridgeForge skill**：入口只保留发现、硬闸和主流程，低频步骤下沉到一层 `references/`；根 skill 从 784 行缩至 205 行，统一 metadata、输出收据和停止条件，不增加 `agents/openai.yaml`，不改变既有高风险确认边界。
- `[product]` **补齐 `git-sync` 沙箱权限恢复契约**：首次在 `git fetch` / `.git/FETCH_HEAD` 权限阶段失败时，保留原命令并申请受限的沙箱外重试；禁止改走手工 Git、修改 ACL 或把网络/分叉/凭据问题误报为恢复成功。
- `[product][repo]` **把上下文预算写进机检**：skill 单文件上限 500 行、单条 description 上限 500 字、目录总 description 上限 4000 字，并检查一层 reference 死链；Codex 自身配置与下游模板同步 dogfood。

## [0.61.2] - 2026-07-15

### Added
- `[product][meta]` **新增 Codex skill 分段路由契约**：以 `.codex/skill-routing.json` 覆盖 18 个下游通用 skill 的只读、实现、审计和主控阶段；入口要求显式分派 named custom agent，静态策略检查与 downstream fixture 同步阻断漏路由、审计降档和自动 xhigh。新增 `mechanical-sync-worker`（Luna / low）专门承接用户显式 `$git-sync` 的受控同步脚本；全局 `$bridgeforge` 入口保持 Terra 主控。该契约不能替代运行时 smoke test，也不承诺总 token 必然下降。Codex 模板版本升至 `0.32.1`，根版本与两套 BridgeForge 薄入口升至 `0.61.2`。

## [0.61.1] - 2026-07-14

### Fixed
- `[product]` **同步 Claude / Codex BridgeForge 薄入口版本显示**：两份入口 wrapper 已始终读取完整 `~/.bridgeforge/SKILL.md`，功能实际跟随根版本；本次补齐其遗留的 `0.60.2` frontmatter，使菜单显示与根 `VERSION` / 完整 skill 一致为 `0.61.1`。

## [0.61.0] - 2026-07-14

### Added
- `[product][meta]` **新增统一需求确认 skill `confirm`**：支持用户直接以单题选择式访谈理清需求，生成并写入完整确认卡后自动交接 `develop`、`debate` 或 `collab`。三项高级 skill 改为先校验确认卡的目标、范围、约束和验收；缺少、失配或过时即强制进入 `confirm`，避免重复需求访谈。`develop` 只保留实施前确认，`debate` 只保留方案确认，`collab` 只保留拆分确认。模板版本升至 Claude `0.23.0`、Codex `0.32.0`，根版本与 BridgeForge 入口升至 `0.61.0`。

## [0.60.5] - 2026-07-14

### Fixed
- `[product][meta]` **明确 `develop` 的显式调用与降级语义**：用户显式 `/develop` 或 `$develop` 默认走完整的大需求流程，agent 不得按文件数自行退出；仅在最小只读研读后判断影响小时，才能用单题选择让用户决定是否降级。用户选择降级后仍须确认包含目标、改动范围、验收方式的简短卡才可实现。同步收紧最终自然语言确认的适用条件，并禁止以更新需求文档追认未确认的用户可见行为、业务规则、接口、范围或验收变化。模板版本升至 Claude `0.22.5`、Codex `0.31.5`，根版本与 BridgeForge 入口升至 `0.60.5`。

## [0.60.4] - 2026-07-14

### Fixed
- `[product][meta]` **`develop` 的需求发现改为用户主导的单题选择式访谈**：agent 先列出实际涉及的开发要点，再每轮只以一个具体、互斥的选择题确认一项；用户回答后才问下一项，回答“其他”或“暂不确定”也必须通过下一道单题选择确认处理方式。取消“问满若干题即可收口”，只有所有涉及要点都获得用户选择、待定处理或明确排除后，才展示真实需求汇总卡；用户必须在最终单题中选“准确，开始落盘并实现”才可进入开发。模板版本升至 Claude `0.22.4`、Codex `0.31.4`，根版本与 BridgeForge 入口升至 `0.60.4`。

## [0.60.3] - 2026-07-14

### Fixed
- `[product][meta]` **`develop` 不再在既有业务载体需求中仓促锁定方向**：将 Step 1 拆为“事实核验 → 基于事实的需求共创 → 修改方向确认”；用户点名文件、表格、页面、报表、接口、数据库或既有流程并要求重构 / 接入 / 扩展 / 替换时，先只读核验真实结构及关联读写链路，再围绕记录单位、填写时点、状态例外和历史语义讨论。确认卡新增已核实事实、已确认业务规则、数据映射、合理假设与剩余风险；未覆盖这些内容不得进入落盘。轻量出口不得绕过未核验的点名载体。模板版本升至 Claude `0.22.3`、Codex `0.31.3`，根版本与 BridgeForge 入口升至 `0.60.3`。

## [0.60.2] - 2026-07-11

### Changed
- `[product][repo][meta]` **Codex 模型选择范围收窄到 GPT-5.6 家族**：保留按任务成本分层的 effort 策略，但将默认主对话从 `gpt-5.5 + medium` 改为 `gpt-5.6-terra + medium`，轻量探索从 `gpt-5.5 + low` 改为 `gpt-5.6-luna + low`；实现 worker 继续 `gpt-5.6-terra + high`，复核与 xhigh 继续 `gpt-5.6-sol + high/xhigh`。同步更新 Codex template、dogfood 配置、模型策略机检、入口说明、portability rule、project memory 和成本路由需求包；Codex 模板版本升至 `0.31.2`，根版本与两套 BridgeForge 薄入口升至 `0.60.2`。

## [0.60.1] - 2026-07-11

### Changed
- `[product][meta]` **大需求交付 skill 简化命名为 `develop`**：将 `skills/delivery-flow/` 重命名为 `skills/develop/`，同步 Claude `/develop` 与 Codex `$develop` 触发指针、通用 skill 分发清单、退役墓碑和 harness parity 校验；旧 `feature-dev` / `delivery-flow` 不再作为当前命令入口。模板版本升至 Claude `0.22.2`、Codex `0.31.1`，根版本与两套 BridgeForge 薄入口升至 `0.60.1`。

## [0.60.0] - 2026-07-10

### Changed
- `[product][repo][meta]` **Codex 按任务成本路由并保护用户级模型配置**：默认主对话与轻量检索改为 `gpt-5.5 + medium/low`，明确开发/跨文件判断为 `gpt-5.6-terra + high`，高风险实现与独立审查保留 `gpt-5.6-sol + high`，`xhigh` 仍只由用户当次选择。新增 `user_config_write_guard.py`，接入 Bash、PowerShell 与文件编辑的 PreToolUse，禁止骨架写入 `~/.codex/config.toml`；模型策略机检与下游 fixture 同步覆盖绝对、环境变量与波浪路径边界。Codex 模板版本升至 `0.31.0`，根版本与两套入口升至 `0.60.0`。

## [0.59.2] - 2026-07-10

### Changed
- `[product][meta]` **大需求交付 skill 更名为 `delivery-flow`**：将 `skills/feature-dev/` 重命名为 `skills/delivery-flow/`，同步 Claude `/delivery-flow` 与 Codex `$delivery-flow` 触发指针、通用 skill 分发清单和 harness parity 校验，避免名称只表达开发阶段而遗漏需求澄清、验证与试用反馈闭环；模板版本升至 Claude `0.22.1`、Codex `0.30.2`，根版本与两套 BridgeForge 薄入口升至 `0.59.2`。

## [0.59.1] - 2026-07-10

### Changed
- `[product][repo][meta]` **Codex ctx-budget 默认窗口校准到 353K**：根据用户当前 `/status` 观察，Codex 背景信息上限已从先前实测约 `258K` 提升到 `353K`；`templates/codex/hooks/context_warning.py` 与 dogfood `.codex/hooks/context_warning.py` 的 `DEFAULT_CODEX_WINDOW` 同步改为 `353_000`，保留 `BRIDGEFORGE_CODEX_CTX_WINDOW` 覆盖能力，不改变 Claude 侧 1M 逻辑。同步更新 Codex `rules/anti_drift_hooks.md`、ctx-management 需求包和 project memory；`templates/codex/VERSION` 升至 `0.30.1`，根 `VERSION` / `SKILL.md` 与两套 `/bridgeforge` 薄入口版本升至 `0.59.1`。

## [0.59.0] - 2026-07-10

### Changed
- `[product][repo][meta]` **Codex 模型 / effort 路由升级到 GPT-5.6 代际**：`templates/codex/config.toml` 与 dogfood `.codex/config.toml` 默认主对话改为 `gpt-5.6-terra + medium`；四档 custom agent 同步升级为 `light-explorer = gpt-5.6-luna + low`、`implementation-worker = gpt-5.6-sol + high`、`review-auditor = gpt-5.6-sol + high`、`xhigh-auditor = gpt-5.6-sol + xhigh`，并保留 `xhigh` 必须用户当轮明确确认的门槛。同步更新 `model_policy_check.py` 机检期望、Codex `AGENTS.md`、`rules/portability.md`、settings 注释、project memory 和 feature-dev 需求包 `doc/1_plan/codex-model-routing-56/`；`templates/codex/VERSION` 升至 `0.30.0`，根 `VERSION` / `SKILL.md` 与两套 `/bridgeforge` 薄入口版本升至 `0.59.0`。

## [0.58.0] - 2026-07-10

### Added
- `[product][repo][meta]` **新增非 ASCII shell 中转防护 hook**：Claude / Codex 模板新增 `non_ascii_shell_guard.py` 并接入 `PreToolUse(Bash)`，当命令同时含非 ASCII 文本并进入 shell 写入或动态执行路径时阻断，提示改用 `apply_patch`、Edit/Write 或显式 UTF-8 文件；`encoding_check.py` 扩展可疑连续问号 / `U+FFFD` 扫描，编辑后软提示、pre-commit 检查 staged 文本，并修复两套模板与 dogfood settings 中已存在的问号乱码注释。新增 feature-dev 需求包 `doc/1_plan/non-ascii-shell-guard/`；`templates/claude/VERSION` 升至 `0.22.0`，`templates/codex/VERSION` 升至 `0.29.0`，根 `VERSION` / `SKILL.md` 与两套 `/bridgeforge` 薄入口版本升至 `0.58.0`。
- `[product][repo][meta]` **新增跨项目写入保护 hook**：Claude / Codex 模板新增 `cross_project_write_guard.py` 并接入 `PreToolUse(Bash|PowerShell|Write|Edit|MultiEdit)`，阻断当前对话项目根外的显式写入、删除、移动和危险外部 git 操作，避免 A 项目对话框静默修改 B 项目代码；同步 dogfood 到 BridgeForge 自身 `.claude` / `.codex`。新增 feature-dev 需求包 `doc/1_plan/cross-project-write-guard/`。

## [0.57.3] - 2026-07-09

### Fixed
- `[product][repo][meta]` **修复 Codex ctx-budget 误用 Claude 1M 窗口假设**：保留 Claude 骨架已验证的 `context_warning.py` 结构和 Claude 侧 1M 口径不变，仅将 Codex 模板与 BridgeForge dogfood 副本改为按 `/status` 实测约 `258K` 的 `258_000` 有效窗口，并支持 `BRIDGEFORGE_CODEX_CTX_WINDOW` 校准覆盖；`[ctx-budget]` 输出新增 `surface=codex`、`token_source`、`window_source`，文档补充 Claude 是参考基准、Codex 需按自身窗口校准。新增 feature-dev 需求包 `doc/1_plan/ctx-management/`；`templates/codex/VERSION` 升至 `0.28.3`，根 `VERSION` / `SKILL.md` 与两套 `/bridgeforge` 薄入口版本升至 `0.57.3`。

## [0.57.2] - 2026-07-09

### Changed
- `[product][repo][meta]` **统一 BridgeForge 文档系统为 `doc/`**：迁移根目录旧 `docs` 内容到 `doc/3_design/`、`doc/4_archive/`、`doc/9_reference/`，重建 `doc/README.md` 唯一索引，并删除空的旧 `docs` 目录；同步修正 README / AGENTS / CLAUDE / SKILL / skills / templates / tests / dogfood hooks/scripts 中的旧路径引用，Codex harness parity 报告生成目标改为 `doc/3_design/codex-harness-parity.md`。新增 feature-dev 需求包 `doc/1_plan/doc-unification/`；`templates/claude/VERSION` 升至 `0.21.2`，`templates/codex/VERSION` 升至 `0.28.2`，根 `VERSION` / `SKILL.md` 与两套 `/bridgeforge` 薄入口版本升至 `0.57.2`。

## [0.57.1] - 2026-07-09

### Fixed
- `[product][repo][meta]` **修复显式 switch 到目标 agent 时旧 live 骨架残留**：`SKILL.md` 的 switch 分流条件改为只有“目标 agent 完整存在且旧 agent live 路径不存在”才短路为普通维护；若 `AGENTS.md + .codex/` 与 `CLAUDE.md / .claude/` 同时存在，仍进入 `bridgeforge_switch.py`。切换脚本新增 cleanup-only 路径：目标骨架完整时不覆盖目标文件，只归档/删除旧 agent 并合并 memory/settings；目标入口 + 配置目录但缺 `settings.json` 仍按部分目标冲突阻断。补 harness 覆盖双向 cleanup-only 与部分目标冲突场景。`templates/claude/VERSION` 升至 `0.21.1`，`templates/codex/VERSION` 升至 `0.28.1`，根 `VERSION` / `SKILL.md` 与两套 `/bridgeforge` 薄入口版本升至 `0.57.1`。

## [0.57.0] - 2026-07-08

### Added
- `[product][repo][meta]` **移植 Claude 安全与轻量检查 hook 到 Codex 模板**：新增 `.codex/hooks/git_add_all_guard.py`、`.codex/hooks/memory_dup_check.py`、`.codex/hooks/cargo_default_run_check.py` 并接入 Codex 模板与 BridgeForge 自身 `.codex` dogfood；Codex 版按 stdin JSON → `CODEX_TOOL_INPUT` / `CODEX_TOOL_NAME` → legacy `CLAUDE_*` 的输入范式适配，分别用于阻断高风险 bulk git add、新建 Codex memory 前提示同主题碎片化、编辑多 `[[bin]]` 的 `Cargo.toml` 后提示缺少 `default-run`；同步登记 `harness_parity_check.py` 差异分类并刷新 parity 报告为 `OK`。`templates/codex/VERSION` 升至 `0.28.0`，根 `VERSION` / `SKILL.md` 与两套 `/bridgeforge` 薄入口版本升至 `0.57.0`。

## [0.56.0] - 2026-07-08

### Added
- `[product][repo][meta]` **新增 Claude 模板安全与轻量检查 hook**：新增 `git_add_all_guard.py`、`memory_dup_check.py`、`cargo_default_run_check.py` 并接入 Claude 模板与 BridgeForge 自身 `.claude` dogfood；分别用于阻断高风险 bulk git add、新建 memory 前提示同主题碎片化、编辑多 `[[bin]]` 的 `Cargo.toml` 后提示缺少 `default-run`。`templates/claude/VERSION` 升至 `0.21.0`，根 `VERSION` / `SKILL.md` 与两套 `/bridgeforge` 薄入口版本升至 `0.56.0`。
## [0.55.4] - 2026-07-08

### Changed
- `[product][repo][meta]` **关闭 Codex harness parity 未归类差异**：`harness_parity_check.py` 扩展覆盖 `templates/*/memory`，新增共享 `skills/*/SKILL.md` metadata / BOM / Claude-only marker 检查；20 个 Claude/Codex 差异全部登记为 `expected-codex-adapter` / `codex-only` / `codex-path-adapter` / `cleanup-only`，报告状态可在无缺失、无未分类差异、无 skill 问题时变为 `OK`。同时收紧 slash skill 归一化，只替换独立 `/skill` 命令，并在原文件字节一致时直接判无差异，避免路径片段或共享脚本被误报；`templates/codex/VERSION` 升至 `0.27.4`，根 `VERSION` / `SKILL.md` 与两套 `/bridgeforge` 薄入口版本升至 `0.55.4`。

## [0.55.3] - 2026-07-08

### Fixed
- `[product][repo]` **修复 memory_lint 运行态误报**：`memory_lint.py` 的 MEMORY.md 链接解析支持带连字符 / 点号的 memory 文件名，并把生成索引 `MEMORY_COLD.md` 与 `MEMORY.md` 一起排除出 orphan 检测，避免 Codex / Claude 在编辑 memory 后把正常文件误报成未索引；同步 Claude/Codex 模板与自身 dogfood，`templates/codex/VERSION` 升至 `0.27.3`，`templates/claude/VERSION` 升至 `0.20.3`，根 `VERSION` / `SKILL.md` 与两套 `/bridgeforge` 薄入口版本升至 `0.55.3`。

## [0.55.2] - 2026-07-08

### Changed
- `[product][repo]` **把 BOM 检查前移到编辑后**：`encoding_check.py` 除 pre-commit 硬拦外，同步接入 Claude/Codex 模板与自身 dogfood settings 的 `PostToolUse(Edit|Write|MultiEdit)`，编辑 md/json/rule/script/入口等受管文本文件后立即扫描 BOM 并打印 `[encoding]` 信号；`templates/codex/VERSION` 升至 `0.27.2`，`templates/claude/VERSION` 升至 `0.20.2`，根 `VERSION` / `SKILL.md` 与两套 `/bridgeforge` 薄入口版本升至 `0.55.2`。

## [0.55.1] - 2026-07-08

### Fixed
- `[product][repo][meta]` **统一 BridgeForge 全 repo UTF-8 无 BOM 红线**：剥离 Codex 模板与 dogfood 副本中已混入的 UTF-8 BOM，覆盖 `templates/codex/memory/MEMORY.md`、`_stats.json`、Codex hooks/rules/scripts/doc 等文本入口，并补齐 `encoding_check.py` 到 Claude/Codex 模板与自身 `.claude` / `.codex` dogfood 副本；三份 `.githooks/pre-commit` 现在会硬拦文本文件开头 `EF BB BF`，harness 新增 `encoding-no-bom` 回归。`templates/codex/VERSION` 升至 `0.27.1`，`templates/claude/VERSION` 升至 `0.20.1`，根 `VERSION` / `SKILL.md` 与两套 `/bridgeforge` 薄入口版本升至 `0.55.1`。

## [0.55.0] - 2026-07-08

### Added
- `[product][repo][meta]` **Codex harness 对齐与长期对照检查**：Codex hook 输入回退改为 stdin JSON 优先、`CODEX_TOOL_INPUT` / `CODEX_TOOL_NAME` 次之、旧 `CLAUDE_TOOL_INPUT` / `CLAUDE_TOOL_NAME` 仅作兼容兜底；Codex 入口文案统一回 `/bridgeforge`，不再把 BridgeForge 日常入口写成 `$bridgeforge`。新增 `templates/codex/scripts/harness_parity_check.py` 并 dogfood 到 `.codex/scripts/`，生成 `doc/3_design/codex-harness-parity.md` 作为 Claude/Codex harness 长期对照清单；Codex git-sync 执行器在暂存前刷新该报告，`skills/git-sync` 同步说明刷新步骤。新增 feature-dev 需求包 `doc/1_plan/codex-harness-parity/`；`templates/codex/VERSION` 升至 `0.27.0`，根 `VERSION` / `SKILL.md` 与两套 `/bridgeforge` 薄入口版本升至 `0.55.0`。

## [0.54.0] - 2026-07-08

### Added
- `[product][repo][meta]` **Codex 模型 / effort 分层路由落地**：新增 `templates/codex/config.toml`，默认主对话固定为 `gpt-5.5 + medium`；新增 `templates/codex/agents/{light-explorer,implementation-worker,review-auditor,xhigh-auditor}.toml` 四档子 agent，分别承接轻量探索、开发实现、独立复核和需用户确认的 `xhigh` 超强审计；新增 `model_policy_check.py`，SessionStart 只读提示配置漂移、pre-commit 模式硬拦 `config.toml` / agents 策略漂移，并 dogfood 到 `.codex/`。同步更新 Codex `AGENTS.md`、`rules/portability.md`、settings 注册、harness 覆盖和 feature-dev 需求包；顺手去除 `templates/codex/settings.json` UTF-8 BOM，避免普通 UTF-8 JSON 解析失败。`templates/codex/VERSION` 升至 `0.26.0`，根 `VERSION` / `SKILL.md` 与两套 `/bridgeforge` 薄入口版本升至 `0.54.0`。

## [0.53.0] - 2026-07-08

### Added
- `[product][repo][meta]` **Codex `$git-sync` 新增低弹窗机械执行器**：新增 `templates/codex/scripts/codex_git_sync.py`，并 dogfood 到 `.codex/scripts/codex_git_sync.py`。`skills/git-sync/SKILL.md` 在 Codex 中优先使用单条 `python .codex/scripts/codex_git_sync.py --message "<提交信息>"` 命令承接 `fetch` / ahead-behind 判断 / memory 索引重建 / `add` / `commit` / `push` / 最终干净检查，提权时使用持久前缀规则 `["python", ".codex/scripts/codex_git_sync.py"]`，避免为多个 git 子命令反复弹窗；脚本遇到 diverged、缺 upstream、stash 冲突、push 竞态时停止报告，不自动 rebase / merge / reset / force push。新增 harness 用本地 bare remote 验证执行器能提交、推送并保持工作区干净。`templates/codex/VERSION` 升至 `0.25.0`，根 `VERSION` / `SKILL.md` 与两套 `/bridgeforge` 薄入口版本升至 `0.53.0`。

## [0.52.3] - 2026-07-08

### Fixed
- `[product][meta]` **把用户级骨架库刷新提前到 `/bridgeforge` 薄入口**：Codex / Claude 两个叶子 wrapper 在读取完整 `~/.bridgeforge/SKILL.md` 前先对完整仓库执行 `git pull --ff-only`，pull 成功后才进入 init / update / adopt / switch 判场；pull 失败时停止，不继续用旧模板执行。根 `SKILL.md` 同步新增 Step -2 兜底刷新，并把原本位于普通判场前的 pull 前移到 switch 分流之前，避免 `/bridgeforge switch ...` 绕过最新模板。README / INSTALL 同步说明自动刷新语义；根 `VERSION`、根 `SKILL.md` 与两套 `/bridgeforge` 薄入口版本升至 `0.52.3`。

## [0.52.2] - 2026-07-08

### Changed
- `[product][meta]` **收敛 `/bridgeforge` 命令判场语义**：根 `SKILL.md` 明确用户只需记住 `/bridgeforge` 与 `/bridgeforge switch <claude|codex>`；普通 `/bridgeforge` 维护当前正在运行的 agent 骨架，已托管项目更新、旧骨架收编、既有项目首次接入均走保守判场。若当前 agent 骨架不存在但另一套 agent 骨架存在，先提示继续将执行 switch，用户确认后才启动 `bridgeforge_switch.py`，禁止静默多铺一套。补齐当前 agent 入口/rules 已存在但不像 BridgeForge 时的首次接入兜底，README / INSTALL / 需求包同步更新；根 `VERSION`、根 `SKILL.md` 与两套 `/bridgeforge` 薄入口版本升至 `0.52.2`。

## [0.52.1] - 2026-07-08

### Fixed
- `[product][meta]` **收紧 `feature-dev` 澄清到落盘的授权闸**：`skills/feature-dev/SKILL.md` 将 Step 1 改为“需求澄清与修改方向确认”，明确点名 `feature-dev` 不等于授权写文件；在落盘前必须输出目标 / 不做 / 拟修改 / 验收 / 自动化边界确认卡，并等待用户明确确认。Step 2 以后改为自动执行闭环，中途只在卡点、高风险或完成交付时打断用户，避免讨论阶段被 agent 自行判定为已收敛后直接创建需求包。根 `VERSION` / `SKILL.md` 与两套 `/bridgeforge` 薄入口版本升至 `0.52.1`。

## [0.52.0] - 2026-07-08

### Added
- `[product][repo][meta]` **新增通用 skill metadata 提交闸**：新增 `skill_metadata_check.py`，对 `skills/<name>/SKILL.md` 的 frontmatter 做 pre-commit 硬拦，要求 `name` 与目录一致、`description` 非空、使用 `user_invocable: true` 当前拼写并提供 `argument`，同时拒绝 BOM 开头和旧 `user-invocable` 拼写。根 `.githooks/pre-commit`、Claude/Codex 模板 `.githooks/pre-commit`、dogfood `.claude/.codex/hooks/` 与 harness 均已接入；补齐现有通用 skill 的 `user_invocable` / `argument` 元数据，避免新增 skill 再出现“源头存在但不可手动调用”的漏标。`templates/claude/VERSION` 升至 `0.20.0`，`templates/codex/VERSION` 升至 `0.24.0`，根 `VERSION` / `SKILL.md` 升至 `0.52.0`。

## [0.51.1] - 2026-07-08

### Fixed
- `[product][meta]` **补齐 `feature-dev` 可手动调用元数据**：`skills/feature-dev/SKILL.md` 增加 `user_invocable: true` 和参数说明，避免通用 skill 已在 BridgeForge 源头存在、但同步到用户级 skill 货架后仍不显示为可调用入口。根 `VERSION` / `SKILL.md` 与两套 `/bridgeforge` 薄入口版本升至 `0.51.1`。

## [0.51.0] - 2026-07-08

### Changed
- `[product][repo][meta]` **用户级 BridgeForge 工厂源头改为 `~/.bridgeforge`**：完整 BridgeForge 仓库不再推荐放在 Codex 专属 `~/.agents/bridgeforge-home` 或 Claude 的 `~/.claude/skills/bridgeforge` 下，统一放到中立 `~/.bridgeforge`。Codex 与 Claude Code 的 `skills/bridgeforge/SKILL.md` 都改为叶子薄入口，分别复制 `scripts/codex_bridgeforge_entry.SKILL.md` / `scripts/claude_bridgeforge_entry.SKILL.md`，再读取 `~/.bridgeforge/SKILL.md`。`skill_sync_check.py` 改为从 `~/.bridgeforge/skills` 比对通用 skill 源，`bridgeforge_switch.py` 优先识别 `~/.bridgeforge` 并保留旧路径 fallback。同步更新 README / INSTALL / SKILL.md / harvest 说明 / skill-distribution 文档，新增 feature-dev 需求包 `doc/1_plan/bridgeforge-home-layout/`。`templates/claude/VERSION` 升至 `0.19.0`，`templates/codex/VERSION` 升至 `0.23.0`，根 `VERSION` / `SKILL.md` 升至 `0.51.0`。

## [0.50.0] - 2026-07-08

### Added
- `[product][meta]` **新增 `feature-dev` 大需求交付流水线 + 入口模板瘦身**：新增 `skills/feature-dev/SKILL.md`，把“渐进澄清 → 按 `doc/` 规范落盘需求包 → 自动拆解开发 → 交付前独立 verification / review agent → 用户试用反馈修小 bug”固化成通用 skill。Claude/Codex 入口模板的 `[clarify]` 响应新增 `/feature-dev` / `$feature-dev` 触发指针，较大需求不再临时手搓流程；同时将两套入口文件压缩为“常驻红线 + 信号路由 + rule 索引”，把长解释交回 `rules/*` 承接，降低常驻上下文。`workflow.md` 的 doc/ 依赖说明同步加入 feature-dev 并去掉过时固定 skill 计数。`SKILL.md` 通用 skill 速查与复制清单补入 feature-dev，README 去掉“13 个 skill”固定计数。`templates/claude/VERSION` 升至 `0.18.0`，`templates/codex/VERSION` 升至 `0.22.0`，根 `VERSION` / `SKILL.md` 升至 `0.50.0`。

## [0.49.0] - 2026-07-07

### Changed
- `[product][repo][meta]` **`/bridgeforge switch` 改为归档恢复模型**：`switch claude|codex` 不再按“删除旧模板文件 + 复制新模板”硬切；跨 agent 切换现在会把旧 agent 骨架归档到当前项目 `.bridgeforge/archive/<agent>/<timestamp>/`，每个 agent 只保留最新归档，归档成功后删除旧原路径。目标 agent 优先从当前项目归档恢复，没有归档才从上游模板安装；目标 live path 已存在时停止，不覆盖。memory 合并到目标 agent，完全重复自动去重、相似冲突逐条确认；settings 默认不迁移，需逐项确认；hooks / skills / rules / 入口文件默认只归档并报告，不自动迁移。同步更新根脚本、Claude/Codex 模板脚本、`.claude` / `.codex` dogfood 副本、`SKILL.md` / README / INSTALL / Codex 叶子入口，并新增 harness 覆盖归档恢复、Codex→Claude 归档范围、目标冲突、半成品目标冲突、dry-run 完整清单、memory 冲突、settings 逐项迁移、无旧骨架启用和同 agent no-op。`templates/claude/VERSION` 升至 `0.16.0`，`templates/codex/VERSION` 升至 `0.20.0`，根 `VERSION` / `SKILL.md` 升至 `0.49.0`。

## [0.48.1] - 2026-07-07

### Fixed
- `[product][repo]` **Codex 模板 pre-commit BOM 修复**：剥离 `templates/codex/.githooks/pre-commit` 文件头 UTF-8 BOM，恢复首字节 `#!`，避免下游 Git for Windows 执行 hook 时误报 `cannot spawn .githooks/pre-commit: No such file or directory`。同时修正 `.gitattributes` 中模板 hook 路径为 `templates/*/.githooks/**`，并在 harness 新增三份 pre-commit 首字节检查，要求根、Claude 模板、Codex 模板均以 `23 21` 开头且无 BOM。`templates/codex/VERSION` 升至 `0.19.1`，根 `VERSION` / `SKILL.md` 升至 `0.48.1`。

## [0.48.0] - 2026-07-07

### Added
- `[product][repo][meta]` **`/bridgeforge switch` 强保护逐项决策**：`scripts/bridgeforge_switch.py` 在 dirty / untracked 的 agent 骨架文件触发强保护时，不再只给一句 blocked 结论；新增 `--interactive` 终端逐项确认，以及 `--apply-blocked PATH` / `--keep-blocked PATH` / `--delete-unknown PATH` 三个非交互回放参数。默认仍是不改任何文件并退出，agent 必须像更新模式一样逐项让用户选择覆盖/删除、保留跳过，或停止。同步更新两套模板脚本、根脚本、`.claude` / `.codex` dogfood 副本、`SKILL.md` / README / INSTALL / Codex 叶子入口；`templates/codex/VERSION` 升至 `0.19.0`，`templates/claude/VERSION` 升至 `0.15.0`。

## [0.47.0] - 2026-07-07

### Fixed
- `[product][meta]` **Codex `/bridgeforge` slash 入口统一**：Codex 与 Claude Code 的 bridgeforge 日常入口统一为 `/bridgeforge`；`README.md` / `INSTALL.md` / `SKILL.md` 不再要求用户在 Codex 里记 `$bridgeforge`。Codex 侧改为叶子入口结构：完整 BridgeForge 仓库放在 `~/.agents/bridgeforge-home`，`~/.agents/skills/bridgeforge/SKILL.md` 只放极小 wrapper（源文件 `scripts/codex_bridgeforge_entry.SKILL.md`），再由 wrapper 读取完整根 `SKILL.md`。完整仓库不能直接放在 `~/.agents/skills/bridgeforge`，因为 Codex 会加载完整仓库里的子 skill，但不会把多 skill 仓库根显示成 `/bridgeforge` 命令。旧安装残留 `~/.codex/skills/bridgeforge` 也必须迁出技能扫描目录；否则会复现“Plan/Todo 等子 skill 可见、根 `/bridgeforge` 不可见”。根 `SKILL.md` 与实际入口 wrapper 均改成 UTF-8 无 BOM，避免 frontmatter loader 跳过。`templates/codex/skill_sync_check.py` 与 dogfood `.codex/` 提示语同步改为 `/bridgeforge`，`templates/codex/VERSION` 升至 `0.18.0`。

## [0.46.0] - 2026-07-07

### Added
- `[product][meta]` **Codex bridgeforge skill 入口修复**：根 `SKILL.md` 补 `name: bridgeforge` 并明确 Codex 调用为 `$bridgeforge`；Codex 用户级安装路径改为 `~/.agents/skills/bridgeforge`，避免继续按 Claude Code 的 `~/.claude/skills/bridgeforge` 或旧 `~/.codex/skills` 路径安装导致 Codex 看不到入口。同步更新 README / INSTALL。

### Fixed
- `[product][repo]` **Codex 通用 skill 规范补齐**：补齐 `archive-scan` / `escalate` / `focus` / `resume` / `snapshot` / `spinoff` 的 frontmatter `name:`，满足 Codex skill 至少包含 `name` + `description` 的识别要求。
- `[product]` **通用 skill 正文路径 Codex 化**：`git-sync` / `archive-scan` / `find-memory` / `find-doc` / `sync-docs` / `summary` / `harvest` / `todo` / `snapshot` / `spinoff` 等不再把脚本、memory、映射表、harvest inbox 写死到 `.claude/...`；Codex 项目改走 `.codex/...`，项目级 skill 改走 `.agents/skills/...`。
- `[product][repo]` **Codex skill 路径修正**：`templates/codex/AGENTS.md`、`rules/portability.md`、`skill_sync_check.py` 与 dogfood `.codex/` 副本统一使用 `~/.agents/skills/` 作为用户级 skill 货架，并把项目专属 skill 路径从 `.codex/skills/` 改为 `.agents/skills/`。`templates/codex/VERSION` 同步升至 `0.17.0`。
- `[product][repo]` **Codex `$skill` 入口补齐**：`templates/codex/AGENTS.md`、Codex hooks/settings/rules、memory 生成脚本与共享 `skills/**` 文档统一把 Codex 调用写成 `$skill`，共享 skill 保留 Claude `/skill` / Codex `$skill` 双入口；`clarify_reminder.py` 与 `context_warning.py` 同时豁免 `/` 和 `$` 开头的命令，避免 `$snapshot` / `$resume` 被保命 hook 自己拦住。
- `[product]` **skill frontmatter 规范化**：通用 skill 的历史 `user-invocable` 元数据统一改为 Codex/Claude 目录式 skill 约定的 `user_invocable`。
- `[product][repo]` **退役空 `.agents/` 清理 hook**：确认 `.agents/skills/` 是 Codex 官方 repo skill 路径，撤销“`.agents/` 应及时清除”的红线；删除 `legacy_agents_cleanup.py` 及其 `PostToolUse` / `SessionStart` 注册。当前项目根空 `.agents/` 不再由 BridgeForge 自动删除。

## [0.45.1] - 2026-07-06

### Fixed
- `[product][repo]` **Codex 空 `.agents/` 编辑后清理补洞**：确认 `.agents/` 的复发源是 Codex 文件编辑工具链（`apply_patch` 等）而非普通 shell / 外援 agent 启动；`templates/codex/settings.json` 与 dogfood `.codex/settings.json` 新增文件编辑后的 `PostToolUse` cleanup，复用 `legacy_agents_cleanup.py` 删除项目根普通空 `.agents/`。`templates/codex/VERSION` 同步升至 `0.16.1`。

## [0.45.0] - 2026-07-06

### Added
- `[product][repo]` **Codex 空 `.agents/` 工作区清洁 hook**：新增 `templates/codex/hooks/legacy_agents_cleanup.py` 并同步 dogfood 到 `.codex/hooks/`，SessionStart 时只删除项目根普通空 `.agents/`；非空、symlink、junction 或异常均静默 no-op。`templates/codex/VERSION` 同步升至 `0.16.0`。

## [0.44.0] - 2026-07-06

### Added
- `[repo]` **最小 harness 回归试验田**：新增 `tests/harness/run_downstream_fixture.py`，每次在 `.runtime/harness/downstream-codex/` 生成一次性 Codex fixture，覆盖 D6 规则闸（rule index / rule size exit 2）、D8 dogfood 镜像闸（缺文件 exit 2 + 纯下游 no-op）、关键 PostToolUse matcher 必含 `Edit|Write|MultiEdit`、根 `.githooks/pre-commit` 必须同时覆盖 Claude/Codex 两侧提交闸，并扫描 `skills/**/SKILL.md` 高置信本地引用死链；新增 `tests/harness/README.md` 说明运行方式。
- `[product]` **验证通过三件套**：`templates/claude/CLAUDE.md` / `templates/codex/AGENTS.md` 增加红线，凡交付中写「验证通过 / 测试通过 / 已验证」，必须同时列出实际命令或 test receipt 指纹、具体验证断言、覆盖路径 / 场景；缺任一项只能标「已运行但验证有效性未确认」或「未验证」。BridgeForge 自身根 `AGENTS.md` 同步补同款约束。

### Fixed
- `[repo]` **根 pre-commit Codex 侧裸奔**：`.githooks/pre-commit` 原只调用 `.claude/hooks/*` dogfood / rule 闸和 `.claude/scripts/memory_rebuild_index.py`，现改为 Claude + Codex 双侧执行；缺文件类 exit 2 继续硬拦，memory 索引重建循环覆盖 `.claude` / `.codex`。
- `[repo]` **Claude dogfood scripts 缺口**：补齐 `.claude/scripts/archive_scan.py` 与 `.claude/scripts/bridgeforge_switch.py`，避免本仓 Claude 侧 `/archive-scan` 或状态展示调用到模板承诺但自身未安装的脚本。
- `[product]` **harvest skill 旧模板路径死链**：`skills/harvest/SKILL.md` 仍引用拆分前的 `templates/CLAUDE.md` / `templates/rules/`，现改为 `templates/claude/CLAUDE.md`、`templates/codex/AGENTS.md`、`templates/<agent>/rules/`，避免反哺时把 agent 引到不存在的路径。
- `[product][meta]` **拆目录后的旧路径死链**：修正 `templates/claude/rules/portability.md` 的 dogfood 镜像路径为 `templates/claude/hooks ↔ .claude/hooks`，并把 Claude/Codex settings 注释里的 `templates/rules/meta_rule_design.md` 改为各自 agent 分支路径。
- `[product][repo]` **archive_scan 旧 Python 兼容**：`templates/<agent>/scripts/archive_scan.py` 与自身 `.claude/.codex` 副本补 `from __future__ import annotations`，避免默认 `python` 低于 3.10 时因 `int | None` 类型注解运行时求值直接崩溃。
- `[meta]` **同步 / 反哺 playbook 路径分支化**：`doc/3_design/sync-from-upstream-playbook.md` 与 `doc/3_design/reverse-sync-playbook.md` 的当前流程改为先选 `agent`，再读写 `templates/<agent>/hooks`、`templates/<agent>/scripts`、`templates/<agent>/settings.json`、`templates/<agent>/rules`，避免按拆分前路径操作失败。

## [0.43.0] - 2026-07-06

### Added
- `[product][repo]` **Codex 专业表达风格**：`templates/codex/AGENTS.md` 新增常驻段，要求 Codex 默认先给结论再给依据，减少空泛安抚和弱判断；新增"默认工作姿态"，明确执行目标时默认读上下文、判断风险、动手、验证并交付；新增"高价值场景输出结构"，要求代码审查先问题、排障先根因、架构判断先推荐结论。BridgeForge 自身根 `AGENTS.md` 同步写入同款规则；`templates/codex/VERSION` 同步升至 `0.14.0`。

## [0.42.0] - 2026-07-06

### Added
- `[product][repo]` **自改审计必须独立**：当审计对象包含本轮 agent 自己刚做的改动，且用户要求"审计 / 复核是否达成需求 / 找遗漏"时，必须启动独立 agent 做二次审计；普通解释、轻量自查、用户未要求审计时不强制。下游常驻规则写入 `templates/claude/CLAUDE.md` / `templates/codex/AGENTS.md`，BridgeForge 自身约束写入根 `CLAUDE.md` / `AGENTS.md`。

### Changed
- `[repo]` **补齐 Codex dogfood 配置层**：新增源头仓库自身 `.codex/`（hooks / scripts / memory / settings），settings hook 命令按 dev 仓库约定使用系统 `python`；根 `AGENTS.md` 中旧大小写写法统一为 `.codex`；移除项目根下无职责的空 `.agents/`。

## [0.41.0] - 2026-07-06

### Added
- `[product]` **引入 agent 分支模板目录**：现有 Claude 骨架整体迁入 `templates/claude/`，并复制出 `templates/codex/` 作为 Codex 骨架起点；Codex 入口文件改名为 `AGENTS.md`，后续按 `/bridgeforge switch <agent>` 方案继续清理 Claude 专属假设。
- `[product]` **新增骨架切换脚本**：`scripts/bridgeforge_switch.py` 随两套模板下发，支持 `claude` / `codex`、`--dry-run`、Git 工作区强保护、切换后验证；脚本只改工作区文件，不自动 stage/commit/push，并拒绝在 BridgeForge 源头仓库自己身上执行。

### Changed
- `[meta]` `SKILL.md` / `README.md` / `INSTALL.md` 的当前模板路径改指向 `templates/claude/`，避免拆目录后现有 Claude 初始化说明引用失效。

## [0.40.1] - 2026-07-06

### Fixed
- `[product]` **`show_state.py` 支持 `VERSION` 兜底版本源**：无 `pyproject.toml` / `setup.py` / `package.json` / `Cargo.toml` 的下游项目，现在会直接读取根目录 `VERSION` 文件显示版本号；已同步 dogfood 镜像 `.claude/hooks/show_state.py`。

## [0.40.0] - 2026-07-02

> **全仓库 harness 体检后的 P0 整批修复 + 2026-07-01 搁置欠账全部收口**。4 维并行审计（hook 可靠性 / token 重量 / agent 行为质量 / v0.39 落地+欠账核查），高影响 finding 逐条人工核验后动手。审计结论：v0.39.0 十二工单交付合格；本批集中修「静默失效」「每轮重复注入」「软闸」三类结构性问题。

### Fixed
- `[product]` **4 个 hook 输入通道静默失效（P0）**：`find_doc_reminder.py`/`memory_lint.py` 只读 legacy 环境变量 `CLAUDE_TOOL_NAME/_INPUT`、`rule_index_check.py`/`rule_size_check.py` 的 PostToolUse 软提醒路径同病——当前 Claude Code 仅走 stdin 时**挂着但永不触发**（此前该根因只修了 `requirements_check.py`，4 个结构同胞漏网；rule 两闸有 pre-commit 兜底、另两个 100% 死）。统一补 stdin-first + env fallback 双通道（与 requirements_check 同范式）。镜像已同步、哈希逐一验证一致。
- `[product]` **templates/settings.json PostToolUse matcher 漏 `MultiEdit`**：`Edit|Write` → `Edit|Write|MultiEdit`，与 `.claude/` 侧对齐——此前下游经 MultiEdit 改代码/memory/rule 时 memory_rebuild/memory_lint/rule 两闸/fallback_smell/requirements_check 全不触发，且 `mirror_drift_check` 只比对 `*.py` 不查 settings.json，无闸可拦此漂移。
- `[product]` **find-memory SKILL 幻影引用（P0 死链+幻觉源）**：引用 v0.36.0 已删除的 `memory_access_tracker.py` 与已废弃的「读取→升回热区」机制（索引实为无热度确定性函数，重建也早从 Stop 移至 PostToolUse+SessionStart）——三重过时一并改写为现行机制描述，防下游 agent 建立错误世界模型。
- `[product]` **collab SKILL 阈值错误引用**：「全局『同一 bug 2 次失败必停』红线」不存在——全局是 CLAUDE §8「前 3 次失败、第 4 次禁动手」（v0.39.0 已统一），改为正确引用，防下游把鬼打墙阈值误记成 2。
- `[product]` **git-sync SKILL 过时 Why（欠账清偿）**：「这俩文件由 Stop hook 每轮重建」双重过时（重建早移 PostToolUse+SessionStart；v0.38.0 起 pre-commit 亦重建并 `git add`）——改写为现行机制，动作本身不变。

### Changed
- `[product]` **6 个 skill 软闸→硬闸（闸硬度红线铺全）**：escalate Step4（等拍板）/ archive-scan Step2（批准归档）/ git-sync（diverged 分支决策）/ plan（确认后实施）/ spinoff Step1（确认派生）/ summary 3b·5（删除候选）全部升级为「⛔ 硬契约：AskUserQuestion 结束当前回合，用户未答前禁动」——此前该范式只落在 debate/collab 两个 skill，其余需拍板处全是描述性软措辞（memory `feedback-skill-gate-hardness` 实证拦不住 agent）。
- `[product]` **3 个信号 hook 输出裸化（每轮重复注入止血）**：clarify_reminder / focus_reminder / find_doc_reminder 此前每轮（find_doc 一轮可 ×N 次）把完整行为指令重发，与常驻层（templates/CLAUDE.md §9.5/§9.6、find-doc skill description）双付甚至三付——改为裸信号 + 动态字段 + 指针，完整契约靠常驻层查。典型 session 省千级 tokens。
- `[product]` **context_warning.py `WINDOW` 注释升级为显式陷阱警告**：默认保持 1_000_000（用户拍板），注明 200k 模型不下调则三级预警**永不触发且无任何报错**——装模板后第一个必核对的旋钮。
- `[product]` **modules.md 占位示例去双语言（解欠账 E-4）**：Step1 的 Python/Rust 并列示例合并为语言无关结构草图、Step2 同步泛化——省常驻行数，不再隐含「只支持两种语言」。
- `[product]` **rule_size_check.py 白名单注释补硬闸警示（解欠账 E-5）**：标注 v0.39.0 起该检查是 pre-commit 硬闸（exit 2），`CROSS_CUTTING_RULES` 白名单按「硬闸白名单」标准维护、增删前掂量误拦/漏拦后果。
- `[repo]` **CLAUDE.md 新增 §5「hook 信号速查」表**：镜像 hook 裸化后，自身仓库的信号响应契约落位（此前 [clarify]/[focus] 等契约只存在于 templates/CLAUDE.md，bridgeforge 自身无常驻契约——dogfood 配套补齐）。
- `[repo]` 7 个改动 hook（4 输入通道 + 2 裸化 + context_warning + rule_size 二改）全部同步镜像 `.claude/hooks/`，`Get-FileHash` 逐一验证两侧一致。

### 欠账收口（2026-07-01 精简会搁置项，全部清账）
- `[meta]` **E-1**（四问豁免机械改动）→ KEEP 收口：不豁免——任务深浅与改动分层正交，且 Q4 已有 mirror_drift 机检，开豁免口子会在漏镜像事故上开洞。**E-2**（workflow §4 收尾自查）→ KEEP 收口，语境无变化。**E-4 / E-5** → 已修（见上）。**行为变更1**（debugging §11 根因预测收紧）→ 判定已被 v0.39.0 debugging §3 verbalized-uncertainty 红线吸收（低置信假说禁包装成结论下手），不再单独改。**B-6**（「适用才镜像」替代提案）→ 不采纳收口：现行「也要挂上 + `[dogfood-exempt]` 豁免语法」已是机检硬机制，07-01 的纯自觉搁置语境不复存在。**git-sync 过时 Why** → 已修（见上）。
- `[meta]` **补记 v0.39.0 漏账**：f6788d3 实际还夹带 8 个 skill（git-sync/collab/summary/sync-doc/archive-scan/debate/escalate/resume）+ 2 个 rule（modules/anti_fabrication）的文本瘦身——均为 `[product]` 层 cosmetic 改动，当时 CHANGELOG 未记，本条补记，下游 sync 时一并覆盖。

## [0.39.1] - 2026-07-02

> 修复下游项目（ClaudeBridgeAssist）实测报告的 P0 假阳性，调查报告见 `doc/4_archive/调查报告_rule-index-check-HTML注释误判_2026-07-02.md`。

### Fixed
- `[product]` **`rule_index_check.py` HTML 注释误判死链（P0）**：`_detect()` 对 CLAUDE.md 全文正则扫描前未剔除 `<!-- ... -->` 注释块——§2 索引表下方的占位示例注释（如 `<!-- rules/api.md -->`）会被当成真实索引条目，命中不存在的文件后 0.39.0 新增的 pre-commit 硬拦直接 `exit 2`，且不会自愈（触发条件本身不变）。**影响面**：早期 bootstrap、CLAUDE.md 仍带"具体文件名占位示例"写法（当前模板已改用 `<topic>` 占位规避）的存量下游项目，升级到 0.39.0 后每次 commit 都会被卡住。修法：`read_text()` 后先剔除 HTML 注释块再做索引正则匹配。已同步镜像 `.claude/hooks/rule_index_check.py`（逐字一致）。
- `[product]` **修复上条补丁自身的级联误判边界漏洞（对抗测试实测坐实）**：初版补丁用非贪婪 `re.sub(r"<!--.*?-->", ...)`，若 CLAUDE.md 里存在**未闭合**的 `<!--`（人手误漏写 `-->`），非贪婪匹配会跨越到**后面一段不相关注释的收尾 `-->`**，把中间跨越的真实索引行一并当注释删掉，级联触发全新方向的误报（unlisted，漏索引 exit 2），且排查成本高（根因在远处一个漏闭合的注释，不易联想）。改用不跨越注释边界的模式 `re.sub(r"<!--(?:(?!<!--|-->).)*-->", ...)`：若首个 `<!--` 与其后最近的 `-->` 之间又出现了另一个 `<!--`，视为该注释未正确闭合、整体放弃匹配（退化为补丁前的"该注释不生效"，不新增回归），不会级联吞掉中间的真实内容。
- `[product]` **`rule_size_check.py` 同类误判（次级风险由本次对抗测试排查实证）**：`check_rule()` 统计版本号（`v\d+\.\d+\.\d+`）/日期（`20\d{2}-\d{2}-\d{2}`）出现次数时同样未剔除 HTML 注释块，若非白名单 rule 文件在注释里写了教学性质的版本号/日期占位示例（如解释"案例太多要挪 memory"时举例列出多个），会被计入"案例越界"信号误判超阈值——且 `pre_commit()` 同样直接 `exit 2` 硬拦（原调查报告 §3 误判为"不涉及 hard-block"，实测已更正）。修法：统计前先用同一套注释剔除逻辑处理一份副本，仅用于版本号/日期计数，不影响体积/行数/长 code 块等其余检查项。已同步镜像 `.claude/hooks/rule_size_check.py`。
- 三处修复均已用真实脚本执行验证：正常场景（回归修复）、真实死链/未索引护栏（防止补丁削弱检测能力）、真实仓库两侧镜像文件逐字节比对 + `mirror_drift_check.py` 均 exit 0 无 drift。

## [0.39.0] - 2026-07-02

> **Harness 九维方案整批落地**（12 工单 P0-1~P2-11，蓝图 `doc/3_design/harness-engineering-design.md`，施工序 `doc/3_design/harness-impl-plan.md`）。宪法原则：硬闸只给「机器一眼判死的事实」（近零误伤），软的留给用户判断。
> **dogfood 声明（§1 第 4 问）**：D6 规则闸在 bridgeforge 自身**恒 no-op**（无 `.claude/rules/` 目录）、D8 镜像闸的真实拦截也只发生在下游——两闸仍全量挂上自身 pre-commit，自门控 no-op 正是持续验证产品承诺。

### Added
- `[product]` **新增 pre-commit 镜像闸 `mirror_drift_check.py`（D8，解 E-6）**：dogfood 镜像漂移机检——`templates/hooks/*.py` 有而 `.claude/hooks/` 缺 → **exit 2 硬拦**（二值确定近零误伤）；正文差异（归一化 python 前缀后）→ **仅 stderr 软提示不拦**（合法差异不止前缀，逐字硬闸会误伤）。豁免走 CHANGELOG 顶部 `[dogfood-exempt: <hook> <因>]`（pre-commit 阶段 commit message 尚未生成，只能走 staged CHANGELOG）。下游无 `templates/hooks/` 自门控 no-op。
- `[product]` **新增测试收据 hook `test_receipt.py`（D1-M2，尽量版）**：PostToolUse(Bash) 匹配 pytest/cargo test/npm test/go test/tsc/make 时写一行收据（时间戳+命令指纹+退出状态）落 `.runtime/test_receipts/receipts.jsonl`，声称「测试通过」须指到命令签名匹配+本轮时间窗+exit==0 的收据（CLAUDE §2.5）。**尽量版说明**：实测 Claude Code 成功场景 tool_response 无退出码字段（成功=无声），故分级提取（显式字段→文本 "Exit code N"→无错误标记推断 0→unknown），收据带 `source` 字段自知硬度；同时每次存原始 payload 样本（保 5 份）供后续把提取逻辑改准。**边界诚实**：收据只证「跑过+退出状态」不证断言有效；命令硬卡死则 PostToolUse 不触发无收据（继承 C2 失明，已记账）。
- `[product]` **新增兜底坏味道 hook `fallback_smell_check.py`（D3-M1）**：PostToolUse(Edit|Write) 只抓**裸/宽异常吞掉**一类（裸 `except:`/`except Exception:` 后仅 pass、空 `catch{}`）——近零合法用途的高置信坏味道；合法默认值（`.get(k,d)`/`or []`/`unwrap_or`）、具体异常、诚实 `#兜底` 注释**均不命中**（防误伤/防罚诚实）。`[fallback-smell]` 软提醒 exit 0 非阻塞。
- `[product]` **新增空转弱提醒 hook `stall_warning.py`（D4-M4）**：UserPromptSubmit 多特征**合取**（≥2 轮高 output 零 tool_use + 续接式 nudge 驱动 + thinking 占比代理）才注入 `[stall]`，宁漏不烦。配 CLAUDE.md **§10.5 新节**写明定位：**弱事后代理提醒非实时刹车**（空转发生在上一 assistant 轮内，hook 只能下一轮触发）、对合法长思考轮无区分力、Opus 4.8 无硬开关不保证根治。兑现 antifabrication-framework §7 残余风险 2 的节流信号预留。

### Changed
- `[product]` **D6 规则闸升 pre-commit 硬拦（rule_size / rule_index，读法分治）**：`rule_size_check.py` 加 `--pre-commit` 分支**读 staged blob**（`git show :path`，单文件自洽、把"工作树脏改没 stage"误伤降到零）；`rule_index_check.py` 加 `--pre-commit` 分支**读工作树**（跨文件集合比对，纯 staged 反漏部分暂存死链，注释声明局限）。确定违规 → stderr 可执行修复信息 + exit 2；脚本自身异常一律 exit 0 放行（宁漏不误伤）；豁免走 CHANGELOG 顶部 `[skip-rule-size]`。F4：索引正则 `[a-z_]`→`[\w-]`（`gateway-v2.md` 不再恒判 unlisted）；F2：无 `.claude/rules/` 自门控干净 no-op。PostToolUse 软提醒版保留（同一检测函数双层复用）。
- `[product]` **`.githooks/pre-commit` 升三段闸**（两处逐字镜像）：① mirror 段**置最前**（缺文件 exit 2 先于任何 exit 0，防被末行吞）→ ② rule 闸段（size+index，exit 2 / try 兜底）→ ③ 既有 memory 索引段（永 exit 0 卫生闸）。
- `[product]` **templates/CLAUDE.md 文本红线批**：§9.5 加保守权重（真·新的/大而模糊 → 默认先问，与评估类收口分行不冲淡）；§9.6 增第五类「**方案替换**」+ **N7 大偏离必先说**红线（换方案/扩缩范围先一句话告知）+ **顺手改必告知**红线（非点名改动必主动声明，绝不静默夹带）；§10 软化（CRITICAL「立即拒绝」→「强烈建议 /snapshot、决定权交用户」，HIGH 同口径；软化的是拒不拒活，不是报不报用量）；§2.5 收据口诀升**明文红线**（交付/危险处结论必贴工具返回原文；**假验证澄清**：exit 0 ≠ 验证有效，须说清断言与路径）+ test_receipt 对账指针；§8 lvl1 加「rules-based 验证 > LLM-judge（只补充不裁决）」。
- `[product]` **`context_warning.py` instruction 软化（P0-3b）**：注入文案与 §10 同口径（CRITICAL/HIGH 改"建议+交用户"），判定逻辑与阈值一字未动——消除"文档说建议、hook 喊拒绝"的自相矛盾。
- `[product]` **`debugging.md`**：§6 T1 鬼打墙阈值 ≥2→**≥3**（**解 E-3**，计数唯一权威=CLAUDE §8；**T2 用户回报轴是独立信号，刻意不抬**）、T6 同步指回 §8；§3 补 verbalized-uncertainty（根因未确认须标假说置信度%，<50% 直说不确定）；§5 加量化自证闸（>N 文件/>M 行贴 `git diff --stat` 逐文件说明）+ 顺手改告知红线。
- `[product]` **`memory_rebuild_index.py --from-hook` 追加 `[memory-write]` 纯 ASCII 行（D5-M3）**：memory 写入当轮即可见（PostToolUse 注回 context），兑现「主动写+当场报」透明承诺。刻意不接 `allow_memory_write.py`（PreToolUse 只吐 permissionDecision 注不回）也不接 pre-commit 版（当轮已结束看不到）。
- `[product]` **`meta_rule_design.md` §5/§6.4/§8**：硬度描述同步（「只提醒不阻塞」→「PostToolUse 软提醒 + pre-commit 硬拦，`[skip-rule-size]` 可豁免」）。
- `[product]` **`portability.md` §5** 加镜像红线：templates/hooks ↔ .claude/hooks 必须**文件齐全**（正文差异仅软提示），缺失由 mirror_drift_check 硬拦，豁免须 `[dogfood-exempt]` + Why 指针。
- `[product]` **`config_health_check.py`** DELEGATED 表登记 `hooks-mirror-intact → mirror_drift_check.py (pre-commit)`（开机知晓不亲测，防双重刷屏）；**`githooks_path_check.py`** 提示文案泛化为「提交前闸（含 memory 索引 + dogfood 镜像）」。
- `[product]` **settings.json**（两侧）：注册 `fallback_smell_check`/`test_receipt`（PostToolUse）+ `stall_warning`（UserPromptSubmit）。**deny/ask 危险动作清单经 P0-5 查漏确认无缺项、零新增**——在此明示：该清单（`rm -rf`、`git reset --hard/clean`、`push --force/--delete`、`npm/cargo publish`、`twine upload`、`gh release create`、`docker push`、`Remove-Item` 等 deny + push/rebase/reset/checkout/merge 等 ask）是**产品层承诺**，下游继承的危险动作 PreToolUse 硬闸。
- `[repo]` **P0-1 dogfood 欠账清偿**：`.claude/hooks/` 补齐 4 个缺失镜像（`show_state.py`/`rule_index_check.py`/`memory_lint.py`/`find_doc_reminder.py`）+ 对齐 `clarify_reminder`/`context_warning`/`requirements_check` 正文漂移 + `.claude/settings.json` 补注册（系统 python 前缀）。自此 snapshot 开场提示（`[snapshot]`）在自身也生效。
- `[repo]` memory `ghost-wall-threshold-conflict` 标已收口（P0-4 解 E-3）。
- `[meta]` 新增 `doc/3_design/harness-engineering-design.md`（九维设计 v1，含对抗批评 11 项+verify 修正融入）+ `doc/3_design/harness-impl-plan.md`（12 工单施工序）+ `doc/4_archive/调查报告_AB对话_空转与幻觉_2026-07-01.md`（外援调查核实与纠偏记录）。
- `[meta]` D9（人机沟通）确认零产品改动：三条沟通偏好归用户级全局 CLAUDE.md（skill/advisory + user-global），不进 templates。

### 验证
- `[repo]` P1-6 下游模拟 dry-run：临时造 `.claude/rules/` + 超标 rule + 索引，实测 exit 2 真拦、`[skip-rule-size]` 真放行、脚本异常 exit 0（验后清理）。P1-7 启闸前现场重验零缺文件漂移（批评⑪紧前置守卫）。
- `[repo]` P2-11 自验：模拟成功 payload → `exit=0 source=inferred`；失败文本 → `exit=101 source=text`；非测试命令/词边界 near-miss → 静默 no-op；本会话热加载后真实 Bash 调用已落收据，真实 payload 样本确认 `tool_response={stdout,stderr,interrupted,isImage,noOutputExpected}` **无退出码字段**（尽量版分级提取的前提被实测坐实）。

`templates/VERSION` 0.9.0→0.10.0。

## [0.38.0] - 2026-06-30

### Added
- `[product]` **新增 git 原生提交闸 `.githooks/pre-commit`（根治"sync 完 `_stats.json` 又脏"）**：提交前确定性重建 memory 衍生索引（`_stats.json` / `MEMORY.md` / `MEMORY_COLD.md`）并 `git add` 纳入本次提交，**杜绝"花名册欠账"溜过任意提交路径**（git-sync / 手动 `git commit` / IDE 提交全拦得住）。脚本 `#!/bin/sh` + python 自动探测（下游优先 `.venv`、自身回退系统 python）→ **两层逐字一致**，比 `.venv`-vs-系统硬编码更干净地满足 dogfood。卫生闸非质量闸：任何异常 `exit 0` 不阻断提交。
  - `[product]` **新增 SessionStart 自愈 hook `templates/hooks/githooks_path_check.py`**：`core.hooksPath` 是 local config、clone 不带、每机要单独设，散文 README 拦不住"忘了设"。本 hook 每次开机检查——有 `.githooks/pre-commit` 而 `core.hooksPath` 未指向它就自动 `git config --local core.hooksPath .githooks`，让"clone 即生效"。仿 `memory_junction_check` / `enforce_no_effortlevel` 自愈模式；自门控：无闸文件 / 已设好 → 静默 no-op。已注册进 `templates/settings.json` SessionStart。
  - `[product]` **新增 `.gitattributes`**：强制 `.githooks/**` 以 LF 存储+checkout。**Why**：git 原生 hook 由 sh 执行，CRLF 会让 shebang 变 `/bin/sh\r` 直接报错失效（Windows autocrlf 高发坑）。

### 根因 / 决策
- **病灶**：v0.37.0 那次提交漏带 `_stats.json` 的两条 `created_at` 登记（花名册欠账）→ 该次 commit 一切看似干净，但下次开机 `memory_rebuild_index.py`（SessionStart 兜底）点名时补登欠账 → 工作区凭空变脏。**根因不是 git-sync，是"提交前重建"只挂在 git-sync skill 第3步这道软步骤上，手动/IDE 提交能绕过。**
- **力度选硬闸门**（用户拍板）：把"提交前重建"从 skill 软步骤升级为 git 原生 pre-commit，对**所有**提交路径生效，不依赖记得用 /git-sync。git-sync skill 第3步**保留**（事实上的双管齐下、过渡期兜底，无害）。
- `[repo]` 已即时对本 dev 仓库执行 `git config --local core.hooksPath .githooks`，闸已生效；端到端 dogfood 验证：`sh .githooks/pre-commit` 自动重建并 stage 了 v0.37 遗留的 `_stats.json` 欠账。
- **dogfood 镜像（CLAUDE.md §1 第4问）已吃**：`.githooks/pre-commit` 与 `.claude/hooks/githooks_path_check.py` 同步装进自身 `.claude/`，自身 SessionStart 已注册（用系统 python）。

`templates/VERSION` 0.8.0→0.9.0。

## [0.37.0] - 2026-06-30

### Added
- `[product]` **新增常驻红线 `templates/rules/anti_fabrication.md`（防 AI 幻觉资源 R1–R5）**：源自 CausisRiskSuite 一次「幻觉文件名 → 工具空转 → 纯文字嫁祸」真实事故，经两轮跨项目对抗式 debate 反哺。R1 用前必验存在 / R2 验不到如实说缺啥并停下 / R3 禁编造资源来源 / R4 禁把失败甩锅给用户·工具·编辑器没做过的事 / R5 先认再改。**始终加载**（幻觉不挑 path → 无 frontmatter 触发器、常驻；口诀写在 rule 开头每轮在场）。新增「始终加载」rule 已对齐 meta_rule §4.1。
  - `[product]` CLAUDE.md §2 规则索引登记一行（`rule_index_check` 要求）。**未在 CLAUDE.md 正文新增小节**——该文件已 274 行、超 meta_rule ≤200 红线，改由「始终加载 rule」承载常驻，不加剧超标（CLAUDE.md 瘦身是既有债，另案处理）。
- `[meta]` **新增 `doc/3_design/antifabrication-framework.md`**：四层纵深框架（L1 诱因 / L2 认知 / L3 行为 / L4 IO）+ 通用壳 vs 项目填充切分判据 + C1 deny / C2 超时哨兵 / Stop 甩锅自检三个 hook 的完整设计与「为什么都不进产品层」决策留痕。
- `[meta]` 新增 `doc/9_reference/examples/antifab-deny-hook.py`：C1 四-gate deny 参考脚本（宿主无关纯函数 + 3 个项目配置占位 + 空配置降级），**非出厂 hook、不注册、不自动运行**，下游撞痛点自取。

### 决策（两轮 debate 定案，详见 `doc/handoff_2026-06-30_antifabrication-playbook*.md`）
- **三个 hook（C1/C2/Stop）一律不进 `templates/hooks/`**：C1 误伤是硬停 + 价值零件 `REAL_SOURCE_HINT` 在 templates 恒空 + dogfood 先伤自己；C2 对真·硬卡死失明（PostToolUse 不触发）+ 软超时与 C3 重叠 + 阈值误刷噪声；Stop 需每回合 LLM judge 太贵。→ 产品强制层只进零误伤的 C3 红线，hook 设计降级 docs。
- **据此本次不新增任何 hook、不动 `settings.json`、不触发 dogfood 镜像**（CLAUDE.md §1 第 4 问不触发）。
- 残余风险诚实标注：纯文字嫁祸（L3）是 0 工具调用，任何 hook 都看不见，全靠 C3 常驻 + R5 反激励压低概率，无事后补救。

### Changed
- `[product]` **templates/CLAUDE.md 瘦身 275 → 193 行**，回到 meta_rule §5 的 ≤200 行红线内。**坚守 redline-placement**：所有 always-on 行为红线（§2.5 工具选择 / §8 鬼打墙 / §9 主观体验问 / §9.5 clarify / §9.6 focus / §10 ctx-budget / §11 文档管理）的「禁止 / 必须」条款逐条保留、语义不动（含 §8 鬼打墙阈值不碰），只压缩解释性长句；砍的是占位注释、§6 与 `portability.md` 重复的可移植性陷阱详情、§5 派生索引实现细节（均非红线）。顺带修掉 §2 注释里 `rules/api.md` 示例触发 `rule_index_check` 假死链接的老毛病（改 `rules/<topic>.md`）。

`templates/VERSION` 0.7.0→0.8.0（本次瘦身并入同版，未再 bump）。

## [0.36.0] - 2026-06-28

### Added
- `[product]` **新增 SessionStart 开机配置体检 hook `config_health_check.py`**（只读、纯 ASCII、全绿静默）。背景：harness「两大 bug 复发」调查（中文乱码 / 工具回传抽风致跑偏）发现 v0.28.1 的 PYTHONUTF8 env 修复从用户 `~/.claude/settings.json` 悄悄丢失，而 warn-only 的 utf8-guard 喊了却没人接 → 需要一个把骨架必要配置「每次开机照单体检」的统一入口。
  - `[product]` **定位「体检仪」：只报告、不自动修**——照清单核对，不达标只打一行纯 ASCII 报告 + 修复提示，修不修由用户决定。理由：本 hook 复印进所有下游、每机每次开机跑，一个会自动改配置的 hook = 在别人机器上自作主张埋雷（沿用 2026-06-25 encoding-fix-scope debate 决策）。输出纯 ASCII 是硬约束：万一缺的恰是 PYTHONUTF8，用中文报警自己会糊成乱码（正是它要查的病）。
  - `[product]` **utf8 承重柱检查归位**：原 `_utf8_mode_guard()`（查 `sys.flags.utf8_mode` 事实值）从 `memory_junction_check.py` 的「顺带搭车」中抽出、移入本 hook，消除职责混挂；告警前缀 `[utf8-guard]` → `[health-check]`。
  - `[product]` 初版 ACTIVE_CHECKS 两项：① **PYTHONUTF8**（UTF-8 Mode 真生效没，GBK Windows 乱码承重柱）；② **user/project settings.json 是否合法 JSON**（坏掉会静默架空 hooks/permissions）。其余必要配置（memory junction 自愈 / 项目级 effortLevel 剔除 / 用户级 skill 同步）已有专职 hook 兜，登记进文件内 `DELEGATED` 备查、**不重复测**（避免双重刷屏 / 时序竞争）。`ACTIVE_CHECKS + DELEGATED` 即「骨架要求哪些配置 + 谁来保证」的**单一事实源**，新增必要配置只改这一处。
  - `[repo]` dogfood 镜像同步进自身 `.claude/`（脚本逐字一致，hook 命令用系统 `python`）；自身 `memory_junction_check.py` 同步移除 utf8 guard。注册为两边 settings.json 的 SessionStart **首个** hook。`templates/VERSION` 0.6.0→0.7.0。

## [0.35.0] - 2026-06-27

### Changed
- `[product]` **debate / collab 重构为渐进对齐六步流程 + 四项护栏（A/E/G/D）**，并经 L1 静态审计 + 独立 agent 复审后修补闸硬度。
  - **六步流程**（两者统一）：`闸① 引导发问 → 闸② 复述确认 → 研读(可追问) → [辩论/拆分大纲(闸③)] → 执行 → 收尾`；每道闸改为「⛔ 硬契约」格式，明确必须以 **AskUserQuestion 调用结束回合**、用户未回复禁止任何后续动作，防止三道闸被一口气连跑。
  - **A**（debate）：轮次上下文机制改为 SendMessage 续接同一 A/B agent（而非每轮新起），补了 id 取法（spawn 返回值）→ 存 MD 头部 → 续接失败降级路径。
  - **E**（collab）：子任务失败重试上限共 2 次即停（比全局「2 次失败必停」红线更严）。
  - **G**（两者）：轻量出口给粗判据（≤2 文件），collab 在 Step3 研读后补出口检查点。
  - **D**（collab）：整合后独立 review agent 的三项输入（目标/接口约定/文件清单）明文定义，硬性要求独立 Read 实际代码/跑 diff，不得只复核主 agent 文字结论。
  - debate 另修：collab 建议转向、agentId 字段硬编码改为描述性措辞（harness 演化安全）。

## [0.34.0] - 2026-06-27

### Changed
- `[product]` **Memory 索引系统：废弃艾宾浩斯热度评分，改为确定性事件驱动**（templates/VERSION 0.5.0→0.6.0）。根因：热度分 `exp(-days/S)` 含 `today` 变量 → MEMORY.md 是时间的函数 → 没人改 memory 也每天自发变脏，与用户硬需求「git-sync 后工作区干净、多机不莫名冲突」**数学上不兼容**；辅以实测 `_stats.json` 长期仅 1 条记录、17 条全进 Top-40 = 伪热度、属过早优化。双 agent 两轮辩论定案，见 [doc/4_archive/debates_2026-06-27_memory-untrack.md](doc/4_archive/debates_2026-06-27_memory-untrack.md)。决定性技术事实：git 只比对内容、不看 mtime，故脏的唯一来源是「内容自发变化」。
  - `[product]` MEMORY.md / MEMORY_COLD.md 改由 `memory_rebuild_index.py` 按「memory 文件集 + created_at + pinned」**确定性生成**（无访问热度、无日期戳）→ 不碰 memory 时逐字不变、工作区不自发变脏；多机同规则同输入算出一致结果、不冲突。
  - `[product]` 排序：pinned 置顶 + created_at 倒序（新增在前），主索引满 `ACTIVE_N=40` **自动滚入冷区** —— 冷热维护全自动、不需人工决定，只在真增删 memory 时变（本就该提交）。
  - `[product]` 触发时机从 Stop 链路移到 **PostToolUse(Write/Edit memory，`--from-hook` 过滤防自触发) + SessionStart 兜底**；memory 写入当下即同步索引 → sync 后对话结束不再弄脏。
  - `[product]` **删除**：`memory_access_tracker.py`（访问追踪 hook）、`memory_bootstrap_cold.py`（衰减冷启动工具）、`_stats.json` 的 `session_dates`、MEMORY_COLD.md 日期戳。
  - `[repo]` dogfood 镜像同步进自身 `.claude/`（脚本逐字一致，hook 命令用系统 `python`）；删自身 `memory_access_tracker.py` + 简化 `_stats.json`；junction 那条 memory 的 description 去 YAML 引号转义（修提取半截）。
  - `[meta]` 重写 [doc/3_design/memory-scoring-design.md](doc/3_design/memory-scoring-design.md) 为新确定性设计；`templates/CLAUDE.md` §5「热区」措辞改「主索引」+ 补确定性说明。

## [0.33.0] - 2026-06-26

### Changed
- `[product]` **`templates/CLAUDE.md` 三处手填占位（§1 架构红线 / §3 快速命令 / §7 项目结构）从"一句话提示"升级为"带分类骨架 + 多语言示例的填写引导"**。原占位只有一句"填好后删此注释"，新建项目时下游(尤其架构红线)常对着空白发懵、被晾着不填。现在：① §1 给"数据流方向 / 容量上限 / 时序约束"三类各一行填空 + 例句，并提示"不确定就先写你最怕 Claude 踩的那条"；② §3 给"构建/运行/测试/检查"四行命令表 + 跨语言示例(cargo｜npm｜python)；③ §7 给"`ls` 看顶层 → 逐目录补一句职责"的格式 + 多目录示例。引导仍包在 HTML 注释里，填完即删，不污染长期 context。
  - 不动 SKILL.md 逻辑 / 不加 hook：纯模板文本增强，下游 sync 后下次 init 即生效。背景见本轮对话（用户实跑 `/bridgeforge` 时反馈"这三处对新手不明朗"）。

## [0.32.1] - 2026-06-26

### Fixed
- `[product]` **git-sync 根治"sync 完 memory 又被改脏、被迫再 sync 一次"**。根因：`MEMORY.md` 热区 / `MEMORY_COLD.md` 是由 Stop hook 在**每轮回答结束后**自动重建的衍生产物（数据源 `_stats.json` 在会话中持续累积访问日期，但重建有 5min 节流）；git-sync 提交的往往是"上一次重建的旧产物"，提交**之后** Stop hook 再重建一次 → 工作区被新产物顶脏 → 用户只能再 sync 一次（机器人永远等你转身走才动手，成果永远赶不上那张照片）。
  - 修法（"先重抄、再拍照"）：`skills/git-sync/SKILL.md` 在 `git add` **之前**新增一步——若存在 `.claude/scripts/memory_rebuild_index.py` 则先跑它重建索引，使提交进去的就是最新态；提交后 Stop hook 同日、同 `_stats.json` 再重建产出字节一致 → 工作区干净。脚本不存在则静默跳过（非 bridgeforge 系下游无此机制，不报错）。
  - 已镜像进用户级副本 `~/.claude/skills/git-sync/SKILL.md`（实体副本非 junction，`/git-sync` 实际跑它，故当场同步使修复立即生效）。

## [0.32.0] - 2026-06-26

### Added
- `[product][meta]` **反漂移 / 反工具污染红线补强（"评估仓库能否公开"会话跑偏调查的落地）**——一次评估问被做成全量脱敏执行（实则全程 dry-run、一字未落盘）+ 工具"传结果线"概率性抽风（重影 / 命中 0 假空 / 幻影文件名 `clouddev` / 含大段中文的 `AskUserQuestion` 入参转义炸成 `__unparsedToolInput`）的复盘后，往 `templates/CLAUDE.md` 补 4 条软约束红线。**经多 agent 结构化辩论裁定：产品层 hook 加固性价比为负**（招牌污染标记一个对 `AskUserQuestion` call 隐形、一个在本 repo 高误报、一个时序慢一拍，正中 v0.28.2 focus 重武装"噪声诱导跑偏"覆辙），故**零新 hook、零 settings 改动**，只补软约束文本。
  - `[product]` **`templates/CLAUDE.md §2.5`**：① 禁止自拼 `for`+管道 / 多命令 `;` 串做大检索 / 大输出（一律受控 `Grep`/`Glob` 单命令）——这是传话线抽风的首要触发器；② **红线·脏数据上不拍板**——返回现重影 / 命中 0 与预期矛盾 / 不认识文件名 / `__unparsedToolInput` 时禁止直接下结论或改盘，先 `wc -c`/`git status`/受控 `Grep` 二次验真（口诀"dry-run 报的 N 处 ≠ 已改 N 处"——调查中母对话正因误信 dry-run 数字而把"已改 81 处"传错）。
  - `[product]` **`templates/CLAUDE.md §9.5`**：① 新增第三条红线——评估 / 咨询 / 可行性类问（"能不能 / 有没有 / 该不该"只要结论的诊断问）答完即收口，**禁止**主动把建议包装成 `AskUserQuestion` 执行菜单（要不要执行由用户下一条 prompt 决定）；同时收窄原第一分支为"已表达执行意图、但范围模糊"的需求——堵住本次跑偏的真门（评估被悄悄递成执行菜单、用户顺手点选）；② `AskUserQuestion` 选项 / 入参必须短、纯文本、避免大段中文（长中文→`\u` 长串是 `__unparsedToolInput` 转义炸的直接诱因）。
  - `[meta]` **`doc/3_design/design-rationale.md §7`**：记一条 focus 对"点击背书的 scope 升级"结构性盲区的"按设计不修"指针（focus 是 `UserPromptSubmit` hook 抓不到"点击选项"那一跳、且重武装重蹈 v0.28.2 覆辙），改由 medium baseline + §9.5 红线 + `/focus` 被动入口三层兜底——作为后人不再重提此议的指针。
  - 背景：病根（Opus 4.8 答完不收口 / 思考空转）不在本轮范围，已由 `[0.31.0]` effort 治理（`medium` baseline）接管；本轮只补 medium 够不着的"工具传话抽风"与"clarify 把评估推成执行"两条具体路径。调查 + 辩论存档见 `.runtime/spinoff/live-offtrack-FINDINGS.md`。

## [0.31.0] - 2026-06-26

### Changed
- `[product][repo]` **effort 治理反转：项目层不再钉 `effortLevel`，改由用户级全局统一管 + 会话级临时提升 + SessionEnd 自动还原**。跨下游 transcript 法医调研确认"token 空转无回复"主因 = Opus 4.8 高 effort 下"拿到信息不收口"（每拿到一点工具结果 / 一句琐碎 prompt 就思考到 64k 输出上限被 `max_tokens` 截断、全程无字；触发分布：普通工具结果 61% / 琐碎 prompt 10% / 报错仅 ~6%）；而项目级 `effortLevel`（合并优先级 Project > User）会把"顺手的 `/config` slider / `/effort`"顶掉 → 用户"调了不生效、被锁在 high 难降"。
  - `[product]` **`templates/settings.json`**：删除 `effortLevel: high`（不再随骨架下沉）。
  - `[product]` **新 hook `enforce_no_effortlevel.py`（SessionStart）**：自愈式强制从项目 `.claude/settings.json` 剔除 effortLevel（原子删 + `.bak`，无则静默 no-op）——拦下游 sync/clone/手加"流入"，否则整套全局机制被架空。**机检 hook 替代散文 rule（本骨架特征）**；已 dogfood 镜像进 `.claude/hooks/` + 注册。
  - `[product]` **`templates/rules/portability.md §1`**：删除旧"项目级**应当**写 effortLevel"红线，改为一行反向例外 + 指向 enforce hook（不再用散文约束）；§3 表述同步更新。
  - `[repo]` **dogfood**：本仓库 `.claude/settings.json` 同步删除 effortLevel（与瘦后模板一致）。
  - **用户级（不下沉，仅本机）**：`~/.claude/settings.json` baseline 设 `medium` + 新增 `SessionEnd` hook `reset_effort.py`——关对话把 effortLevel 原子还原回 medium（json 读改写 + temp+os.replace + `.bak`），使"临时 `/effort high` 顶一格、用完自动还原"成立。背景：平台无内建 effort 自动还原，且普通 `/effort` 落盘是已知 bug #53331（唯一会话级是 `ultracode`=xhigh+workflows）。**此 hook 为个人全局，刻意不进 `templates/`**（否则 N 个下游抢改同一全局文件）。
  - **下游迁移**：sync 后各自删除项目级 `.claude/settings.json` 的 effortLevel，回落用户级全局（用户逐一在下游侧确认）。
  - memory：新增 `effort-config-layering`（配置覆盖关系 + 反转决策全图）。

## [0.30.0] - 2026-06-25

### Changed
- `[product]` **产品层第一类瘦身（无争议纯外置/压缩，护栏零丢失）**——目标：让下游每轮常驻 context 的文件变瘦。手法限定外置/去重/压缩三种，不动任何"必须/禁止"红线效力（已逐条 grep 当前内容验证保留）。
  - **`templates/CLAUDE.md` 325 → 259**：§9.5/§9.6/§10 三个反漂移 hook 信号的「机制分工表/配置/调参/豁免论述」等低频细节外置到新 rule；§2.5 工具、§5 junction、§9 场景示例就地压缩。**可执行红线全部留在正文**（漂移分类表【前置/附加/无关/正当深入】、四级信号行为表 + CRITICAL 红线、"绝不硬删可能含数据的目录"等）。§8 鬼打墙、§11 文档分层**刻意未动**（留给第二类 debate：跨文件红线该收敛到常驻层还是触发层）。
  - **新增 `templates/rules/anti_drift_hooks.md`（64 行）**：承接上述外置的 hook 机制/配置细节，`paths:` 触发 `.claude/hooks/**` + `.claude/settings.json`（编辑 hook/settings 时才加载）；CLAUDE.md §2 规则索引表已登记。
  - **`skills/find-doc/SKILL.md` 170 → 97**（高频自动调用 skill，注入成本最高）：Step 3 输出模板 + Step 4 映射 SOP 外置到 `references/{output-format,map-reminder-sop}.md`（仿 summary/deep-steps 范本，命中时才 Read）；Step 4 三条禁止护栏随外置文件原样搬运并标注"不可丢"。repo 源与 `~/.claude/skills/find-doc/` 部署副本逐字一致（dogfood）。
  - **`templates/rules/` 三件就地压缩**：`workflow.md` 243→213（§9 版本号 SemVer 通识教程 + commit 举例压缩，保留 bump 红线 + §9.7 禁止 + §9.8 hook 兜底）；`portability.md` 244→192（§4 三语言包安装"正确❌错误✅"对照大块压成各一行最小命令，红线全留）；`meta_rule_design.md` 227→206（§3 的 >20 行教学示例压成 ≤10 行骨架——消除"自打脸"：正撞它自己 §7「>20 行示例搬 doc」红线；§5 量化阈值等地基判据一字未动）。
  - **背景**：本轮溯源发现"每次敲长 skill/常驻长文档把 context 顶过 auto-compact 阈值"是高频痛点的帮凶（见 `[0.29.2]` summary 瘦身）。第二类「跨文件红线去重」因涉及"红线放常驻层还是触发层"的护栏覆盖权衡，单独走 debate（见下条）。
- `[product]` **第二类跨文件红线去重——doc 分层组落地（debate 驱动，鬼打墙组暂缓）**。两轮 debate（`doc/4_archive/debates_2026-06-25_redline-placement.md`）的核心结论：三个诊断 agent 报的"红线重复"实为**骨架（粗粒度红线）+ 细节（场景操作）的分工**，meta_rule §4.3 禁的是「逐字复制正文→漂移」而非分工式共存。切分判据：**「这条约束在不触发该 rule 的轮次也可能被违反吗？是→红线骨架常驻 CLAUDE.md / 否→场景细节沉触发层」**，红线断言一律不降为纯 pointer。
  - **doc 分层组**：`CLAUDE.md §11` 259→251——保留红线骨架（六层目录树 + 5 条禁止/强制 + 立场句），删「为什么是红线」3 段论述（Why 正文改向触发层）。`workflow.md §5.5` 213→210——删与 §11 逐字重叠的「强制项表」正文（消除双份漂移），改承接 Why 正文 + 操作细节，顶部加"红线条文见 §11"指针。常驻层留断言、触发层留 Why+操作，无逐字重叠。
  - **鬼打墙组暂缓**：debate 暴露 `CLAUDE.md §8`(连续 3 次/第 4 次硬停) 与 `debugging.md §6 T1`(≥2 次升级) **阈值冲突**。统一阈值=改变 agent 行为，属行为变更，**不混进"只省体积不改效力"的瘦身**；用户选"不修改"。该组整组去重（删近义句+加 pointer）与阈值统一打包待单独决策，记入 memory `ghost-wall-threshold-conflict`。
  - 注：CLAUDE.md 当前 251 行仍超 `meta_rule §5` 的 ≤200 软红线，但剩余超额主要在 §8 鬼打墙（暂缓组），且 debate 判定"宁可超 200 也不误伤红线骨架"——降回 200 待鬼打墙组决策时一并完成。

## [0.29.2] - 2026-06-25

### Changed
- `[product]` **`/summary` skill 瘦身：主模板 135 → 55 行（注入 context 省 59%）**。把两块**低频条件触发**且最长的步骤——步骤 3b（rule 写入后 memory 对账）+ 步骤 5（TODO 清理完整流程）——外置到新文件 `skills/summary/references/deep-steps.md`，主模板各步只留**触发条件 + 一句话要点 + "命中时先 Read 附属节"**。高频步骤（2/6/7）完整保留主模板。背景：每次敲 `/summary` 都把整套七步长文本注入 context，是把占用顶过 auto-compact 阈值、导致"summary 真正执行前就被压缩、丢原始细节"的帮凶之一（溯源见本轮对话：最大膨胀 +31 行来自 v0.24.0 加的"防 memory 膨胀"对账流程——反膨胀规则自己成了膨胀源）。
  - **安全 SOP 不丢**：主模板明确指示触发该步前先 Read 附属节，详细约束（"删 memory = 4 处同步"误删安全网等）原样保留在 `references/deep-steps.md`。
  - **外置安全性已验证**：`skill_sync_check.py` 用 `os.walk` 递归整个 skill 目录做内容哈希（非只看 `SKILL.md`），故附属文件会被同步机制一并搬运/比对到下游与 `~/.claude/`。
  - **dogfood**：repo 源 `skills/summary/` 与部署副本 `~/.claude/skills/summary/` 两份（SKILL.md + references/deep-steps.md）逐字一致，`diff` 已验证。

## [0.29.1] - 2026-06-25

### Added
- `[product]` **`memory_junction_check.py` 加 UTF-8 Mode 承重柱自检 `_utf8_mode_guard()`**（`templates/hooks/` + 自身 `.claude/hooks/` 双份 dogfood）— SessionStart 时查 `sys.flags.utf8_mode`（**事实**，不被文件顶部 `stdout.reconfigure` 掩盖），仅 OFF 时打**一行纯 ASCII** 告警提示补 `env.PYTHONUTF8=1`，稳态静默。守的是唯一承重柱（PYTHONUTF8 是否生效），**不**巡逻与之功能重叠的 per-hook `reconfigure`。背景：中文 hook 输出在 GBK Windows 上糊成 U+FFFD 注入 context、曾高频致 agent 跑偏（8.5 万字符 / 横跨所有下游；根因 + 调查 + 反过度加固决策见 memory `utf8-garble-rootcause` + `doc/4_archive/debates_2026-06-25_encoding-fix-scope.md`）。

### Changed
- `[product]` **`templates/CLAUDE.md` §6 换机 checklist 加一行可选 git UTF-8 配置**（`core.quotepath=false` + `i18n.logOutputEncoding/commitEncoding=utf-8`）— 中文 Windows 下避免 git 中文文件名 / log 显示乱码；`.git/config` 不随 clone 走，换机需重跑。本仓库已 `--local` 应用。

> **刻意未做（经两轮 debate 砍掉镀金项）**：未新增独立守卫 hook、未加 portability rule 红线。因 PYTHONUTF8（v0.28.1 已落）是 env 层**透明**兜底，新 hook 作者无需记忆任何编码约束 → rule 红线无可执行内容；为 0 复发问题动产品层会把安慰剂式加固复印进所有下游（幸存者偏差陷阱）。真病已治本，本版只补"承重柱自检 + 记账"。

## [0.29.0] - 2026-06-25

### Changed
- `[product][repo][meta]` **项目 / skill 更名：`setup_agent` → `bridgeforge`**：
  - **更名说明**：自本版（v0.29.0）起，本骨架库 / skill 由 `setup_agent` 更名为 `bridgeforge`（`bridge` = 作者署名，亦取"跨接"之意——把一套上游骨架跨接到每个下游项目；`forge` = 锻造工厂，对应本仓库"协作骨架工厂"的自定位）。**历史 CHANGELOG / `.claude/memory/` 等流水账保留旧名 `setup_agent` 不改写**——本注脚是唯一的更名锚点。
  - **改了什么**：活文档 + 活代码共 252 处 `setup_agent` 字样替换为 `bridgeforge`，覆盖 README / INSTALL / SKILL.md / CLAUDE.md / doc/ 活 playbook / `skills/*/SKILL.md` / `templates/`（含 `templates/hooks/skill_sync_check.py` 的 junction 名硬编码 `~/.claude/skills/bridgeforge/` + SKILL.md 里版本戳文件名 `.bridgeforge_version`）/ 自身 `.claude/hooks/`。
  - **接口契约变更（下游必读）**：skill 名 `/setup_agent` → `/bridgeforge`，junction 名 `~/.claude/skills/setup_agent` → `~/.claude/skills/bridgeforge`，版本戳 `.claude/.setup_agent_version` → `.claude/.bridgeforge_version`。**下游每个项目需重建 junction + 改调用习惯 + 改版本戳文件名**（正向同步红线，属 `[product]`）。
  - **故意未改**：① `memory_junction_check.py` 的两处 `setup_agent` 是讲解哈希下划线 bug 的教学例子（`bridgeforge` 同样无下划线，改了会让"本仓库正中此坑"的注释自相矛盾）→ 保留；② 历史流水账（本文件旧条目 / `.claude/memory/*` / dated docs）按"保留旧名 + 本注脚"决策不改写。
  - **大小写约定（刻意，非不一致）**：人面向用 PascalCase（GitHub repo `BridgeForge` + 本机目录 `D:\Quant\BridgeForge`），机器面向用小写（skill 命令 `/bridgeforge`、junction `~/.claude/skills/bridgeforge`、版本戳 `.bridgeforge_version`、hook 硬编码）。同"仓库 VSCode → 命令 code"惯例。文档里 clone URL / dev-dir 路径示例用 PascalCase，其余小写。
  - **未在本仓库内完成、需手动收尾**：GitHub repo 改名为 `BridgeForge` + `git remote set-url`、本机目录 `D:\Quant\setup_agent` → `D:\Quant\BridgeForge`、memory 系统路径哈希迁移（`d--Quant-setup-agent` → 新哈希，memory 数据 junction 在 repo 内随目录走、hook 下次 session 自愈）、本机 + 下游 junction 重建。

---

## [0.28.2] - 2026-06-25

### Fixed
- `[product]` **`templates/hooks/focus_reminder.py`(+ setup_agent 自用副本)防漂移 `[focus]` 措辞中性化 —— 治"反漂移机制自己变漂移源"**：
  - 原措辞「本会话原始任务:「X」。这轮是否仍在推进它? … 别闷头做 … 前置阻塞→/spinoff …」是**审问 + 催办**语气,默认假设"用户漂了",诱导模型把当前正当的新任务误判为漂移 → 跑去谈旧任务 / 大谈该不该 `/spinoff` 交接 → **答非所问**
  - 根因:hook 把"会话第一条实质 prompt"死锁为唯一 anchor,但真实会话里做完一件事后自然转入新任务是常态;陈旧 anchor + 催办措辞凑一起,在 `FOCUS_MIN_TURN` 后周期性把模型带跑
  - 改为**中性措辞**:显式声明"用户转入新任务是【正常的】,默认忽略本提示",仅当模型察觉自己确实在【不知不觉】偏离一个用户没喊停的未完成任务时才按 §9.6 分类响应。把默认姿态从"纠偏"翻成"忽略"
  - 单文件 `print` 块改动,零连锁(不碰 `/focus`、`/spinoff` skill、不改触发逻辑 / 存储)。下游 StratusAgent 已实测复现 + 修复后 5 项验证通过
- `[product][meta]` **全局统一 hook/script 的 UTF-8 兜底 `except` 写法 —— 消除冗余 + 修正 v0.27.0 回归**：
  - 27 个 `.py`(templates 16 + 自用 `.claude` 11) 顶部 UTF-8 兜底块里的 `except (AttributeError, Exception):` 统一改为 `except Exception:` —— `Exception` 本就是 `AttributeError` 父类，并列纯冗余，**行为完全等价**
  - 同步修正 `doc/repositioning-from-StratusAgent-2026-06-24.md` 里把冗余写法定为 normative 规范的表述：v0.27.0 (见下方条目) 曾把两个 hook 改成 `except Exception`，但被后续 UTF-8 批量补丁按旧规范覆盖回去 → **悄悄回归**，本次连同规范源头一并纠正
  - 纯 refactor，零行为变更；27 文件 `py_compile` 全过 + dogfood 双份逐字一致复验

---

## [0.28.1] - 2026-06-24

### Fixed
- `[product]` **`templates/scripts/audit_user_allow.py` 5 处 bug 修正（F3/F4/F7/F8/F9/F10/F12）**：
  - F3: 删除 `--fix` 功能（交互式删条目）——违反 C3 spec"只报不删"红线；同步修 `SKILL.md` 去掉 `--fix` 用法说明
  - F4: Windows 路径正则改为只认反斜杠 `[A-Za-z]:\\`，跳过含 `://` 的 URL（原 `[A-Za-z]:[/\\]` 误报 `https://`）
  - F7: IPv4 正则加 0-255 octet 约束 + 要求网络上下文（原正则误报 `pip install foo==1.2.3.4` 版本号）
  - F8: 循环内加 `isinstance(entry, str)` 守卫（原代码遇 null/数字/对象 allow 条目直接 TypeError 崩）
  - F9: `allow_list` 取出后加 `isinstance(allow_list, list)` 检查（原代码遇 dict 类型静默遍历 key 出乱报告）
  - F10: Unix 路径正则改为白名单制（原 `/[a-z]+/[A-Za-z]` 误报 `/usr/bin/env`、漏报 `/Users/**`）
  - F12: 删除死代码 `or data.get('allow', [])` 分支
- `[repo]` **`.claude/hooks/` 4 文件补 dogfood 镜像（F1+F2，C7 红线收尾）** — `context_warning.py` / `allow_memory_write.py` / `memory_access_tracker.py` / `target_cleanup.py` 整体覆盖至 templates 版本：补 UTF-8 reconfigure（C7 之前只改了 templates/，.claude/ 镜像 0 处改动）；同步 `target_cleanup.py` 从旧 L1-only (174行) 升级至 L1+L2 deps 裁剪 (296行)。
- `[repo]` **`.claude/scripts/audit_user_allow.py` 补 dogfood 镜像（F11）** — 与 templates/scripts/ 版本保持同步（已修正版）。

### Notes
- C9（用户级 env encoding 自动 merge）：SKILL.md 采方案①——安装期自动 merge `PYTHONUTF8/PYTHONIOENCODING` 进 `~/.claude/settings.json`；无实际生效物（安装期 hook 调用时才写入）。此方案未经用户明确追认，待下次 `/setup_agent` 实跑后确认或调整。

## [0.28.0] - 2026-06-24

### Added
- `[product]` **`templates/scripts/audit_user_allow.py`（C3）** — 扫 `~/.claude/settings.json` `permissions.allow` 揪出疑似项目专属/一次性条目（绝对路径/PID/IP/一次性命令），只报不删，列给用户拍板后下沉到项目 `settings.local.json`。
- `[product]` **`templates/rules/portability.md` §3.1（C4+C5）** — 新增"项目专属授权禁放用户级"范式文档：allow 下沉红线 + 合法/污染分类表 + 豁免边界（通用 skill 本体 = 合法 DRY；项目专属授权 = 污染）。

### Changed
- `[product]` **`templates/CLAUDE.md`（C1）** — §1/§3/§7 三处冗长 TODO 占位改成一行明确留白（"项目专属红线，随开发增量补充"），符合"init 时内容还不存在，不应预设填空"原则。
- `[product]` **`templates/hooks/` 4 个 hook 补 UTF-8 兜底（C7）** — `context_warning.py` / `allow_memory_write.py` / `memory_access_tracker.py` / `target_cleanup.py` 补 `sys.stdout/stderr.reconfigure(encoding="utf-8")`，与已有的 12 个 hook 对齐（全 16 个覆盖）。防止 Windows GBK 控制台 mojibake 注入 context。
- `[product]` **`SKILL.md` v0.19.0（C2+C3+C6+C8+C9+C10）** — Step 0 新增用户级 allow 审计步骤 + 全局 settings.json env 编码检查 + 写 rule 红线自检；Step 0.5 新增用户级扁平残留清理 + frontmatter key 标准化；Step 3 新增"这批各干嘛"速查表 + hook 成本最佳实践注释。

## [0.27.0] - 2026-06-24

### Added
- `[product]` **`skills/focus/` + `skills/spinoff/`（2 新 skill）** — 任务防漂移双剑：`/focus` 手动查看/重置任务锚 + 当场自检跑没跑偏；`/spinoff` 把"推进 A 必须先解 B"的 B 干净甩到新对话交接，避免就地展开引起漂移。
- `[product]` **`templates/hooks/clarify_reminder.py` + `templates/hooks/focus_reminder.py`（2 新 hook）** — 自动版防漂移：clarify 便宜负向 gate 后注入澄清提醒；focus 维护任务锚、攒够轮数后周期贴 `[focus]` 拉回主线。两者均已在 `templates/settings.json` 注册 + 自身 `.claude/` dogfood 镜像。
- `[product]` **`templates/settings.json` 加 `effortLevel: high`** — 产品层默认推理深度，可在项目级 settings.json 按需覆盖（portability.md §1 唯一例外条款）。

### Changed
- `[product]` **`templates/CLAUDE.md`** — 新增 §9.5 较大需求澄清（`[clarify]` 信号）+ §9.6 任务防漂移（`[focus]` 信号 + 漂移分类响应）两节，与 §10 ctx-budget 同范式。
- `[product]` **`templates/rules/portability.md`** — §1 补 `effortLevel` 唯一例外红线 + Why；§3 表注更新 effortLevel 分层语义。
- `[meta]` **`SKILL.md` 表更新**、**`doc/repositioning-from-StratusAgent-2026-06-24.md`**（C1–C10 反哺总 spec）、**`.claude/harvest-inbox.md`** 指针。

## [0.26.4] - 2026-06-10

### Changed
- `[product]` **`find-memory` / `resume` / `snapshot` / `find-doc` 加 `model: sonnet`** — 四个 skill 均属纯读/搜/写操作，步骤固定，无主观判断，不需要主模型推理强度。至此高频低难度 skill 全部走轻模型（完整清单：git-sync / summary / sync-docs / find-memory / resume / snapshot / find-doc + setup_agent 入口）。

### Fixed
- `[meta]` **根目录 `SKILL.md` 全局 CLAUDE.md 自检描述修正** — 中文规则 fallback 从歧义的"在文件头部新建"改为"在文件顶部新建 `## 沟通风格` 段落再插入"，消除执行歧义。

## [0.26.3] - 2026-06-10

### Changed
- `[repo]` **根目录 `SKILL.md` 加 `model: sonnet`** — `/setup_agent` 是一次性安装脚本，步骤固定，不需要主模型推理强度。与 git-sync / summary 模式对齐。

## [0.26.2] - 2026-06-10

### Changed
- `[product]` **`skills/git-sync/SKILL.md` frontmatter 加 `model: sonnet`** — git-sync 是纯机械活（fetch / 分析 diff / 生成提交消息 / push），不需要会话主模型（Opus/Fable）的推理强度。加 `model: sonnet` 后该 skill 当轮临时切 Sonnet 执行，**轮结束自动回到会话原模型**（model 字段只管当轮，官方语义）。与 `summary` 已有的 `model: sonnet` 做法对齐——至此两个高频低难度 skill 都走轻模型省 token。

## [0.26.1] - 2026-06-10

### Changed
- `[product]` **`templates/hooks/rule_size_check.py` 新增横切规则白名单（`CROSS_CUTTING_RULES`）** — 骨架自带的 architecture / modules / debugging / workflow / portability 这几条规则，其宽触发器是**有意且合理**的（调试横切所有源码、工作流横切 doc、架构/模块常驻、可移植性横切 `.claude`/config/libs）。v0.26.0 新增的触发器宽度检查会对它们**永久误报** → 训练人忽略 `[rule-size]` 信号（狼来了）。改为：显式列名豁免触发器宽度检查（**禁用通配**，否则退化成"关掉这条 lint"；下游可按需增删）；**仅豁免触发器宽度，不豁免体积/行数/戳数**（宽 ≠ 可以无限胖）。
- `[product]` **`templates/rules/meta_rule_design.md` §8 校准** — 触发器宽度 self-check 项注明"横切框架规则在 `rule_size_check.py` 白名单豁免"，与 hook 实际行为对齐。
- `[repo]` **`.claude/hooks/rule_size_check.py` 同步上述白名单改动** — §1 第4问 dogfood 镜像红线，与产品层逐字一致。

## [0.26.0] - 2026-06-09

### Added
- `[product]` **`templates/hooks/memory_junction_check.py`（新 hook，SessionStart）+ settings 注册** — memory junction 自愈。把 memory 纳入项目 git（`.claude/memory/`），系统路径 `~/.claude/projects/<hash>/memory/` 透明转发；每次 session 开始静默检查，不是 junction 则恢复，让"clone 即恢复"无需人工。三情形：已链接 → noop（稳态）/ 系统缺失 + 项目内有 → 建 junction（新机 clone）/ 系统是实目录 → 首迁复制后 **rename-to-.bak（绝不硬删数据）**。project-hash 从 repo root 通用推导（**每个非字母数字字符 → `-`，大小写原样保留**，如 `d:\Quant\setup_agent` → `d--Quant-setup-agent`），项目无关。补 `portability.md §2.1` 自认欠账的"待迁 SessionStart hook"。
- `[product]` **`templates/hooks/requirements_check.py`（新 hook，PostToolUse Edit|Write）+ settings 注册** — `requirements*.txt` 可移植性红线机械化：① 绝对路径 URL（`@ file://`，换机/换盘符即 fail）② 非 ASCII 字符（Windows pip 默认 GBK 解码会 UnicodeDecodeError）。非阻塞提醒。自门控：非 `requirements*.txt` 静默 no-op。对应 `portability.md §4.1/§4.2`。
- `[product]` **下游 `.gitignore` 机制块（`SKILL.md` Step 3 + 更新模式 U2 类 E）** — setup_agent 的 hook 会自动生成临时产物（Python 字节码 `__pycache__`/`*.pyc`、session 快照 `.runtime/session_state/`、hook 日志 `.runtime/*.log`），下游若无 `.gitignore` 兜底会被 `git add .` 误提交。新增：init / 更新时**幂等 append** 一段"setup_agent 机制块"到下游 `.gitignore`（缺行才补，不删项目自有项，无则新建）。**不整份 ship `.gitignore`**（避免与项目主语言耦合），只挡 setup_agent 自身机制产生的物（Python hook 是所有项目硬依赖，故这几行语言无关）。

### Changed
- `[product]` **`templates/hooks/rule_size_check.py` 增强 — 新增触发器宽度检查** — 通用启发式：frontmatter `paths` 里单段目录通配（`a/**`）或裸 `**`/`*` 等同始终加载（伪常驻），flag 之；≥2 段前缀（`a/b/**`）才算够窄。不写死任何项目名。补 `meta_rule_design.md §4.2/§8` 此前只能靠人工 self-check 的盲点。
- `[product]` **`templates/rules/meta_rule_design.md` §6.4 + §8 校准** — §6.4 TODO 占位补实：登记 rule_index_check / rule_size_check 两道护栏实际查什么 + 点明 normative 比例需人工判断。§8 self-check 阈值与 hook 对齐（版本 > 5 / 日期 > 8 / 触发器单段通配），消除"文档说 >3、hook 实际 >8"的漂移；已被 hook 覆盖的项标注【hook 已自动查】。

### Fixed
- `[product]` **`memory_junction_check.py` project-hash 编码修正（关键，dogfood 挖出）** — 旧实现只替换 `: \ /` 且强制盘符小写，**漏了 `_`/`.`** → 在路径含下划线/点的项目（`setup_agent` 自己正中此坑）算出错误 hash，找不到系统 memory 目录 → hook **静默失效（永不自愈）**。改为 `re.sub(r"[^A-Za-z0-9]", "-", path)`（非字母数字 → `-`，大小写保留），与 Claude Code 实测目录编码一致。本仓库 junction 现能正确识别。
- `[product]` **`requirements_check.py` 输入读取改双兜底** — 原只读 legacy env-var `CLAUDE_TOOL_INPUT`，CC 仅走 stdin 时永不触发。改为 stdin JSON（`tool_input.file_path`）优先 + env-var fallback，与 `allow_memory_write.py` 一致。
- `[product]` **两个新 hook 小瑕疵** — 冗余 `except (AttributeError, Exception)` → `except Exception`；`memory_junction_check._is_link` 改用 `normcase(abspath)` 规范化比较，避免实目录被误判为链接。
- `[product]` **`templates/CLAUDE.md §5` 文档对齐** — 场景 A 由"删系统目录"改述为 hook 实际的 **rename-to-.bak（绝不硬删）**，并标明由 SessionStart hook 自动执行。
- `[product]` **`templates/rules/portability.md` 补 §2.1（实体化死引用）** — 原 hook docstring / settings 注释 / 本 entry 均引用 `portability.md §2.1`，但该小节**实际从未创建**（声称补了实际没补）。本次补上，记述 memory junction 自愈机制 + project-hash 编码规则。

### Dogfood
- `[repo]` **v0.26.0 全部 hook + settings 改动镜像进自身 `.claude/`（§1 Q4 红线）** — `memory_junction_check` / `requirements_check`（新）+ `rule_size_check`（改）复制进 `.claude/hooks/` 并补 `.claude/settings.json` 注册（命令用系统 `python`）。
- `[repo]` **顺带修复 `session_snapshot.py` 历史断链** — settings 早注册了它（PostCompact + Stop）但 `.claude/hooks/` 一直缺该文件 → 每轮 Stop/PostCompact `exit 2` 报错、**memory 自动重建（艾宾浩斯评分）从未运行**。本次镜像补齐。dev `.gitignore` 同步补 `.runtime/session_state/` + `.runtime/*.log`，防 hook 产物误提交。

## [0.25.1] - 2026-06-09

### Changed
- `[product]` **`SKILL.md` Step 0.5 — 项目级重名 skill 副本改为逐个确认删除** — 此前 DUP-IDENTICAL（与上游字节一致的纯重复）是"直接删"不问，只有含项目专属数据才问用户。现统一为**每个重名副本删除前都单独问一次"删/留"**（含字节一致的纯重复），分类结果降级为给用户的"推荐动作"。理由：单一源去重是低频一次性动作，删的是项目 git 里的文件，让用户对每个重名 skill 有知情权 + 否决权，胜过省那几次确认；用户不答即保留。配套在「禁止」段补一条"❌ 批量/静默删项目级重名 skill 副本"。

## [0.25.0] - 2026-06-09

### Added
- `[product]` **用户级 skill 漂移自检 + 退役检测（支柱 B / 开机自检，设计见 [doc/3_design/skill-distribution-gaps.md](doc/3_design/skill-distribution-gaps.md)）**：
  - **`templates/hooks/skill_sync_check.py`（新 hook）+ dogfood `.claude/hooks/` + 两处 settings `SessionStart` 注册**：每次 session 开始比对 `~/.claude/skills/<skill>` 副本与上游源 `~/.claude/skills/setup_agent/skills/` 的内容哈希，**缺失/不一致/已退役**则打印一行 `[skill-sync]` 提示跑 `/setup_agent`。**只读不改**（补/更/删仍由 Step 0 在用户确认下做，绝不静默覆盖或删除）。自门控：本机没装 setup_agent → 静默 no-op（范式同 `target_cleanup.py`）。
  - **`RETIRED.md`（新增 repo 根墓碑名单）**：机器可读的"已退役 skill"清单（首条 `prune-memory` v0.24.0），让自检 + Step 0 认出"下架的 skill 还赖在架子上"——补「删除不传播」洞（正向同步只增不减）。
  - **`SKILL.md` Step 0 退役清理**：读 `RETIRED.md`，把仍在用户级架子上的退役 skill 列出来**问用户删**（Step 0.5 清"重复"副本的亲兄弟，本步清"退役"副本；绝不静默删）。
  - **范围 v1**：离线比对本机上游 clone（不 git fetch，SessionStart 必须快）；退役 **hook**（项目级，如 `memory_guard`）不在自动清理内，仍手动删。**有意未做**：带版本号的 manifest —— 内容哈希自检已覆盖"漂移/落后"，再叠 manifest 属冗余机械（反膨胀取舍）。

## [0.24.0] - 2026-06-09

### Added
- `[product]` **`SKILL.md` Step 0.5（新增）— 清理项目级通用 skill 重复副本（单一源红线）** — 通用 skill 单一源在 setup_agent（装用户级 `~/.claude/skills/`）；项目 `.claude/skills/` 里的同名副本会 shadow 单一源、各项目各自漂移。Step 0.5 对 `skills/` 清单逐个比对：DUP-IDENTICAL / 纯旧版镜像 → 删；含项目专属数据（find-doc/sync-docs 旧内联字典 → 先迁 `.map.md` 再删；其他用户定制 → 给 diff 问用户）→ **绝不静默删**。init / 更新 / 收编三模式都跑（幂等，fresh-init 空跑）。项目专属 skill（不在 `skills/` 清单里的）绝不碰。

### Changed
- `[product]` **`skills/find-doc/SKILL.md` + `skills/sync-doc/SKILL.md` — 项目专属字典/映射表外置** — find-doc 的 `topic→rule` 字典、sync-docs 的源码→文档映射，从 skill 本体内联 placeholder 改为**读项目本地** `.claude/find-doc.map.md` / `.claude/sync-docs.map.md`。skill 本体回归纯通用单一源（怎么查），项目只维护数据文件（查什么）；这是让 find-doc/sync-docs 也能安全去重（Step 0.5）的前提。Step 4/7 收尾提醒同步改为"建/补 `.map.md`"。
- `[product]` **`SKILL.md` Step 0 install loop — 改 `ls` 派生（修 find-memory 漏装）** — 安装清单从硬编码 13 名改为 `ls "$SKILLS_SRC"` 派生；历史硬编码漏了 `find-memory`（仓库 ship 但从不装用户级），`ls` 派生杜绝此类漂移，且日后增删 skill 只动目录、不改这段。
- `[product]` **`templates/rules/portability.md §2` — 记录 skills 单一源拆分** — 明确"项目专属 skill + 通用 skill 的项目数据（`.map.md`）进项目 git；通用 skill 本体**不进**项目 git，靠 `/setup_agent` 装用户级恢复"。DRY 对 clone-完整性的有意取舍。
- `[product]` **`templates/hooks/context_warning.py` + dogfood `.claude/hooks/`** — 移植下游 (StratusAgent) 已验证的「读真实 usage」机制回灌上游：弃用 char/4 文件大小估算（受 JSONL 结构开销 UUID/时间戳/JSON 信封污染、越聊越虚高），改为从 transcript 末尾倒查最近一条 assistant 消息的 `usage`（input + cache_creation + cache_read + output），与 Claude Code `/context` 一致、精确到个位 token；缺 usage 字段（旧 session/损坏）时 fallback char/4。模板侧此前一直是老的 char/4 版，本次补齐。
- `[product]` **`context_warning.py`** — `WINDOW` 默认值 200k → `1_000_000`（**反转 v0.23.2**）。动因：Claude Code 不向任何 hook 暴露 model-id 的 `[1m]` 窗口标记（transcript 剥后缀、project/user settings 无 model 字段、`~/.claude.json` 无激活 model、env 无 model 变量、切 model 不触发 hook、仅 SessionStart 带 model 但同样剥 `[1m]`），hook 无法自动判窗口；默认 1M 让 1M Opus 主力用户开局即准。**权衡（已知并接受）**：标准 200k 模型项目若忘记手动下调 WINDOW，会因分母过大永不预警（静默 compact 风险），实例化后须手动改回 `200_000`。

### Removed
- `[product]` **废弃手动 MEMORY.md 治理整代：`memory_guard.py` hook + `prune-memory` skill 退役** — 删 `templates/hooks/memory_guard.py`（185 行硬阻断）+ dogfood `.claude/hooks/` + 两处 settings 注册；`prune-memory` skill 正式废弃（手动引导式裁剪）。动因：`memory_rebuild`（Stop hook 自动评分，封顶活跃 40 条 + >45 天冷区化）已把 MEMORY.md 自动控制在 ~45 条、且改由机器每轮重排 —— 185 cap 从不触发，手动 prune 成冗余。`summary` skill / `doc/3_design/memory-scoring-design.md` 内 `/prune-memory` 引用一并清理。**下游**：已装项目若有 `memory_guard.py` / `prune-memory/`，需手动删（update 模式暂不自动删"上游已移除"的文件）。

## [0.25.0] - 2026-06-05

### Added
- `[product]` **`templates/hooks/target_cleanup.py` 加 L2 deps 变体裁剪** — 在原 L1（incremental/ 体积触发清）之上新增第二遍 pass：扫 `target/**/deps`，按 crate 分组、每组按 hash 的 max mtime 只留最新 `DEPS_KEEP_VARIANTS=2` 个变体、删更旧的。治本 deps/ 里同一 crate 旧 hash 变体无限堆积（本地 workspace crate 因频繁重编尤甚，长期占 target 绝大头）的问题。安全设计：留 2 给足余量（当前变体即便第二新也存活）、只动 ≥3 变体的 crate（稳定 deps 不碰）、无 hash 当前产物正则不匹配永不删、可回收 < `DEPS_MIN_FREE_GB=5` 跳过避免扰动；run_worker 重构成 L1+L2 两遍 pass 共用节流。下游实测删旧变体后 `cargo build` 仍为增量（仅本地 crate 因 incremental 缓存被清重编一次，deps 全复用）。来源 StratusAgent harvest

## [0.24.0] - 2026-06-05

### Added
- `[product]` **`templates/scripts/memory_bootstrap_cold.py`（新脚本）** — 冷启动一次性引导：把从未被 recall（`session_dates` 为空）的 memory 的 `created_at` 拨到数周前，使其立即沉入 Cold 区，让 Hot 区在首次铺设/重置后立刻收敛成"近期 recall 过的"，跳过约 1-2 周自愈期；只动空 `session_dates` 文件（`created_at` 对已 recall 文件是死字段，绝对安全）。来源 StratusAgent harvest
- `[meta]` **`doc/3_design/memory-scoring-design.md`** — 加「冷启动 / 首次激活」节：首次重建覆盖手工 MEMORY.md 的备份提醒 + Hot 区头 1-2 周随机的成因 + bootstrap 引导 + 安全不变量

## [0.23.2] - 2026-06-03

### Fixed
- `[product][repo]` **`context_warning.py`** — `WINDOW` 默认值从 1M 改为 200k（标准版 Opus 4.8 / Sonnet 4.6 / Haiku 4.5 默认 200k context，1M 专用版才需改为 1_000_000）；同步更新注释中的模型版本说明；dogfood 同步 `.claude/hooks/` 与 `templates/hooks/`

## [0.23.1] - 2026-06-03

### Fixed
- `[product]` **`templates/scripts/memory_search.py`** — `main()` 顶部加 stdout UTF-8 reconfigure（`sys.stdout.reconfigure(encoding="utf-8", errors="replace")`），防止 Windows 中文环境下 memory 文件名/内容输出乱码或报 UnicodeEncodeError；来源 CausisRiskSuite harvest

## [0.23.0] - 2026-06-03

### Added
- `[meta]` **`doc/3_design/memory-scoring-design.md`（新文档）** — Memory 热度评分系统完整设计规范（艾宾浩斯衰减公式 + 五组件架构 + 决策记录），来源 2026-06-03 双轮 debate
- `[product]` **`templates/hooks/memory_access_tracker.py`（新 hook）** — PostToolUse/Read：检测 memory 文件访问，快速预过滤后写入 `_stats.json` 唯一日期，防突发读取污染
- `[product]` **`templates/hooks/session_snapshot.py`** — Stop 末尾追加调用 `memory_rebuild_index.py`（`_rebuild_memory_index()`），闭合触发链路
- `[product]` **`templates/scripts/memory_rebuild_index.py`（新脚本）** — 按艾宾浩斯衰减分重建 MEMORY.md 热区 + MEMORY_COLD.md 冷区；Stop hook 末尾调用
- `[product]` **`templates/scripts/memory_search.py`（新脚本）** — 关键词 grep 搜索 memory/ 所有文件，由 /find-memory skill 调用
- `[product]` **`templates/memory/_stats.json`（新模板）** — 访问记录初始模板，含 config（hot_n/pinned）+ files{}
- `[product]` **`skills/find-memory/SKILL.md`（新 skill）** — 按需 memory 搜索，Claude 找不到热区记录时调用
- `[product]` **`templates/settings.json`** — PostToolUse/Read 追加 `memory_access_tracker.py` 注册

### Known TODO
- 端到端测试：新项目 setup → 写 memory → Stop → 验证 MEMORY.md 重建正确

## [0.22.0] - 2026-06-03

### Added
- `[product]` **`templates/hooks/memory_guard.py`（新 hook）** — PreToolUse 硬阻断：Write/Edit 到 MEMORY.md 超 185 行时 exit 2，提示 `/prune-memory`。补全 `memory_lint.py`（PostToolUse 非阻塞警告）缺失的"阻止写入"环节
- `[product]` **`skills/prune-memory/`（新 skill）** — 引导 Claude 按删留标准逐章节分析 MEMORY.md 条目，展示 🔴/🟡/🟢 候选清单，用户确认后执行删除并移档至 `memory/archive/`
- `[product]` **`templates/settings.json`** — 在 PreToolUse `Write|Edit` hook 数组追加 `memory_guard.py` 注册

## [0.21.1] - 2026-05-31

### Added
- `[meta]` **`INSTALL.md` 新增「开发者模式：junction 指向开发仓库（单一真相源）」小节**，并给「升级」节补注记。澄清一个长期文档缺口：INSTALL 主安装流程教的是直接 `git clone` 到 `~/.claude/skills/setup_agent`（在 C 盘留**真实副本**），但维护者本人（既用又改 setup_agent、做下游 harvest）实际跑的是 **junction 模式**——开发仓库放工作区（如 `D:\Quant\setup_agent`），`~/.claude/skills/setup_agent` 只是 junction 透明入口，物理一份、改即生效
  - 此前该模式只在 `README.md` 自举提示里顺带提过一句，没有正式集中说明；文档系统大量讲的 junction 其实是 **memory junction**（另一回事）
  - 附「验真 & 防骗」：`Get-Item ... -Force` 看 `LinkType: Junction` / `Target`；**Glob 会穿透 junction** 把同一份列成两份一模一样的内容（连 `.git/objects` 哈希都对应），别误判成两个独立副本。经验已存本仓 memory `project_skill_junction_single_source`
  - **不触发 dogfood 镜像红线**（§1 第4问只管 hook / settings，这是元文档）；不下沉、下游无关

### Added
- `[product]` **`SKILL.md` Step 0 新增"全局 CLAUDE.md 自检"**：`/setup_agent` 执行时自动检查并补全用户 `~/.claude/CLAUDE.md` 里的"Glob 查文件"规则（幂等，已有则跳过）。补完后，该用户所有项目、所有新对话都不会因为 agent 反射性用 shell 搜文件而触发权限弹窗。`~/.claude/CLAUDE.md` 不存在的新用户跳过此项（只靠项目级 `CLAUDE.md §2.5` 兜底）

## [0.20.0] - 2026-05-31

### Added
- `[product]` **`templates/CLAUDE.md` 新增 §2.5「工具选择：检索用 Glob/Grep，执行才用 shell」**。源自本仓实测——Windows 下 agent 反射性用 PowerShell `Get-ChildItem` 查文件，一旦访问工作目录外路径（如 C 盘根）就频繁触发权限弹窗，噪音大且无谓
  - **结论**：找文件 / 查内容优先 `Glob` / `Grep` / `Read`（受控只读、零弹窗、跨平台、不可夹带删改），同时满足用户三诉求"能用 / 清净 / 底线安全"；shell（PowerShell / bash）保留给构建 / git / 进程 / 系统配置等"真要执行"的动作 —— 是各司其职，不是淘汰 shell
  - **为什么进 `CLAUDE.md` 而非 `workflow.md`**：查文件是**每个任务**都会发生的反射，必须 always-on。`workflow.md` 是 `doc/` / `rules/` path-gated，只在改文档时加载，会漏掉最需要它的编码场景（同 §1「跨任务通用规矩进 CLAUDE.md」的逻辑）
  - 附「Glob 三诀」防空手而归：`path` 给具体防超时 / 匹配文件非目录（找文件夹写 `**/foo/**`）/ 默认跳过 `.` 开头隐藏目录（目标在 `.claude` 内时把 path 扎进去）
  - **不触发 dogfood 镜像红线**（§1 第4问只管 hook / settings，这是 rule 内容）；setup_agent 自身经验已存本仓 memory `feedback_glob_search_gotchas`，自产自用已覆盖

## [0.19.0] - 2026-05-30

### Added
- `[product]` **新 hook `templates/hooks/target_cleanup.py`（SessionStart）：Rust 项目 target/incremental 缓存体积触发式清理**。源自下游实测——Rust workspace 的 `incremental/` 缓存会无界膨胀（实测可达数十万小文件 / 200GB+），拖垮磁盘 I/O 致整机发黏（CPU/内存却正常、重启才好）
  - **为什么不用 cargo-sweep**：`cargo sweep --time N` 看文件**访问时间(atime)**，但 Windows 上 Defender 实时扫描 / 每次 build / 目录遍历都刷新 atime，陈年产物长期"看起来热"而清不动（下游实测 `--time 3` 对 200GB+ 缓存只肯清几百 KiB）。atime 在开杀软的 Windows 上不是可靠冷热信号
  - **机制**：改用可信信号 incremental/ **体积**。超 `THRESHOLD_GB`(30) 时先把 `incremental` 瞬间改名为 `.trash`(cargo 立刻能建新的)，再后台慢删；量体积 + 删除全在 detached worker，不阻塞 session 启动。incremental 是纯缓存、100% 可再生，删整个目录绝对安全（cargo 下次 build 自动重建，deps 保留）
  - **自门控 = 条件加载**：`find_workspace()` 无 Cargo.toml 即静默 no-op，故 `templates/settings.json` 无条件挂 SessionStart 对非 Rust 项目零影响，且项目后来新增 Rust crate 会自动激活——比"setup 时按主语言裁剪"更稳，无需改主 SKILL.md
  - `templates/settings.json` SessionStart 注册该 hook（带 `comment` 说明 Rust-only + 自门控）
  - 自测入口 `--dry-run`（前台量体积 + 报告会删什么，不删/不改名/不写时间戳），便于 harvest 后在新项目验证
  - 扫描用 `target.glob("**/incremental")` 递归挖到底：既覆盖普通编译 `target/{debug,release}/incremental`，也覆盖交叉编译 `target/<triple>/debug/incremental`（多埋一层，`*/incremental` 单层 glob 会漏）
- `[product]` **新 hook `templates/hooks/allow_memory_write.py`（PreToolUse Write/Edit）：放行 memory `.md` 写入免弹窗**。根因——`.claude/` 是 Claude Code 受保护目录（连同 `.git`/`.vscode`/`.idea`/`.husky`/`.cargo`），写入无视 `acceptEdits` 和 `permissions.allow` 规则强制弹窗（求值序 deny→ask→allow，受保护优先于 allow）；本范式 memory 在 `.claude/memory/` 下被连带保护，导致每次保存记忆都弹窗
  - **试过的死路（实测全失败）**：① `permissions.allow` 加 `Write(...)`/`Edit(...)` 规则，三种路径格式（`C:\\` 反斜杠 / `//c/` POSIX / 项目相对）全被保护层压过；② `additionalDirectories` 列 memory 目录——只解除"能访问"不免确认；③ 把 memory 搬出 `.claude/`——能修但牺牲"记忆与配置内聚"，被否决
  - **治本**：PreToolUse hook 抢在权限弹窗之前返回 `permissionDecision:allow`（位置比那道问话更靠前，实测能压过受保护目录）。只放行 memory 的 `.md`，settings/hooks 本体不碰，安全边界不破
  - `templates/settings.json` PreToolUse 注册该 hook（matcher `Write|Edit|MultiEdit|NotebookEdit`）
  - **改完须开新会话生效**（hook 不热重载）。详见下游 memory `feedback_claude_dir_protected_memory_write_hook`
- `[repo]` **dogfood：上面两个产品层 hook 当场镜像进自身 `.claude/`**。`allow_memory_write.py` + `target_cleanup.py` 复制进 `.claude/hooks/`，`.claude/settings.json` 注册（命令前缀按 dev 仓库无 `.venv` 改用系统 `python`）。`allow_memory_write` 对 setup_agent 自己的 `.claude/memory/` 实有收益；`target_cleanup` 非 Rust 永远自门控 no-op，挂着 = 持续验证「无 Cargo.toml 静默跳过」这条产品承诺。已实测：JSON 合法、target dry-run 正确跳过、memory `.md` 放行 / 非 memory 不干预
- `[repo][meta]` **「传播三问」升级为「传播四问」**：新增第 4 问——产品层 hook/settings 改动必须当场镜像进自身 `.claude/` 吃狗粮（红线）。本次正是漏了这一环才补立。同步更新 `CLAUDE.md §1`/§2/§4、`doc/3_design/design-rationale.md §9.1`/§9.3 的措辞

## [0.18.1] - 2026-05-29

### Added
- `[repo]` **dogfood：setup_agent 自己也装上 ctx 预警 hook**。此前自身 `.claude/hooks/` 只有 `version_check`，缺它发给下游的 `context_warning`（"工厂不吃自己的狗粮"）
  - 复制 `templates/hooks/context_warning.py` → `.claude/hooks/`，并在 `.claude/settings.json` 注册 `UserPromptSubmit`（系统 `python`，dev 仓库无 .venv）。WINDOW=1_000_000 适配 Opus 1M
- 注：仍缺 session_snapshot / show_state 等其余 hook 的 dogfood（memory_lint / rule_index/size_check 因 setup_agent 自身无 .claude/rules、memory 结构，不适用）

## [0.18.0] - 2026-05-29

### Changed
- `[product]` **`templates/settings.json` 权限机制重做为三档：放宽 allow（压噪音）+ 新增 ask（要紧项必弹）+ 加厚跨平台 deny（拦灾难）**。设计目标：**弹窗的每一个都尽量是"需慎重的决策"，而非被训练成无脑确认**
  - **allow 放宽**（3 → 67 条）：日常安全命令静默放行——git 读/常规写（status/diff/log/add/commit/fetch/pull/stash…）+ shell 读（ls/cat/head/grep/find…）+ 构建测试（npm/cargo/pytest/python/node/go/make/maturin…）+ PowerShell 读 cmdlet。**allow 越全，弹窗噪音越少**（与"弹窗即信号"目标一致；deny 优先级更高，publish/branch -D 等危险子命令仍被 deny 碾过）
  - **ask 新增**（7 条）：**强制弹窗**的"慎重决策"类——`git push / rebase / reset / checkout / restore / merge / cherry-pick`（远程/历史/可丢改动）。ask 优先级高于 allow，即使将来被"别再问"误加进 allow 也照样弹
  - **deny 加厚**（11 → 60 条）：安全地板（优先级最高、`bypassPermissions` 下仍生效）。凭证读+写 / git 历史销毁 / POSIX 破坏性 / **Windows·PowerShell 破坏性（补上之前 POSIX-only 的洞）** / 对外发布 / 系统级；含 PowerShell 的 `Remove-Item`（别名自动覆盖 `rm`/`del`/`rmdir`）+ force-push/reset --hard/clean 镜像

### Note
- **三档 = 静默 / 弹窗 / 拦死**，对应"日常 / 慎重 / 灾难"。模式仍 `acceptEdits`：未在任何清单的陌生命令默认**弹窗**（安全），靠"别再问" + `/fewer-permission-prompts` 把 allow 养肥、噪音随时间递减。**不追求 dontAsk 的"100% 弹窗皆要紧"**，因其代价是陌生命令静默罢工（决策见本会话讨论）
- **此前 deny 是 POSIX-only（只拦 Bash `rm`），但用户在 Windows** —— `Remove-Item -Recurse -Force` 完全没拦，是真实漏洞，本版用 PowerShell matcher（语法经 claude-code-guide 核实）+ 别名 canonicalization 补齐
- `git push --force:*` 的空格词边界**不会**误伤 `--force-with-lease`（带安全检查的强推照常放行）
- **deny 是减速带不是保险柜**：靠命令字样匹配，子进程（`python -c "open('.env')"`）可绕过。它防 agent **手滑误删/误推**，真正恢复底牌仍是 git 历史 + 备份。故意**未** blanket-deny `python`/`node`（会废掉跑脚本/测试）
- **PowerShell 覆盖侧重**：Claude 主要走 Bash 工具，故 allow/ask 以 Bash 为主；PowerShell 侧覆盖读 cmdlet（allow）+ 破坏性命令（deny）。PS 跑构建若未 allow 会弹窗（B 模式安全默认），点"别再问"自增长
- `[repo]` dogfood：setup_agent 自己的 `.claude/settings.json` permissions 块已镜像本版三档（allow/ask/deny），与 `templates/settings.json` 一致 —— 总部自己也受同款 Windows 删除防护，不再"卖防盗门自家门敞着"。hooks 段保持 repo 特异性（系统 `python` + 最小 hook 集，dev 仓库无 `.venv`），不在镜像范围

## [0.17.0] - 2026-05-29

### Fixed
- `[meta]` **Step 0 自检堵住"改进流不到已装下游"的传播缺口**：原"逢重名 skill 一律跳过"虽保护用户定制，但副作用是**升级已有 skill 永远到不了老项目**（本会话给 `summary` 加捕捉反射就会卡在这）
  - `SKILL.md` Step 0 循环改为三分支：缺失→装 / 与上游**一致**→静默更新（无定制可保护）/ **不一致**→给 diff 问用户（覆盖 or 保留定制），**绝不静默覆盖**
  - 判断逻辑与「更新模式」§U2 类 A 对齐（一个事实源两处复用）；同步修正「禁止」段"已存在 skill 跳过不覆盖"为"先比对，不静默盖定制"

## [0.16.0] - 2026-05-29

### Added
- `[product]` **反哺机制落地为两个命令：`/summary`（捕捉）+ `/harvest`（推送）**，捕捉/推送分离
  - `skills/harvest/SKILL.md` **新建**（第 13 个通用 skill）：推送侧。无参=读下游 `.claude/harvest-inbox.md` 批量清；带描述=立即单条快车道。两入口汇进同一套脱敏 harvest 仪式（判通用性 → §3 七项脱敏 → 写 `templates/` → bump+CHANGELOG → 记日志 → 回收收件箱 → 给 diff 不自动 push）
  - `skills/summary/SKILL.md` 新增**第 6 步「反哺候选捕捉」**：summary 顺手判"本轮经验是否通用"，通用的追加一行进 `.claude/harvest-inbox.md`（收件箱）。捕捉是 summary 副产品，零新纪律
  - `SKILL.md` Step 0 自检循环加入 `harvest`（12→13 个 skill），各处计数 + 速查表 + 模板速查表同步
- `[meta]` `doc/3_design/reverse-sync-playbook.md` §1 触发时机重写：标注 v0.16.0 起捕捉/推送分离；触发从"凭感觉≥3条"升级为"收件箱≥3行（可数）"+ `/harvest <描述>` 快车道；强调"两个入口一个仪式"不分叉
- `[meta]` `doc/3_design/design-rationale.md` §7「不做什么」新增"**不监督下游合规**（不做 doctor / fleet）"——记录单项目体检 + 多项目合规盘探讨后**否决**的决定与理由（出版方非监管方 / 合理例外噪音 / 要可信须 PULL 而非 PUSH 自报 / junction 隐患已被开机自检覆盖），防止将来重提。与 §9.3"镜像漂移检查 hook"（工厂自查）区分

### Note
- **设计要点**：反哺真正的痛点不是"推送"（推送必须人工脱敏，公开 repo 不能自动化），而是"等盘点时已忘了学过啥"。故拆分——**捕捉做到当场零成本（搭车 `/summary`），推送保持人工批量**。复用 sync-from-upstream 的"机械半场/判断半场"拆分哲学
- **收件箱文件** `.claude/harvest-inbox.md` 用 ASCII 名（可移植）；是 per-下游项目文件，纳入下游 git
- 下游获得本能力需 sync：Step 0 自检会补 `harvest` skill（但**已存在的 skill 不覆盖**——存量下游的 `summary` 升级需手动覆盖或重装该 skill）

## [0.15.0] - 2026-05-29

### Added
- `[meta]` **`/setup_agent` 进门「认场子」四分类 + 工厂自检硬闸**：前置步骤从"有戳=更新 / 无戳=init（含一个 A/B 例外）"重做成判别树
  - `SKILL.md` 前置新增 **Step 前-2 工厂自检**：cwd 同时有 `templates/CLAUDE.md` + 自己的 `SKILL.md` → 硬拒（堵死"在 setup_agent 源头自己身上跑 bootstrap / 更新"的自伤，2026-05-29 实测可复现）
  - `SKILL.md` 前置 **Step 前-3** 改为四分类表 + setup_agent 衍生指纹判据（鬼打墙 / ctx-budget / `OPTIONAL_BEGIN` 残留 / `meta_rule_design.md` 等，命中 ≥2 即判"像铺过的"）
  - `SKILL.md` 新增 **「## 收编模式 (adopt)」** 主段：无戳但像衍生的项目走"登记纳管，绝不覆盖"——写戳=当前 VERSION 作同步基线，可选补差。固化此前靠 agent 临场判断的安全路径
  - `SKILL.md` 更新模式 U1 新增 **`[product]` 短路**：`(上次, 现在]` 区间无 `[product]` 条目 → 不跑全量 diff，直接刷戳退出（CHANGELOG 标签分布实测近半 bump 与下游无关，省空跑）
  - `SKILL.md` 禁止段补"不在源头仓库自己身上跑"
- `[meta]` `doc/3_design/design-rationale.md` §9.4「工厂自身不带版本戳——靠 `templates/` 存在性识别」：把"源头无戳"从 v0.14.0 潜在自伤正式定性为设计意图，附推论"识别项目类型优先用结构性事实而非约定标记"

### Note
- 本批次**全是 setup_agent 自身行为（SKILL.md）+ 元文档（design-rationale）改动**，产品层 `templates/` / `skills/` 未动 → 下游无新增量（无 `[product]` 条目）。下游下次跑 `/setup_agent`（pull 到本版后）自动获得新的认场子行为，无需 per-project sync
- frontmatter `version:` 字段顺手从滞后的 `0.9.1` 对齐到 `0.15.0`（自 v0.9.1 起漏更新的历史遗留）

## [0.14.0] - 2026-05-29

### Added
- `[product]` **`/setup_agent` 更新模式**：不新增 skill，把"拉上游增量到现有项目"并入 `/setup_agent` 自身（一个命令两用：全新项目 init / 已铺过项目更新）。下游在已铺过的项目里重跑 `/setup_agent` 即自动进更新模式
  - `SKILL.md` 新增「前置」步骤：先 `git -C ~/.claude/skills/setup_agent pull --ff-only` 拉上游最新（init/更新都先拿最新，堵住"铺旧版本"坑）+ 按 `.claude/.setup_agent_version` 判定 init/更新模式
  - `SKILL.md` 新增「更新模式」主段（U1 算增量→抓 `[product]` changelog / U2 按 sync-from-upstream §2 表格分类 diff / U3 路径适配 / U4 验证+收尾），机械半场自动、判断半场（类C rules/CLAUDE.md）全程人脑
  - `SKILL.md` Step 7 + 复制清单 + 速查表：init 末尾写 `.claude/.setup_agent_version`（= 安装时版本，既作"上次同步到哪版"记录，又作 init/更新判定信号）
- `[meta]` `README.md` 使用段重构：开头新增「新项目初始化——对 agent 说这一句」自带兜底引导（没装过先 clone+junction 自举、装过直接铺），并保留「更新已有项目（重跑即更新）」说明

### Changed
- `[meta]` `doc/3_design/sync-from-upstream-playbook.md` §6：标注机械半场已并入 `/setup_agent` 更新模式（判断半场仍人脑，不违反"别把判断错误自动化"红线）；§5 日志追加 v0.14.0 行

### Note
- **存量项目**（已装过但无版本戳，如早期下游）首次重跑 `/setup_agent` 时落到「前置」例外分支：当作 init 处理已存在文件 + 补写版本戳纳入管理
- 「③ 镜像漂移检查 hook」仍未做（延续 v0.13.0 节奏）

## [0.13.0] - 2026-05-29

### Added
- `[repo]` **工厂自觉前门闸**：新建 setup_agent 自己的 `CLAUDE.md`（之前缺失，自产自用只落实了 version_check 一小块）。核心是 §1「传播三问」always-on 红线——每个改动落地前必须回答 (1) 属于哪一层（产品 `templates`/`skills` vs 自身配置 `.claude` vs 元文档 `docs`/README/SKILL）(2) 通用的话镜像进 `templates/` 了吗 (3) 要不要 bump + 记 CHANGELOG。附 §2 分层地图 + §3 CHANGELOG 层标签约定 + §4 传播机制指引
- `[meta]` `doc/3_design/design-rationale.md` §9「setup_agent 的双重身份：工厂 + 自产自用」：固化 framing（工厂 vs 样板间两个身份）+ §9.1 前门闸 + §9.2 CHANGELOG 层标签为何能让下游有抓手 + §9.3 演进节奏（软规则先跑顺再升级为「镜像漂移检查 hook」机制）

### Changed
- `[meta]` `CHANGELOG.md` 顶部图例新增「层标签」说明（`[product]`/`[repo]`/`[meta]`），本版起所有 entry 打标签，下游 `grep "\[product\]"` 即得 sync 增量清单

### Note
- 本批次**全是 setup_agent 自身改动**（前门闸机制 + 元文档），**没有改产品层**——下游无新增量（故无 `[product]` 条目）。属 reverse-sync-playbook §3.1 批次 3 同类「非反哺批次」
- 「③ 镜像漂移检查 hook」本版**未做**——按演进节奏，等三问软规则跑顺 2-3 次、误报场景摸清后再机制化（见 design-rationale §9.3）

## [0.12.0] - 2026-05-29

### Changed
- **策略变更：Python 从「可选」改为「硬依赖」**。所有下游项目（含纯 rust / node / go）安装 setup_agent 时都安装整个 Python hook 体系，不再因主语言非 Python 而跳过 hook。主因：`version_check` 等红线 hook 价值与语言无关，不该因语言失去
  - `SKILL.md` Step 3：「Python hook 体系条件复制」→「所有项目无条件安装」+ 新增「前置硬检查」（无 Python 则停下要求先装）；「Python 解释器路径适配」适用范围改为所有项目；「非 Python 项目跳过说明」→「目标机无 Python 时的处理」（给装 Python 修复路径）
  - `SKILL.md` 复制清单表：hooks/scripts 复制条件 `仅 Python 项目` → `总是`
  - `README.md` 「Python 依赖」段重写：硬依赖声明 + 解释器优先级（.venv → 系统 python → 要求安装）+ 为什么强制 Python

### Added
- **setup_agent 自产自用**：dev 仓库自己装上 `version_check` hook（之前只把它作为模板分发给下游，自己 commit 不受约束 → 历史上自己反复忘 bump）
  - `.claude/hooks/version_check.py`（从 templates 复制）
  - `.claude/settings.json` 注册 PreToolUse(Bash) → version_check，用系统 `python`（dev 仓库无 .venv）

## [0.11.0] - 2026-05-29

### Added
- `templates/hooks/version_check.py` 新 hook：PreToolUse(Bash) 拦截 `git commit`，staged 改动未含版本号 SoT 文件（`VERSION`/`package.json`/`Cargo.toml`/`pyproject.toml`）则 `exit 2` 阻断 → 把 workflow.md §9「每次 commit 必 bump」从软规则升级为**机制硬强制**。`[skip-version]` / `--amend` / 正在 merge / 无版本号文件 可豁免。**未来所有 Python 项目装 setup_agent 时自动注册**（随 templates/hooks + settings.json 下沉）
- `templates/settings.json` PreToolUse 新增 Bash matcher 注册 version_check.py
- `templates/rules/workflow.md` §9.8「自动强制」：说明 hook 兜底机制 + 历史教训（§9 软规则被忘过多次）

### Changed
- `SKILL.md` Step 3 hook 条件复制：修正非 Python 项目应删**整个 hooks 块**（原文漏列 PreToolUse / PostToolUse，会残留死 hook）；明确 `permissions` 块必须保留
- `SKILL.md` 非 Python 跳过说明 + 模板速查表：补 version_check.py / find-doc / permissions 等丢失/保留项

## [0.10.0] - 2026-05-29

### Added
- `templates/settings.json` 新增 `permissions` 块，下沉「少弹框」黄金组合到所有下游项目：
  - `defaultMode: acceptEdits` — 文件编辑（Write/Edit）默认放行，不再逐个弹框
  - `allow` allowlist — 只读工具（Read/Grep/Glob）+ git 看状态类（status/diff/log/show/branch/fetch）+ ls/cat/pwd
  - `deny` 安全闸口 — 挡不可逆操作（`rm -rf` / `git push --force` / `git reset --hard` / `git clean -f`）+ 敏感文件读取（`.env` / `secrets/**` / `*.key` / `*.pem`），deny 优先级最高，bypass 模式下仍生效
- `SKILL.md` Step 1：settings.json merge 逻辑扩展——除 hooks 外，新增 `permissions.allow/deny` 数组追加去重 + `defaultMode` 仅在用户未设时才写（不覆盖用户已有偏好）
- `SKILL.md` 模板速查表：`settings.json` 行补充 permissions 块说明

### Note
- 下游已有项目不自动获得（permissions 只随**新** `/setup_agent` 安装下沉）；存量项目需手动 merge 或重跑 skill 的 settings 合并步骤
- 白名单设计为「精选起步 + 留白」——常用但因人而异的命令交给权限弹框的「别再问」选项自增长，或 `/fewer-permission-prompts` skill 批量补齐

## [0.9.1] - 2026-05-29

### Changed
- 4 个写文档/轻量类 skill 的 `SKILL.md` frontmatter 加 `model:` 字段（利用官方机制 skill 激活期间临时切模型，结束自动恢复）：
  - `sync-docs` / `summary` → `sonnet`（写文档为主，能力够用速度更快）
  - `todo` / `archive-scan` → `haiku`（轻量追加 / 批量 git mv，无需推理）

### Fixed
- 版本号自打脸 v3：v0.9.0 commit (`4aa57c2`) 写了 CHANGELOG 但漏打 git tag → 本次补打 `v0.9.0` tag；`50edbac` 改 skill 配置时也漏走版本号流程 → 本版补齐

## [0.9.0] - 2026-05-24

### Added
- `templates/VERSION`（初始 `0.1.0`，下游项目无原生版本源时用）
- `templates/CHANGELOG.md`（通用骨架，引用 `rules/workflow.md §9` SemVer 语义，所有下游项目无条件复制）
- `SKILL.md` Step 3：新增"版本号 SoT 条件复制"段（检测 `package.json` / `Cargo.toml` / `pyproject.toml` → 跳过 VERSION 避免双 SoT；CHANGELOG.md 仍统一复制）
- `SKILL.md` Step 3 复制清单 + 模板速查表：新增 VERSION / CHANGELOG.md 两行
- `README.md` 新增"未反哺的上游 hook（为什么不在 templates 里）"段，明列 `cargo_check.py` 等语言/业务专属 hook 不反哺的判断标准
- `doc/3_design/reverse-sync-playbook.md` 新增 §3.1 实战记录（v0.6.0 / v0.7.0 / v0.8.0 三次反哺的 checklist 实例化）+ §3.2 元规则（含"禁止虚构踩坑故事"红线）

### Fixed
- 自打脸 v2：v0.8.0 给 setup_agent 自己装了版本号但**没下沉到 templates**，下游项目装完 `/setup_agent` 仍然没有版本号机制 → 本版闭环

## [0.8.0] - 2026-05-24

### Added
- `VERSION` 文件（单一事实源，符合 workflow.md §9.1）
- `CHANGELOG.md` 本文件
- `SKILL.md` frontmatter `version: 0.8.0` 字段
- `skills/resume/SKILL.md` **Step 5**：用户确认接续后主动建议对话框重命名（避免 `/resume` 默认 session 名 "resume" 无指导性，多 session 并发时无法区分内容）

### Fixed
- 自打脸：setup_agent 之前要求下游用版本号但自己没用 → 本版补齐版本号机制

## [0.7.0] - 2026-05-24（追溯，commit 4b976da）

### Added
- 反哺 5 个通用 hook：`memory_lint.py` / `rule_index_check.py` / `rule_size_check.py` / `find_doc_reminder.py` / `show_state.py`（脱敏简化版）
- `templates/settings.json` 扩展到 6 类 hook 注册段（PreToolUse / PostToolUse / PostCompact / Stop / UserPromptSubmit / SessionStart）
- `templates/rules/modules.md §3.1 §3.2` 从 causis_risk_suite 反哺（协调中枢三块分层 + 提炼共享常量三件套）
- `doc/3_design/sync-from-upstream-playbook.md`（与 reverse-sync-playbook 互为镜像，按业务专属程度分 4 层决定覆盖策略）

### Changed
- `SKILL.md` Step 3 改造：加 Python hook 体系条件复制（基于 Q2 主语言）+ 无 `.venv` fallback + 非 Python 项目跳过说明
- `doc/3_design/reverse-sync-playbook.md §7` 改为引用新 sync-from-upstream playbook 的精简版

## [0.6.0] - 2026-05-24（追溯，commit 9cfa7ae）

### Added
- `templates/hooks/session_snapshot.py`（脱敏简化版 ~150 行，去 tag 逻辑 + 通用版本检测）
- `templates/scripts/archive_scan.py`（通用版直接 cp）
- `templates/settings.json` 加 PostCompact + Stop hook 注册
- `README.md` "Python 依赖（agent 安装前必读）"段
- `doc/3_design/reverse-sync-playbook.md §4` 白名单扩展（加 `templates/hooks/` + `templates/scripts/`）
- `skills/find-doc` + `skills/sync-docs` SKILL.md 末尾加 placeholder 检测与提醒段

## [0.5.0] - 2026-05-24（追溯，commit d73ea5a）

### Added
- 反哺 StratusAgent + causis_risk_suite 经验：
  - `templates/rules/portability.md §4.3-§4.5` 多项可移植性约束
  - `templates/rules/workflow.md §9` 拆细为 §9.1-§9.7（Milestone-bound SemVer 详细版）
  - `templates/rules/meta_rule_design.md`（新建，元规则）
- `README.md` "适合/不适合"诚实段
- OPTIONAL 段落物理裁剪机制（`<!-- OPTIONAL_BEGIN PLATFORM/LANG/SCENARIO -->`）
- `templates/CLAUDE.md §11` doc/ 红线化

### Removed
- `session-tag` skill（过度设计，整目录删 + snapshot/resume 里的 tag 引用清理）

## [0.4.0] - 2026-05-23（追溯，commit fa8c75f）

### Added
- 13 个通用协作 skill：`archive-scan` / `collab` / `debate` / `escalate` / `find-doc` / `git-sync` / `plan` / `resume` / `session-tag` / `snapshot` / `summary` / `sync-docs` / `todo`（**`session-tag` 后于 v0.5.0 删除**）
- setup_agent SKILL.md 加 skill 自检流程

## [0.3.0] - 2026-05-09（追溯，commit 88db438）

### Added
- `templates/hooks/context_warning.py`（ctx-budget 红线 hook — 跨 75/85/95% 阈值预警）
- `templates/CLAUDE.md §10` ctx-budget 信号响应红线

## [0.2.0] - 2026-05-08（追溯，commit 2ed5df2）

### Added
- doc/ 分层引入 acceptance + TODO-INDEX 二分语义（短期 vs 远期 backlog）

## [0.1.0] - 2026-05-01（追溯，commit 7f30c9a）

### Added
- setup_agent skill 骨架初始化（CLAUDE.md / rules / memory junction / doc 基础模板）
