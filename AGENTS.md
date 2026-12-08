# StarRailSimulator

StarRailSimulator 是一款采用 Rust + Tauri 的 Windows《崩坏：星穹铁道》离线战斗模拟器。项目目标是通过全局角色配置管理配装并逐回合模拟战斗，后续将加入打法搜索和全队 DPR（每轮伤害）优化。

## 文档索引

项目规范放在 `docs/`，HTML 汇报放在 `html_report/`。按当前任务查阅对应文档：

| 任务 | 文档 |
| --- | --- |
| 编写、修改或审核项目代码 | 遵循 [代码规范](docs/coding-standards.md)。 |
| 决定代码落点、拆分文件、组织测试或提交改动 | 遵循 [项目开发规范](docs/project-standards.md)，尤其是规模上限和遗留文件的「只减不增」规则。 |
| 整理现有代码结构、拆分超限文件 | 按 [项目整理规划](docs/refactor-plan.md) 的阶段执行，并更新其中的进度表。 |
| 设计或修改任何用户可见的前端界面 | 遵循 [前端设计规范](docs/design.md)。 |
| 了解技术栈、全局角色配置、战斗与优化器的设计方向 | 查阅 [技术选型调研](docs/technology-research.md)。 |
| 查看开发顺序、当前进度或验收里程碑 | 打开 [开发路线图 HTML 汇报](html_report/01_开发路线图/index.html)。 |
| 修改里程碑、实现相关工作或新增 HTML 汇报 | 遵循下方的同步要求和 [HTML 汇报维护说明](html_report/README.md)。 |

## 功能变更提交与打包

- 每次完成新增功能或功能修复后，必须创建 Git 提交，并基于该提交运行 `npm.cmd run desktop:build`，生成新的 Windows x64 Release `.exe`。
- 确认本次构建产出了 `target/x86_64-pc-windows-msvc/release/star-rail-simulator.exe`，并在交付时提供提交哈希和可执行文件路径。

## HTML 汇报

- 每份汇报放在 `html_report/` 下的独立目录，按创建顺序命名为 `01_名字`、`02_名字`、`03_名字`……已有汇报沿用原编号，更新路线图不另起一份。
- 汇报遵循项目代码与设计规范。页面入口、可复用组件、样式和素材分开组织，数据与展示分离；汇报应可在本地离线打开。
- 任何涉及里程碑的改动，都在同一变更中更新 [路线图源文档](docs/roadmap.md) 的进展、状态、验收项和验证证据（按实际进展填写），重新生成 HTML 汇报并运行一致性检查。仅完成实现时标为「待验收」；有完整验收证据后才标为「已验收」。
