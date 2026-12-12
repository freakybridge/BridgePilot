# Template-only 骨架更新

以产品 Template 和预编译公共工具生成零写计划。旧项目合同、版本配置、账本及骨架身份戳均已退役，不读取它们决定更新政策，也不建立替代载体。

Forge 项目 Skill 默认安装到 `.codex/skills/`。旧 `.agents/skills/` 中仅精确登记并有正式历史哈希证明的 Forge 文件进入迁移；旧别名的存在与缺失、新目标、备份和退役均绑定 aggregate fingerprint。自定义 Skill、额外文件及本地修改保留；同名未知目标或旧文件修改阻断该项目，不整目录覆盖。成功后仅移除已迁移文件的空父目录。该迁移含退役，不能使用身份恢复模式绕过 pending release guard。

`project-sync --project-root <项目根> --template-root <已验证产品根> --mode update` 输出 aggregate_fingerprint、safe、risk、retired、gaps、blockers。未知额外 JSON 阻断并保留现场；已知退役文件按精确路径和原字节列出风险计划。项目原生 handler、AGENTS 项目区、业务 Skill 和独立 Git Hook 保持项目所有。旧 Forge pre-commit 连同扩展原样备份后退出活动路径。

安装同时部署并验证项目发布入口。已有 `Cargo.toml` 中的原生发布声明和项目规则必须保留；首次缺入口时，主对话从 INSTALL、原生版本文件、实际 push 目标及已有构建入口整理一次明确的发布规则，作为内部 `--release-spec <本次输入>` 传入计划和 apply。规则只引用原生版本来源，不保存版本值或账本；未知构建／产物范围在安装阶段确认，不等到 release 才补配置。

内部输入使用严格 JSON 对象，包含 `schema=1`、`product`、`repository`、可选 `gitlab_origin`（明确 scheme/host/port）、`version_file`、`changelog`、`tag_prefix` 和 `build`（项目原生 argv 数组的数组）。通用下游驱动按配方构建并发布标签和说明，源码由平台提供，额外附件为零。旧配方中的 `include` 和 `artifacts` 可原样保留，新配方可省略。最终规则归入项目 Cargo metadata。

受管驱动由已准备公共 CLI 字节复用，安装到 `.build/project-release/bin/`，无需每仓重复编译。入口及收据必须出现在计划精确写集并参与指纹；不能只写注册而缺程序。缺规则、未知归属、自定义入口冲突或目标不匹配时保留并报告缺口，不输出整体安装成功。无差异只核验，不重写相同文件或恢复副本。

GitLab 身份必须来自已核实实例，不能把所有非 GitHub 远端猜为 GitLab。发布 API 认证使用同主机的 `GITLAB_ORIGIN` / `GITLAB_TOKEN`，或项目忽略目录 `.runtime/keep-config/bridgeforge-gitlab-auth.json` 的 `origin` / `token`；不在命令参数、源码或收据中写令牌。凭据设置与发布结果不能由安装静态就绪代替。

Apply 返回根入口并使用 transaction.md。终态 `.codex` 递归 JSON 集合严格为 hooks.json；不写骨架版本戳。

升级计划中的 `runtime_moves` 列出旧配置和下载目录的原位改名。核对项目自有读写路径及恢复入口，先更新清理工具，按风险计划执行。新旧同名目标并存时保留现场，不合并或覆盖。迁移后禁止使用缺少 `runtime-keep-prefix-v1` 的旧工具执行清理。
