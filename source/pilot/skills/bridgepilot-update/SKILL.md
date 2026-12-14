---
name: bridgepilot-update
description: 更新本机 BP，统一用户级 AGENTS.md，默认启用每 15 分钟一次的 Memory 共享，并升级已接入 BF 的下游。首次共享需授权。支持指定项目和只读预览，不提交或发布。
user_invocable: true
argument: 可选 --dry-run，可重复 --project <项目名、绝对路径或完整仓库地址>
---

# 批量升级

仅在明确要求升级时写入。未指定目标时处理全部符合条件的本机下游。把自然语言指定的每个名称、绝对路径或无凭据地址保留为一个 `--project`，包括重复传参的情形。空参数、未知参数或无法确定原始意图时停止，禁止退回全量。仅在主对话操作，不修改业务代码，不停用项目保护。

## 自身优先

1. 保留原始限制。用户根取 `CODEX_HOME`，未设置时取 `%USERPROFILE%\.codex`，必须为绝对路径。唯一工作根为 `<用户根>\bridgeforge\source`。拒绝目录联接、符号链接、嵌套在其他仓库中或被其他文件占用的路径。只认官方 `https://github.com/freakybridge/BridgePilot.git`。不得使用开发仓或旧检出代替。
2. 正常升级缺少工作根时，核对 Git 解析后的官方 URL，按需创建 `bridgeforge`，用 `git clone --branch main https://github.com/freakybridge/BridgePilot.git <工作根>` 全新获取源码。已有检出先核实真实 Git 根、唯一官方 origin、干净 main，再只获取 main 并安全快进。按该根 INSTALL.md“BP 批量维护”固定 `HEAD = origin/main`，锁定构建 BP。执行 `bridgepilot-maintenance.exe install --dry-run`，按下文传达选择后使用最新预览参数执行 `install --apply <fingerprint>`、`install --check` 和 `source --check`。重读新版 Skill，进入第 4 步。失败停止依赖写入，不覆盖冲突目录，不 reset 或 stash。
3. `--dry-run` 全程只读，不联网、不构建或创建目录。新根缺失时报告将从官方 main 重建、旧目录待验证和未检查范围。存在时只用就绪的本地工具预览，报告本地提交及远端未核实。

## 原生发现

4. **先核实本次使用的工作根。** 从旧版更新流程接续时，若仍在旧根，先退出旧目录，保留原始请求，从第 1 步在新位置完成引导。不得在旧根继续选仓。已在新根完成引导时直接调用 Codex 的 `list_projects`，按专用根 INSTALL.md 的“原生项目发现”展开本机 Git 根，每个根传一个 `--candidate` 并按顺序配对 `--label`。用专用根的 `.build/bridgepilot/cargo/release/bridgepilot-maintenance.exe targets` 和原始限制选仓。列表不可用时停止，不能用旧名单、其他会话或扫描磁盘替代。列表为空、无合格下游、无变更分别报告。
5. 报告 `rejected` 和所有未匹配原因。只升级 `matched`。同名、多根或多副本不任选，请用户指定唯一实际根，保留其他限制后重新选仓。显式指定的未接入项目须另获首次安装授权，冲突不覆盖。指定范围没有合格目标时停止后续写入，说明已做的自身更新。默认全量无目标时仍可维护本机 BF。固定本批选择、项目身份和 `batch_hash`。
6. 读取固定来源的 `source/forge/templates/maintenance/bridgeforge-codex/MAINTENANCE.md`。正常升级按 INSTALL 锁定构建 BF 一次，全批复用同一份 `.build/bridgeforge/cargo/release/install.exe` 及同批工具。构建失败停止。用户级应用前和每仓写入前重新获取原生列表，以原选择和 `--expect <batch_hash>` 重跑 `targets`。批次变化时停止并说明差异，不能沿用旧清单、重做已完成项或自动纳入新增目标。

## BF 用户级环境（每批一次）

新旧入口都必须先完成上述原生发现。指定单仓、版本一致或下游安装完整时也要执行本节，不放进逐仓循环。

每批用 `source/forge/installer/user-agents.md` 统一当前用户的 `<CODEX_HOME>/AGENTS.md`。缺失时创建，内容不同时直接整份覆盖，包括空文件和个人修改，不另行确认或备份。内容一致时不重写。其他个人配置保持不变。

7. 核实当前用户和用户根，执行 `install.exe --user --replace-preferences --dry-run`，核对偏好、工具、退役清单和指纹。只读模式只报告计划。正常升级有变更或本次选择时执行 `install.exe --user --replace-preferences --apply <fingerprint>`，随后即使无变更也执行 `install.exe --user --replace-preferences --check`。
8. **默认开启 Memory，每批一次。** 即使无下游、文件无变化也按 专用源码根 INSTALL.md“开启共享” 运行 `bridgepilot-maintenance.exe memory --dry-run`。只读模式到此为止，缺少同批工具时报告未检查。正常升级按以下规则执行。
   - 首次或仅授权手动同步时，根据已确认信息或 `gh api user --jq .login` 建议私有仓库。一次说清目标、两代原生 Memory 可共享文件的双向传输及每 15 分钟运行，取得本机授权后执行 `memory --owner OWNER --accept-share`。有效授权不重复问。仓库缺失不擅自创建。
   - 已自动授权或已授权且有匹配任务时直接执行 `memory`。明确关闭时保持关闭。绑定异常、任务不符、未授权或冲突时保留现场，按安装说明处理，不代选冲突、不覆盖任务。
   - 用 `memory --check` 复核。分别报告授权、同步、任务及最近一次后台成功时间。未就绪时不能报告共享成功，继续独立项目。
9. 在新根运行 `bridgepilot-maintenance.exe source --dry-run`。仅在正常升级且新根的 BP 与 BF 均已验证可用、明确预览到旧检出后才执行 `source --apply <fingerprint>`，再以 `source --dry-run` 确认零遗留。只退役旧检出，不复制或合并。异常或失败保留现场、报告具体原因和未完成项，继续不依赖该缺口的项目。不要手工强删。

## 历史资产处理

BP 自身、BF 用户级和每个 BF 项目分别调用各自的 CLI。升级默认清理已淘汰的骨架原版资产。BP 和 BF 用户级安装不保存恢复副本，写入前说明旧副本也将按校验结果退役。项目备份策略不变。直接使用 CLI 返回的删除清单，不调查引用关系，不手工删除，不调用普通 cleanup。只读请求只展示结果。

- 仅对 `review` 中有修改或无法确认原版的候选项询问。BP 返回相对路径列表，BF 返回相对路径和原因。路径以 `~/` 开头表示用户主目录。按目标合并重复项和配对文件，说明影响，仅问“退役 / 保留”。未答保留并报告待处理。同批已答的不重问，下次升级重新询问。原地保留在 `.runtime/` 下的产物仍可能被日常清理。
- 将本次答案逐项原样传为 `--retire <相对路径>` 或 `--preserve <相对路径>`。重新预览，BF 的 `evidence` 变化或出现新问题时放弃旧选择。用同样参数和最新指纹应用，`--check` 去掉选择。只读复查重新列出的本批保留项按应用结果汇报。
- 分开报告 `install_status` 和 `cleanup_status`。BF 的 `changes` 中 `action=retire` 为删除清单，`reason=obsolete` 表示已淘汰原版，`approved` 表示本批确认。列出退役的旧副本、空目录和 `moves` 中标记 `link=true` 的失效联接。汇报保留、未答及受阻项。阻塞项不提供强删选项。安装为 `current` 仍可能有清理待办，`pending`、失败、复查出现新项均不得报全部完成。

## 逐项目升级

10. 每个项目执行前按第 6 步复查，核实此仓项目指令和可写范围。仅处理两次都为 `matched`、仓库及路径相同的项目。检查固定源码提交、目标 Git 根、推送端点及并发修改，读取该项目的 AGENTS、INSTALL 和本机现状。
11. 从 BP 源码根运行 `.build/bridgeforge/cargo/release/install.exe --project <目标根> --dry-run`，按上节处理返回结果。禁止对工厂运行下游升级。保护项目专区、私有 Skill、业务 Hook、业务改动、文档和原生 Memory。
12. 正常升级无缺口时，复查身份、来源和范围，以同一入口执行 `--apply <fingerprint>`。随后使用 `--check` 核对受管文件，报告 CLI 返回的备份和未完成项。不修改发布规则，不手工覆盖。
13. 单项失败保留现场，继续独立项目。分别汇报 BP、BF 用户级和逐仓的版本、安装变更、工具路径、校验、偏好更新结果、同步状态、自动与人工退役、保留及原因、未决、受阻、项目备份和回滚结果。旧入口仍写回或有未核实项时不能报告全部成功。升级不触发发布。
