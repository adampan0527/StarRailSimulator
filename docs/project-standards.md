# 项目开发规范

本规范约束目录结构、文件与模块的规模、代码落点、测试组织和开发流程。目标是让任何维护者（包括 AI 助手）只读少量文件就能定位并修改一条规则。具体写法见 [代码规范](coding-standards.md)，构建步骤见 [开发与构建说明](development.md)。

## 核心原则

1. **一个文件只回答一个问题。** 文件名能说明它负责什么；打开文件后不需要跳到上万行之外才能理解一段逻辑。
2. **按业务能力拆分，而不是按时间或批次拆分。** 新代码按「角色 / 敌人 / 结算阶段 / 页面功能」落位，不按「第 N 批导入」「M03 里程碑」命名。
3. **单个实体的特例进入它自己的模块。** 共享流程只保留分发和通用规则，不内联某个角色或敌人的专属分支。
4. **规模有上限，存量只减不增。** 超限文件进入遗留清单，后续改动只能让它变小。
5. **读取成本是设计约束。** 改动一条规则所需阅读的代码量，应与规则本身的复杂度相称。

## 目录结构与职责

| 路径 | 职责 | 不应放入 |
| --- | --- | --- |
| `crates/battle-core/` | 纯 Rust 战斗核心：契约、行动推进、伤害结算、角色与敌人机制、DPR 分析 | Tauri、文件系统、网络、数据库访问 |
| `crates/battle-core/data/` | 编译期内置的生成数据（如 `enemy-combat-4.7.0.json`） | 手写逻辑、手工修补（修补放导入脚本） |
| `crates/battle-core/fixtures/` | 回放与测试用的输入夹具 | 生产数据 |
| `crates/profiles/` | 全局角色档案、库存与存档读写 | 战斗公式 |
| `src-tauri/src/` | Tauri 命令、事件、后台任务和应用层适配 | 战斗规则、属性计算 |
| `src/<feature>/` | 按页面功能组织的 React 组件、功能客户端、样式和纯逻辑 | 战斗判定、持久化协议细节 |
| `contracts/` | 跨边界 JSON Schema 与示例 | 实现代码 |
| `scripts/` | 数据下载、导入、构建前准备脚本 | 运行时代码 |
| `tests/` | 前端与脚本的 Node 测试（`*.test.mjs`） | Rust 测试 |
| `docs/` | 规范、设计决策、里程碑记录和角色机制说明 | 生成的大体积数据（应放 `.m03-data/` 或对应 `data/`） |
| `html_report/` | 离线 HTML 汇报，见 [维护说明](../html_report/README.md) | 手改的生成页面 |

新增顶层目录或新 crate 前，先在本文件补充职责说明。拆 crate 的条件见 [代码规范 · 模块边界](coding-standards.md#模块边界)。

### 战斗核心内部结构

`crates/battle-core/src/battle/` 采用「父文件 + 同名目录」的模块布局（`battle.rs` + `battle/`，不使用 `mod.rs`）。新增或拆分模块沿用该写法。标准结构如下。

```text
battle.rs                 Battle 状态定义、对外入口、子模块声明
battle/
  setup.rs                开战构建
  turn/ …                 行动轴推进、回合开始/结束、额外回合
  attack/ …               命中构造、伤害结算流程、削韧与击破、追加攻击（纯公式在 crate::damage）
  status/ …               增益、减益、持续伤害、护盾与治疗
  official.rs             角色分发：注册表与通用接口（只做分发）
  official/<角色>.rs      单个角色的常量、状态和机制
  official/<角色>/tests.rs
  enemy.rs                敌人分发：目录加载、通用运行时状态
  enemy/catalog.rs        生成数据的反序列化与查询
  enemy/<阵营或家族>/<敌人>.rs   单个敌人或敌人家族的技能、AI 与被动
  analysis/ …             DPR 与最速通关搜索
```

单个实体（角色或敌人）的常量、状态、技能处理和测试放在同一个模块及其同名目录中。实体模块超过上限时，拆为 `<实体>.rs` + `<实体>/<机制>.rs`。

## 规模上限

行数按物理行计算（含空行与注释）。「建议」是常规目标；「上限」是硬性门槛，超过即必须拆分后才能继续往里加代码。

| 类型 | 建议 | 上限 |
| --- | --- | --- |
| Rust 生产源码文件 | ≤ 500 | 800 |
| Rust 测试文件 | ≤ 600 | 1000 |
| TS 纯逻辑 / 客户端模块 | ≤ 300 | 500 |
| TSX 组件文件 | ≤ 250 | 400 |
| CSS 文件 | ≤ 300 | 500 |
| Node 脚本（`scripts/`） | ≤ 300 | 500 |
| 规范类 Markdown | ≤ 300 | 600 |
| 记录、证据类 Markdown | ≤ 600 | 1000 |

| 单元 | 建议 | 上限 |
| --- | --- | --- |
| 函数 / 方法 | ≤ 60 行 | 120 行 |
| 单个 `match` 分支体 | ≤ 10 行 | 20 行，超过就提取成函数 |
| 按实体（角色、敌人、技能 ID）分支的 `match` | 每个分支一行分发 | 不允许在分支内写机制 |
| 嵌套深度 | ≤ 3 层 | 4 层 |
| 函数参数 | ≤ 5 个 | 7 个，超过用结构体收拢 |
| 单个枚举定义 | ≤ 40 个变体 | 超过时按家族拆成嵌套枚举 |

**豁免**：生成数据（`data/*.json`、`docs/m03-coverage.json`）、锁文件、生成的 HTML、`src-tauri/third-party/` 与 `src-tauri/gen/`。豁免文件不得手写逻辑。

## 超限文件的处理

超过上限的文件或函数视为遗留，按以下规则处理。当前遗留清单与整理进度见 [项目整理规划](refactor-plan.md)。

- **棘轮**：遗留文件的行数只减不增。修改遗留文件的提交，净增行数必须 ≤ 0；需要新增逻辑时，把新逻辑写在新模块，并把至少同等规模的相关旧代码一起迁出。
- **新功能不进遗留文件**：新增角色、敌人、状态或页面，一律建在新文件中，遗留文件里只允许加一行分发调用。
- **结构调整单独提交**：迁移代码的提交只做移动和必要的可见性调整，不改行为；提交前后运行完整的 Rust 测试，确认结果一致。行为修改放在另一个提交。

## 代码落点

新增或修改功能时，按下表决定代码位置。表里没有的情况，选「最具体的业务模块」，不要放进共享流程文件。

| 改动 | 位置 |
| --- | --- |
| 新角色或角色机制 | `battle/official/<角色>.rs`，测试放 `battle/official/<角色>/tests.rs`；机制说明放 `docs/characters/<角色>.md` |
| 新敌人、敌人技能、敌人 AI | `battle/enemy/<阵营或家族>/<敌人>.rs`；共享流程只加一行分发 |
| 多个角色或敌人共用的规则 | 对应结算阶段模块（如 `attack/`、`status/`），并在每个使用方都能看到调用 |
| 伤害公式、行动推进等通用规则 | 对应的通用模块；先确认 [模拟与游戏数据规范](simulation-standards.md) |
| 新 Tauri 命令 | `src-tauri/src/<功能>.rs`，命令只做校验、转换和委托 |
| 新页面或页面区块 | `src/<feature>/`，组件、`client.ts`、样式和纯逻辑分开 |
| 数据导入或修补 | `scripts/` 中对应的导入阶段；不要在 Rust 里硬编码修补数据 |
| 设计决策或接口变化 | `docs/` 中对应文档；跨模块决策另写一节 |

### 分发写法

共享流程中按实体分支时，每个分支只做一件事：调用该实体模块的函数。

```rust
// 推荐：共享流程只做一行分发（按星球/阵营嵌套枚举）
match action {
    EnemySkillAction::HertaStation(skill) => self.resolve_herta_station_skill(actor, skill),
    // ...
}
match kind {
    EliteAiKind::HertaStation(ai) => herta_station::select_skill(ai, state, ctx),
    // ...
}

// 禁止：在共享流程里内联专属机制
match kind {
    EliteAiKind::VoidrangerTrampler => {
        // 数百行专属逻辑……
    }
}
```

## 测试组织

- **单元测试与被测代码相邻。** 角色测试放 `official/<角色>/tests.rs`，通过 `#[cfg(test)] mod tests;` 引入；不要把多个实体的测试堆在共享文件里。
- **Rust 集成测试合并成少量测试 crate。** `crates/*/tests/` 下的每个顶层 `.rs` 文件都会单独编译和链接。同一主题的集成测试放到 `tests/<主题>/main.rs` 加子模块，例如 `tests/official_enemy/main.rs` + `tests/official_enemy/<阵营>.rs`。不按导入批次或时间顺序新建测试文件。
- **共享测试夹具集中维护。** 测试辅助函数放 `tests/<主题>/support.rs` 或模块内 `test_support.rs`，不要在每个文件里复制一份。
- **测试按行为命名。** 例如 `ultimate_consumes_all_dream_stacks`，不用 `test_case_17`。
- 前端与脚本测试放根目录 `tests/`，文件名与被测模块对应。

## 文档组织

- `docs/` 根目录放规范与跨模块文档；单实体说明放子目录（如 `docs/characters/`），证据放 `docs/m0X-evidence/`。
- 规范文档短而稳定，不记录流水账。进展、验证记录写在里程碑文档和 [路线图](roadmap.md) 中。
- 里程碑记录超过上限时，按主题拆分为 `m0X-<主题>.md`，并在原文件保留索引。
- 文档引用代码时写路径和符号名，不贴大段代码。

## 开发流程

1. **动手前定位。** 先读本文件的「代码落点」，确认改动属于哪个模块；修改遗留文件前确认棘轮规则。
2. **改动保持小而单一。** 一个提交只做一件事：功能、修复、结构调整、格式化、依赖升级分开。
3. **提交信息**使用 Conventional Commits，例如 `feat(enemy): add Guardian Shadow edict`、`refactor(battle): move break resolution into damage/break.rs`、`docs(roadmap): …`。
4. **本地检查**按 [开发与构建说明](development.md) 运行；只改文档时运行 `npm.cmd run format:check`，涉及路线图时再运行 `npm.cmd run roadmap:check`。
5. **功能交付**按 [AGENTS.md](../AGENTS.md)：提交后运行 `npm.cmd run desktop:build`，交付提交哈希和 exe 路径。
6. **审核时**额外检查：是否新增了超限文件或函数、遗留文件是否净增长、实体专属逻辑是否落在实体模块中。

### 规模自查

在仓库根目录运行以下命令，列出超过 800 行的受管源码文件：

```powershell
git -c core.quotepath=false ls-files '*.rs' '*.ts' '*.tsx' '*.mjs' '*.css' |
  Where-Object { $_ -notmatch '^src-tauri/(gen|third-party)/' } |
  ForEach-Object { [pscustomobject]@{ File = $_; Lines = (Get-Content -LiteralPath $_).Count } } |
  Where-Object Lines -gt 800 |
  Sort-Object Lines -Descending
```

## 面向 AI 协作的约定

- 每个源码文件开头用一行 `//!`（Rust）或 `/** … */`（TS）说明职责和不负责的内容，便于只读文件头就判断是否相关。
- 稳定 ID（如 `character.1308`、`skill.130801`）在实体模块顶部集中定义成常量，便于全文搜索。
- 不在源码中内联大段 JSON 或数据表；数据放 `data/` 并用 `include_str!` 或导入脚本加载。
- 让模块对外接口小而明确，方便只读接口就能使用，而不需要通读实现。
