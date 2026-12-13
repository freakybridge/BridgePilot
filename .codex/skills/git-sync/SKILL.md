---
name: git-sync
description: 显式调用普通模式即授权全仓提交推送，不重复确认。release 使用项目当前版本构建、推送和正式发布。
user_invocable: true
argument: 可选 release
---

# git-sync

用户显式调用 `$git-sync` 即授权对本轮指定仓库执行普通同步，默认包括获取远端更新、安全快进、提交当前仓库全部正常改动并连同已有待推送提交推送到配置的目标分支。已暂存、未暂存、删除及未被忽略的新文件都在范围内，跨任务、跨会话、历史遗留或非本 Agent 的改动无需再问是否一起同步。普通模式不升版、不打标签、不发布。

显式调用 `$git-sync release` 即授权按该项目的正式发布流程构建、提交、推送、创建标签和 Release。沿用用户指定的文件、分支及只读等限制；仅询问用法或提及命令时不执行。

主对话直接用 Git 原生命令执行。发布同时读取[发布流程](references/release.md)。BP 批量调用逐仓继承该次授权，单仓流程相同。平台审批和首次使用、冲突、恢复见[权限与故障](references/runtime-context.md)。

## 固定范围和目标

1. 核对真实 Git 根、当前分支、作者、上游、实际 push 远端及目标分支。用 `git symbolic-ref --quiet HEAD` 和 `git for-each-ref` 的 `%(upstream:remotename)`、`%(upstream:remoteref)`、`%(push:remotename)`、`%(push:remoteref)` 核对实际配置。无唯一推送引用时仅在项目约定明确且与配置一致时采用同名分支。检查 `git remote get-url --all` 和 `--push --all` 解析后的唯一端点，核实身份、重写、额外 refspec、镜像或随推标签设置。目标冲突、不明、URL 含凭据、锁定或仍在 merge/rebase 时停止受影响操作。
2. 用 `git status --porcelain=v2 -uall`、`git diff`、`git diff --cached` 和必要的文件读取审阅内容，包括删除、改名、未跟踪文件、分阶段暂存和子模块。保留无关改动和用户限制。核对忽略规则、私密文件和待发历史。不得打印机密正文，不能强加忽略文件。
3. 只获取已确认分支，`git fetch --no-tags <remote> refs/heads/<branch>`。固定 `FETCH_HEAD`，另用 `git ls-remote` 核对实际推送端点上的分支。快进前确认不会破坏暂存和工作区。仅落后时 `git merge --ff-only <远端提交>`，再检查；已领先时保留待推提交；分叉、冲突或远端状态不明时停止。空仓新分支按首次使用规则处理。
4. 即使工作区干净也逐个审阅从实际远端基线到本地 HEAD 的全部待推提交，含合并各父差异。复核没有越出用户范围的历史。首次推送覆盖完整可达历史。发布范围有歧义时按发布流程先厘清。

## 提交与推送

5. 普通全量同步从仓库根执行 `git add -A -- .`。限制范围时按发布流程中的文件选择方法。对照审阅内容重查暂存差异，使用当前项目 `guard_writes.exe staged` 核验暂存路径和内容，程序位置见项目 INSTALL，默认 `.deps/bridgeforge/bin/`。全量提交前用 `git write-tree` 固定实际已审树，检查暂存内容、工作区和基线未变。无变化跳过提交。自行拟定符合项目约定的说明，必要时通过原生文件编辑工具写入已忽略的 `.runtime/`，全量使用 `git commit -F <文件>`，部分提交增加已核实的 `--only` 选集。禁止跳过原生 Hook。
6. 核对实际提交树、父提交与选定差异。发布在此处完成指定提交的隔离构建和发布前检查。固定提交全长 ID，运行 `guard_writes.exe outgoing --base <远端提交或 empty> --head <提交>`，覆盖新提交和此前所有未推历史。检查失败、工具缺失、意外变更、目标或端点漂移时停止。不可凭 Agent 审阅绕过保护。
7. 推送前重新查询远端分支并核对本地 HEAD。相同则不推，正常快进用 `git -c push.followTags=false push <remote> <提交>:refs/heads/<branch>`，只推这一条引用。严禁强推、全量引用推送或隐式发布。再以实际目标的 `git ls-remote --refs` 核实提交。结果未知时先读回核实，不能直接重发。
8. 普通同步报告快进、提交、推送、远端核对、当前脏改动和未完成项即可。正式发布在确认源码已到远端后继续执行发布流程。同步过程中不自动清理工作区、安装工具、重写历史或替用户修改身份。
