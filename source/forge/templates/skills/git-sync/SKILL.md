---
name: git-sync
description: 普通模式同步全部正常改动和待推提交。release 复用同一流程发布现有版本与成品。两种模式均不构建。
user_invocable: true
argument: 可选 release
---

# git-sync

显式调用 `$git-sync` 授权获取更新、安全快进、提交指定仓库全部正常改动并推送全部待推提交，包括已暂存、未暂存、删除、未忽略的新文件及其他任务留下的正常改动，无需再确认。普通模式不打标签、不发布。`$git-sync release` 另授权按[发布流程](references/release.md)创建标签和 Release，先核实发布范围。沿用用户指定的文件、分支及只读限制，咨询不执行。

主对话直接用 Git 原生命令。两种模式都不改版本、不构建、不测试、不安装。原生 Hook 和项目保护必须保留，若必经入口会构建、测试或安装则停止并报告，不能绕过。首次使用、审批及恢复见[权限与故障](references/runtime-context.md)。

## 一次预检

1. 集中核实真实根、作者、锁与进行中操作、`git symbolic-ref --quiet HEAD`、`git for-each-ref` 的 upstream 和 push 各自的 remotename、remoteref。核对 `git remote get-url --all` 与 `--push --all` 的唯一端点、身份、重写、额外 refspec、镜像和随推标签。推送引用缺失时仅按一致的明确同名约定处理。含凭据、冲突、目标不明、合并或变基未结束时停止。
2. 用 `git status --porcelain=v2 --branch -uall` 区分工作区与历史。只获取确认的分支 `git fetch --no-tags <remote> refs/heads/<branch>`，固定 FETCH_HEAD。获取和推送端点及分支相同时复用该基线，否则用 `git ls-remote` 单独核对实际推送端。基线不一致或分叉时停止。仅落后且可无损保留索引和工作区时用 `git merge --ff-only <远端提交>`，复查受影响状态。
3. 复核分支与 HEAD 未变。工作区和索引干净且 HEAD 与实际目标一致，普通同步直接结束，发布仍核对标签和页面。干净且仅领先则直接审阅待推历史。按需用 `git diff`、`git diff --cached` 和文件读取审阅变化。逐个审阅全部待推提交，含合并各父差异，首次推送覆盖完整历史。复用本轮相同 Git 对象已审内容，补查新差异。核对删除、改名、新文件、分阶段暂存、子模块、忽略及私密路径，不打印机密或强加忽略文件。

## 有变化才写入

4. 发布先完成发布准备。需提交时全量从根运行 `git add -A -- .`，受限范围按[选定文件](references/release.md#只提交选定文件)处理。对照已审内容核对实际索引，使用 Git 原生差异、blob 和树，无需另算全仓摘要。空差异跳过提交。执行项目 `guard_writes.exe staged`，位置见 INSTALL，默认 `.deps/bridgeforge/bin/`。全量用 `git write-tree` 固定已审树。复核基线、索引及工作区未变，用 `git commit -F <文件>` 提交，说明可由原生编辑工具写入已忽略的 `.runtime/`。核对实际树、父提交与选集。
5. 需要推送时固定完整 HEAD，执行 `guard_writes.exe outgoing --base <远端提交或 empty> --head <提交>` 覆盖全部待推历史。推前复核 HEAD、端点和实际远端分支。远端等于拟推提交则不推，其他漂移停止并重新核对。仅快进推送 `git -c push.followTags=false push <remote> <提交>:refs/heads/<branch>`，以 `git ls-remote --refs` 读回。不强推，不隐式推标签。工具缺失、检查失败、越界或意外变更均停止。
6. 同轮只做一次公共流程。普通同步简报实际操作、远端核对及剩余改动。发布确认源码到达后接续发布步骤。同轮验收只合并汇报，不重复执行。
