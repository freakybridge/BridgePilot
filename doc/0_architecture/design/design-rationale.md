# BP 与 BF 的职责边界

BP 负责一批项目的选择和执行顺序，BF 负责一个项目的公共开发规则。个人名单只有仓库地址，本机路径随每次操作重新匹配。登记不代表写入授权。没有常驻总管、任务数据库、对话接管或跨项目事务。

| 工作 | 谁负责 | 判断依据 |
|---|---|---|
| 需求、计划、分发、文档、版本解释 | Agent 与 Codex 原生能力 | 用户要求、项目 AGENTS、当前 Skill、实际文件 |
| 版本控制和正式发布 | Git、项目构建入口、GitHub 或 GitLab | 提交树、远端引用、发布正文和附件 |
| 自动拦截、批量选仓、文件替换和删除 | 本地受管 Rust 程序 | 身份、摘要、锁和实际文件内容 |
| 多电脑共享 | 已授权的用户级同步程序 | 私有仓库 ID、上次已验证提交、原始文件字节 |

保留确定性检查能防止错误仓库、越界写入和部分误删。Skill 能直接表达项目差异与恢复判断，但 Agent 仍可能漏步。正式发布要求核对真实提交和平台结果，不能把脚本模拟或本地编译当作发布凭证。

## 维护位置

- [源码与调用关系](source-workspace.md)列出全部程序。公共内容维护在 `source/forge/templates/`，工厂自用由安装器投影，项目定制保留在项目侧。
- [安装事务](codex-project-sync.md)规定如何保护现有项目。[原生指令](codex-native-instruction-architecture.md)说明公开入口、内部流程与个人偏好的来源。
- [版本](package-version-lifecycle.md)、[产物](artifact-layout.md)、[Memory](codex-native-memory-sync.md)分别使用自己的事实来源。发布、个人安装、真实下游和后台同步各自需要对应授权。
- 版本 8 的本地进度和实测限制见[重构记录](../../1_delivery/bp-bf-refactor/requirements_2026-12-13_architecture.md)。
