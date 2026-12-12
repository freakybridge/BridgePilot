---
lifecycle: active
validation_status: awaiting_user_acceptance
---

# 普通同步授权与运行目录保留规则

2026-12-13，BP 8.0.0 发布前用户确认并授权本地实施。L，约 90 分钟、12 万 token，最多两名子 Agent（含独立复核）、三轮验证。不执行真实清理、Git 同步、发布、用户安装或下游写入。复用已有 Astra 候选，独立核对本次差异。

- TODO-056：普通 `$git-sync` 默认授权当前仓库所有正常改动和待推送提交，包含多任务、历史及未忽略的新文件。沿用更窄的显式限制，保留冲突、敏感内容和平台边界。平台权限直接申请，常规流程不再请用户重述授权。release 的授权和范围不变。
- TODO-057：仅用户决定保留，仅匹配 `.runtime/` 第一层 `keep-` 前缀的文件和目录，其他条目纳入清理，不通过嵌套名或参数扩张保留。用户已指定 config、download 改为 keep-config、keep-download。迁移不覆盖、预览不写入、失败可恢复，保留原有路径与权限安全边界、.build 和 .deps 规则。

主对话负责 Forge 公共规则、清理、迁移、受管投影和验证。实施 Agent 仅负责 BP 私有路径及入口，复用 core 迁移接口。独立复核者核对实际差异。公共能力随 Forge 投影，BP 私有逻辑不分发。按同一未发布组合核对包版本与 CHANGELOG。验收包括普通同步与发布分离、隔离目录预览及删除对照、旧路径迁移与冲突、锁定构建和镜像一致性。

## 2026-12-13 本地交付

- 普通同步的范围与平台申请规则写入公共 AGENTS 和 git-sync。预检从本地推送目标生成 push_ahead、push_behind、push_review_range。工作区干净而有未推送提交时仍须审阅。普通整仓入口不能满足用户明确的局部限制时阻断，不转用发布。
- cleanup 使用 `runtime-keep-prefix-v1`。按平台路径比较方式识别第一层前缀，Windows 不分大小写。批量入口必须同时核对项目 Skill 和工具能力，旧项目跳过并报告。普通 `--keep` 无法额外保留运行目录，权限跳过须另有拒绝访问的依据。
- 下游通过 template_sync 计划及最后一步事务移动目录。BP 工厂源码根和私有工作区使用新版 BP 的单独预览与迁移，安装 home 通过 install 处理。目录身份绑定到安装恢复日志，恢复时拒绝同名替换。旧档案恢复和 Unknown 核销须保留原 core，步骤见 [安装说明](../../../INSTALL.md#旧版运行目录升级)。
- 维持未发布 BP 8.0.0、Forge 25.0.0。首层保留及路径契约不兼容，core 12.1.0 → 13.0.0，workflow 0.20.0 → 0.21.0，factory 0.16.0 → 0.17.0。用户级配置、机器身份与同步配置采用新布局，install 0.13.1 → 0.14.0、storage 0.1.2 → 0.2.0、transfer 0.1.1 → 0.2.0、orchestrator 0.21.1 → 0.22.0。以上起点为改造前本地候选。原生 Cargo.lock、公共生成文件、工厂投影和 CHANGELOG 已更新。

## 验证证据

两名 Agent 分别实施私有路径和独立复核。两轮验证，按原预算执行，token 未实测。独立复核指出待推送历史、旧档案恢复、旧下游、目录替换及枚举权限五项问题，修正后静态复核未见剩余阻断。首次以同号不同内容的 8.0.0 安装包试验，版本复用保护阻断。改用本地提交 `310120ab` 归档源码构建 7.0.0.7000 作为升级起点，未修改版本门禁。

| 场景 | 隔离执行结果 |
|---|---|
| 普通同步 | `git-sync --preflight` 在离线样本返回 clean、push_ahead=1、diff_review_required=true、remote_state=not_fetched。索引摘要未变，无实际提交和推送。 |
| 首层筛选 | 工厂 cleanup --dry-run 快照不变。保留配置、下载、用户目录、独立文件、含方括号路径和大写前缀。执行删除样本内 6 个文件及 3 个目录，包含嵌套 keep- 文件和非成品构建缓存。依赖及明确成品完好，复查无待删项。未授权的运行目录保留参数及新旧目录冲突均阻断。 |
| Windows Junction | 未标记链接按 remove_link_only 只删除链接，已标记链接及目标内容完好。旧配置路径是链接时阻断。 |
| 模拟下游 | 在临时 Git 样本上执行 project-sync。零写入计划含两项移动。缺风险确认及输入变化分别阻断，重新规划再应用通过，复查无待改项，新工具具备前缀能力。 |
| 工厂与 BP 安装 | 工厂样本用本地受管二进制及收据迁移成功。7.0.0.7000 工作区未迁移时拒绝新版 init 和安装。预览不写，迁移后机器标识文件、下载内容和 home 工作区绑定摘要相同，空目录保留，重复迁移零写入，launcher 返回 0.22.0 组件。全新隔离 home 中 project-list 和四个私有入口安装检查通过。 |
| 中断与恢复 | 占用旧下载文件使安装改名中断，已移动的配置回退。替换下载目录后 install-recover 拒绝且日志保留，恢复原目录后返回 installation_commit_recovered，原文件校验通过。 |

执行 `cargo check --locked --offline --manifest-path Cargo.toml --target-dir .build/bridgeforge/check-target --workspace --all-targets`、INSTALL 中受管工厂准备及 BP release 配置锁定离线构建。template-standard、manifest、factory-version、build-assets 只读检查通过，工厂复用三件工具。公共 CLI baseline 为 clean，指令来源、Skill 元数据、目录结构和 TODO 校验无错误。BP versions 与 self-test 通过，git diff --check 通过。

实际项目只运行 runtime-preview，仍有 config、download 两项待迁移。真实工作区、用户级安装及下游均未写入。未实测真实同步中的 Agent 提问与平台审批、ACL 拒绝枚举、真实 GitLab 认证、非 Windows 系统及真实在途档案恢复。未发布、未执行人工验收。
