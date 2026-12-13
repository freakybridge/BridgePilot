---
name: cleanup
description: 仅保留 .runtime 第一层 keep- 文件和目录、依赖与当前构建成品，清理其余运行及构建产物。preview 只读。
user_invocable: true
argument: 可选 preview，只读查看清理范围
---

# cleanup

显式调用即授权清理当前项目的约定范围，不逐项重复确认。`preview` 只读，不随后自动执行删除。只处理当前项目，不安装升级工具，不提交、推送或发布。

`.runtime/` 仅保留第一层名称以 `keep-` 开头的文件和目录，目录内全部保留。其他第一层条目全部纳入清理，嵌套的 `keep-` 不生效。只有用户能决定保留项，已指定 `keep-config/`、`keep-download/`。未经指定不得自行标记、搬入保留目录或用 `--keep` 放行运行资料。发现旧 config、download 目录时先报告待迁移，清理本身不迁移。

`.deps/` 全部保留。`.build/` 仅保留当前使用的程序、必需 DLL/资源和对应收据。三根以外内容不参与。

1. 读取项目 AGENTS / INSTALL，核对真实 Git 根、当前构建/启动/发布入口及现有成品；Python 项目同时检查虚拟环境 `pyvenv.cfg` 的解释器位置。仅从当前原生配置和实际调用链确定完整保留清单，不照抄历史路径，不按时间猜当前版本。
2. `.build/` 中每个必需成品、资源目录、项目 Hook、依赖及收据使用精确项目相对路径；目录保留只用于需要完整保留的应用包或依赖，不泛化为整个 `.build`、工具目录或编译目录。来源不清时停止受影响清理并报告具体缺口。
3. 只用项目安装的 `.deps/bridgeforge/bin/cleanup.exe`，工厂自用 `.build/bridgeforge/bin/cleanup.exe`。先执行 `--root <真实根> --products-reviewed --evidence <依据文件> --keep <成品路径> --dry-run`。`--evidence` 和 `--keep` 均可重复，使用项目相对路径。无额外成品时省略 `--keep`。工具缺失或无法核实来源时不做删除。
4. 核对完整预览、保留项、目录链接、待删数量和权限缺口。`preview` 到此结束。实际清理用同一组参数将 `--dry-run` 替换为 `--apply <fingerprint>`。输入变化须重新预览，不能复用旧指纹。`.build/` 中会自动保护本程序、同目录写入保护和工具摘要。其他包括 BP 维护工具及 BF 构建成品按当前调用链精确列入。
5. 仅删除已核实 Junction 链接本身，绝不进入其目标。未知 reparse、目录 symlink、卷挂载点、输入漂移或占用必须停止。不要杀进程、改 ACL、用 Shell 递归删除或切换旧清理器。
6. 工具跳过无权限项并保留必要父目录。汇总报告 `preview`、`completed`、`partial` 或 `blocked`，区分预览和实删，分别列出文件、目录、链接数量及阻点。列全跳过路径与原因，提示“以下条目因权限不足未处理，请手动删除”。有跳过项时不得称为全部成功。

$ARGUMENTS
