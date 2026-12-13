# 项目整理规划

本规划按 [项目开发规范](project-standards.md) 和 [代码规范](coding-standards.md) 整理现有代码，目标是消除超限文件和超长函数，让目录与模块边界符合规范。整理只调整结构，不改变模拟行为。

> 现状数据统计于 2026-12-07（提交 `6429693`）。敌人批次仍在持续合入，执行前先重新统计。

## 现状

### 核心问题

1. **两个巨型文件**：`battle/resolve.rs` 31 100 行，`battle/enemy.rs` 20 175 行，合计占战斗核心生产代码的大半。从 `c8166f8` 到 `6429693`，三个敌人批次合入后，这两个文件约增长 7 000 行，而且仍在增长。
2. **敌人机制没有落在实体模块中**。一个敌人的逻辑分散在两个文件的 8 处以上：

   | 位置 | 内容 |
   | --- | --- |
   | `enemy.rs` · `EnemySkillAction` / `EnemyPassiveKind` | 技能与被动的变体定义 |
   | `enemy.rs` · `EnemyRuntimeState` | 敌人专属运行时字段 |
   | `enemy.rs` · `build_verified_elite_kit`（8 345 行） | 从生成数据构造技能组 |
   | `enemy.rs` · `select_elite_skill`（4 177 行） | AI 选技 |
   | `enemy.rs` · `build_official_enemy_summon`（2 958 行） | 召唤物构造 |
   | `resolve.rs` · `resolve_official_enemy`（10 538 行，约 350 个分支） | 技能结算 |
   | `resolve.rs` · `on_enemy_weakness_broken`、`on_official_enemy_defeated`、`on_boss_phase_changed`、`on_enemies_attacked_by_ally` 等 | 击破、死亡、转阶段、受击钩子 |
   | `tests/official_enemy_batchN.rs` | 按导入批次存放的测试 |

3. **集成测试按批次组织**。`crates/battle-core/tests/` 有 34 个顶层文件，每个文件都要单独编译和链接。同一组辅助函数（如 `arlan`、`herta`、`enemy`、`unit`）被重复定义了 74 次。
4. 角色机制已经按 `official/<角色>.rs` 拆分（95 个文件），符合规范，可作为敌人模块化的样板。

### 超限文件

| 文件 | 行数 | 上限 |
| --- | --- | --- |
| `crates/battle-core/src/battle/resolve.rs` | 31 100 | 800 |
| `crates/battle-core/src/battle/enemy.rs` | 20 175 | 800 |
| `src-tauri/src/character_archive_tests.rs` | 2 629 | 1 000 |
| `crates/battle-core/src/battle.rs` | 2 406 | 800 |
| `crates/battle-core/src/battle/official.rs` | 2 045 | 800 |
| `crates/battle-core/tests/official_enemy.rs` 及 `official_enemy_batch4`–`10` | 1 002–1 737 | 1 000 |
| `crates/battle-core/src/battle/combat_status.rs` | 1 666 | 800 |
| `crates/battle-core/src/battle/official/cyrene.rs` | 1 017 | 800 |
| `crates/battle-core/src/battle/official/phainon.rs` | 827 | 800 |
| `crates/battle-core/src/battle/support.rs` | 895 | 800 |
| `src/characters/characters.css` | 946 | 500 |
| `scripts/m03/import-enemy-combat.mjs` | 841 | 500 |
| `src/characters/RelicPage.tsx` | 648 | 400 |
| `src/styles.css` | 618 | 500 |
| `src/team/team.css` | 591 | 500 |
| `scripts/m03/characters.mjs` | 521 | 500 |
| `src/training/Timeline.tsx` | 453 | 400 |
| `src/characters/CharacterPage.tsx` | 404 | 400 |

另有约 70 个 Rust 函数超过 120 行。除上述敌人函数外，生产代码中较长的有：`strike_scaled` 636 行、`deal_damage` 449 行、`confirm_defeat` 434 行、`init_runtime_state` 428 行、`resolve_damage` 344 行、`Battle::start` 307 行、`advance_to_decision` 284 行和 `resolve_command` 258 行。其余大多是敌人集成测试函数。

## 整理原则

- **只改结构，不改行为**。迁移提交只做代码移动、拆分函数和必要的可见性调整（`pub(super)`、`pub(in crate::battle)`）。发现缺陷时先记下，另开提交修复。
- **先止血，再还债**。先建立敌人模块骨架，让新合入的敌人批次直接写进新结构，再迁移存量。
- **小步提交，随时可停**。每个提交都能单独通过全部检查；任何阶段中断，项目都处于可用状态。
- **避开并行分支冲突**。巨型文件的迁移提交开工前，先合入进行中的 `enemy-batch*` 分支；迁移期间不在这两个文件上并行开发。
- **机械移动优先**。先整块移动、保持函数体不变，再在后续提交里拆分长函数，便于审核 diff。

## 目标结构

战斗核心整理后的布局如下（与开发规范中的标准结构一致）：

```text
crates/battle-core/src/
  damage.rs                     纯伤害公式（保持不变）
  battle.rs                     Battle 状态、对外入口、子模块声明
  battle/
    setup.rs
    turn.rs  turn/…             start、advance_to_decision、resolve_command、scheduled_turns、额外回合
    ability.rs                  resolve_ability、apply_effect
    attack.rs  attack/
      hit.rs                    attack_hit_* 等命中构造
      flow.rs                   deal_damage、resolve_damage、damage_target、strike_scaled
      toughness.rs              削韧、击破、超击破
      follow_up.rs              追加攻击、反击、联合追击
    status.rs  status/          原 combat_status、support、protection、periodic，按状态类别拆分
    defeat.rs                   confirm_defeat 与死亡流程
    official.rs  official/…     角色（已符合，只拆超限角色）
    enemy.rs                    公开类型、EnemyFamily 分发
    enemy/
      catalog.rs                Raw* 反序列化、include_str!、等级曲线
      runtime.rs                通用运行时状态 + 家族状态枚举
      kit.rs                    OfficialEnemyKit、技能计划、通用构造
      hooks.rs                  击破、死亡、转阶段、受击的分发入口
      <阵营>/<敌人或家族>.rs    该敌人的变体、构造、AI、结算、钩子、状态
      <阵营>/<敌人或家族>/tests.rs
crates/battle-core/tests/
  official_enemy/main.rs        单一测试 crate
  official_enemy/support.rs     共享夹具（角色、敌人、unit 构造）
  official_enemy/<阵营>.rs
  session.rs、contract 等保持独立
```

阵营划分沿用游戏内敌人图鉴分类；一个阵营的文件超过上限时，再按敌人家族拆子目录。

### 敌人模块接口（试点中确认）

每个敌人模块对外提供同一组函数，共享流程只做一行分发。以下为设计草案，最终签名在阶段 1 的试点中确定，并写回开发规范。

```rust
// enemy/<阵营>/<敌人>.rs
pub(in crate::battle) enum Skill { /* 原 EnemySkillAction 中属于该敌人的变体 */ }
pub(in crate::battle) struct State { /* 原 EnemyRuntimeState 中的专属字段 */ }

pub(super) fn build_kit(raw: &RawEnemy) -> Result<EliteKitSpec, BattleError>;
pub(super) fn select_skill(state: &mut EnemyRuntimeState, ctx: EnemySelectContext, rng: &mut Rng) -> Option<usize>;
impl Battle<'_> {
    pub(super) fn resolve_<敌人>_skill(&mut self, actor: usize, skill: &Skill) -> EnemyTurnFlow;
    // 只实现用到的钩子：on_<敌人>_broken / defeated / phase_changed / attacked
}
```

共享枚举改为嵌套形式，例如 `EnemySkillAction::Belobog(belobog::Skill)`。这样每个家族的变体与处理函数放在同一模块中。

## 阶段计划

| 阶段 | 内容 | 规模 | 依赖 |
| --- | --- | --- | --- |
| 0 | 建立护栏与基线 | 小 | — |
| 1 | 敌人模块骨架与试点 | 中 | 0 |
| 2 | 存量敌人迁移 | 大 | 1 |
| 3 | `resolve.rs` 通用部分按结算阶段拆分 | 中 | 0，可与 2 交错 |
| 4 | `battle.rs`、状态模块与超限角色 | 中 | 3 |
| 5 | 测试重组 | 中 | 2 |
| 6 | 应用层、前端与脚本 | 中 | 0，可随时穿插 |
| 7 | 收尾 | 小 | 全部 |

### 阶段 0：护栏与基线

- 新增 `scripts/check-size.mjs`：按开发规范的上限扫描受管文件，并读取 `scripts/size-baseline.json` 中的遗留文件与当前行数。新文件超限，或遗留文件行数超过基线时失败。挂入 `npm.cmd run check`。
- 函数长度用 Clippy 的 `too_many_lines`：在 `clippy.toml` 设 `too-many-lines-threshold = 120`，在工作区启用该 lint，并给现有超长函数逐个加 `#[expect(clippy::too_many_lines)]`。函数拆短后 `expect` 会报未触发，提醒删除标注，形成自动棘轮。
- 记录行为基线：`cargo test --workspace --locked` 的测试总数，以及 `cargo run --locked -p star-rail-battle-core --example m02 -- replay` 的输出，保存到本地临时目录。
- **完成标准**：`npm.cmd run check` 与 Clippy 在现状下通过；人为在遗留文件末尾加一行时检查失败。

### 阶段 1：敌人模块骨架与试点

1. 把 `enemy.rs` 中与具体敌人无关的部分整块移出：`Raw*` 与目录加载移到 `enemy/catalog.rs`，`EnemyRuntimeState` 通用部分移到 `runtime.rs`，`OfficialEnemyKit` 与技能计划移到 `kit.rs`。
2. 在 `enemy/hooks.rs` 建立钩子分发入口，让 `resolve.rs` 中的 `on_enemy_weakness_broken` 等函数先调用分发入口，未迁移的敌人走原有分支。
3. 选一个机制完整的阵营做试点，覆盖技能、AI、召唤、钩子和专属状态（例如含 `IceOutOfSpace` 的阵营），把它在 8 处的代码全部迁到 `enemy/<阵营>/`，测试随之迁入。
4. 根据试点定稿模块接口，更新开发规范的「代码落点」与分发示例。
- **完成标准**：试点阵营在两个巨型文件中只剩一行分发；全部测试通过、数量不变；此后合入的新敌人批次直接写入新结构。

### 阶段 2：存量敌人迁移

- 每个提交迁移一个阵营（大阵营可以按家族分多个提交），步骤与试点相同：变体 → 构造 → AI → 召唤 → 结算 → 钩子 → 状态 → 测试。
- 按代码量从大到小推进，尽早压低巨型文件的体积。每完成一个阵营，同步下调 `size-baseline.json` 的基线。
- 迁移完成后，`resolve_official_enemy`、`select_elite_skill`、`build_verified_elite_kit`、`build_official_enemy_summon` 只剩分发 `match`，每个分支一行。
- **完成标准**：`enemy.rs` ≤ 800 行；`resolve.rs` 中不再有按敌人 ID 分支的专属逻辑；每个阵营文件都不超限。

### 阶段 3：`resolve.rs` 通用部分拆分

- 按目标结构，把 `impl Battle` 中的方法整块移到 `ability.rs`、`attack/*`、`defeat.rs`、`status/heal.rs` 等文件，每个文件写自己的 `impl Battle<'_>` 块。`resolve.rs` 顶部的私有类型（`Hit`、`DamageEvent`、`SuperBreakSegment` 等）随使用者迁移。
- 夹在通用代码中的角色或敌人专属函数（如 `resolve_griffin_heat_death`、`sparkle_con_finish_pk`）移入对应实体模块。
- 整块移动完成后，再在单独的提交里拆分 `strike_scaled`、`deal_damage`、`confirm_defeat`、`resolve_damage` 等长函数。
- **完成标准**：删除 `resolve.rs`，或只留下 ≤ 800 行的结算入口；所有拆出的文件 ≤ 800 行，生产函数 ≤ 120 行。

### 阶段 4：`battle.rs`、状态模块与超限角色

- `battle.rs` 只保留 `Battle` 结构、对外方法与模块声明；`start`、`advance_to_decision`、`resolve_command`、`scheduled_turns` 移入 `turn/` 并拆短。
- `official.rs` 只保留角色注册与分发，通用机制（技能点、能量等）移入独立模块。
- `combat_status.rs`、`support.rs`、`protection.rs`、`periodic.rs` 按状态类别归入 `status/`。
- `cyrene.rs`、`phainon.rs` 拆为 `<角色>.rs` + `<角色>/<机制>.rs`；`blade.rs`、`cyrene.rs` 的 `build` 拆短。
- **完成标准**：`crates/battle-core/src/` 下没有超限文件；仍带 `too_many_lines` 标注的只剩测试函数。

### 阶段 5：测试重组

- 建立 `tests/official_enemy/main.rs` 与 `support.rs`，把 74 份重复的辅助函数合并为一份。
- 把 `official_enemy.rs` 与 `official_enemy_batch*.rs` 中的测试按阵营移入 `tests/official_enemy/<阵营>.rs`；能放到实体模块 `tests.rs` 中做单元测试的，随阶段 2 一起迁移。
- 超过 120 行的测试函数提取共用的场景构造与断言辅助函数。
- `src-tauri/src/character_archive_tests.rs` 沿用已有的 `character_archive_tests/<角色>.rs` 模式，把共享测试按主题拆开，共享夹具集中到一个模块。
- **完成标准**：`crates/battle-core/tests/` 顶层只剩少量主题测试 crate；测试总数与阶段 0 基线一致（合并或拆分测试时说明数量变化原因）。

### 阶段 6：应用层、前端与脚本

- `RelicPage.tsx`、`Timeline.tsx`、`CharacterPage.tsx`：状态与数据整理提取到 `useXxx.ts` 或纯函数，可独立渲染的区块拆成子组件。
- `characters.css`、`team.css`、`styles.css`：按组件拆分样式，`styles.css` 只保留全局变量和基础样式。
- `import-enemy-combat.mjs`、`characters.mjs`：按下载、解析、修补、输出拆分阶段，入口脚本只做编排。
- 可选：`scripts/m03/` 按用途改名（如 `scripts/catalog/`），并同步更新 `docs/development.md` 与相关文档中的命令。`.m03-data/` 涉及已有数据路径，暂不改名。
- **完成标准**：`npm.cmd run check` 通过；前端、脚本无超限文件；`desktop:build` 后手动走查角色、遗器、组队、模拟页面。

### 阶段 7：收尾

- 清空 `size-baseline.json` 中的遗留条目，并删除剩余的 `too_many_lines` 标注。
- 复查开发规范中的目标结构与实际结构是否一致，有出入时更新规范。
- 运行完整检查与 `npm.cmd run desktop:build`，在本文件记录最终统计。

## 每次提交的验证

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo run --locked -p star-rail-battle-core --example m02 -- replay   # 与阶段 0 基线逐字节比较
npm.cmd run check                                                       # 涉及前端或脚本时
```

- 测试总数与基线一致，回放输出不变，才算行为未变。
- 每个阶段结束时运行 `npm.cmd run desktop:build`，启动 exe 并检查模拟结果与整理前一致。

## 风险与应对

| 风险 | 应对 |
| --- | --- |
| 与进行中的敌人批次分支冲突 | 迁移前先合入批次分支；阶段 1 完成后，新批次直接写入新结构 |
| 移动代码时误改行为 | 函数体先整块移动，拆分另起提交；以测试总数和回放输出作为判据 |
| 可见性放宽导致边界变模糊 | 只放宽到 `pub(super)` 或 `pub(in crate::battle)`，不新增 crate 级 `pub` |
| 敌人之间共享的逻辑无处安放 | 两个以上阵营共用的逻辑放 `enemy/` 下按机制命名的模块，不建 `common.rs` |
| 编译时间变化 | 集成测试合并后链接次数减少；拆分模块不改变 crate 数量，预计不会变慢 |

## 进度

| 阶段 | 状态 | 提交 | 备注 |
| --- | --- | --- | --- |
| 0 护栏与基线 | 已完成 | `ca8c1e5`, `abc07d3` | 25 个遗留文件基线 + 66 个 `too_many_lines` 棘轮；1,184 项测试通过，`m02 replay` SHA-256 `8265CF58…07243D1` |
| 1 敌人骨架与试点 | 已完成 | `0615000`, `ad1fc56`, `192e2f2` | 抽离 `catalog`/`runtime`/`kit`/`hooks`/`on_hit`；完成空间站「黑塔」全 3 家族试点（`fragmentum`/`voidranger`/`swarm`），`enemy.rs` 降至 17,461 行，`resolve.rs` 降至 30,563 行 |
| 2 存量敌人迁移 | 已完成 | `9a5a1ca`..`25c42d6`（11 个提交） | 全部 6 大星球与末日幻影敌人、被动定义、状态初始化与召唤物已迁出；`enemy.rs` 20,180 → 630 行（已移出遗留基线，剩余 24 个），`resolve.rs` 31,117 → 23,383 行 |
| 3 `resolve.rs` 通用拆分 | 已完成 | `253a2f2`, `955f128`, `0780b40`, `234ec8f`, `33d79f4`, `6c6af9a`, `89b7cb4`, `1249c8a`（8 个提交） | 迁出敌人技能结算 `enemy/resolve/`、阵营辅助 `enemy/{amphoreus,erxiang,apocalyptic_shadow}/helpers/`、Boss 机制 `enemy/boss/`、敌人攻击 `enemy/attack/` 与生命周期钩子 `enemy/hooks/`；拆出通用战斗模块 `battle/ability.rs`、`battle/attack/{hit,flow,damage,deal,toughness,follow_up}.rs`、`battle/defeat.rs`；`resolve.rs` 31,117 → 788 行（已移出遗留基线，剩余 23 个），消除原 `resolve.rs` 全部 16 处 `too_many_lines` |
| 4 `battle.rs`、状态与角色 | 已完成 | `cfa9a0c`, `710340d`, `4f3fe82`, `23a92d6`（4 个提交） | 拆分 `battle.rs`（2,554 → 699 行，`queries.rs` + `turn/{start,command,advance}.rs`）、`official.rs`（2,045 → 314 行，`types.rs` + `mechanics.rs` + `mechanics/stats.rs`）、`cyrene.rs`（1,017 → 742 行，`cyrene/ode.rs`）、`phainon.rs`（827 → 618 行，`phainon/territory.rs`）、`combat_status.rs`（1,666 → 731 行，`enemy_debuffs.rs` + `periodic_effects.rs`）、`support.rs`（904 → 407 行，`support/offense.rs`），并拆短剩余全部 7 处生产 `too_many_lines`；`crates/battle-core/src/` 已无超限文件，遗留基线降至 17 个，生产代码 `too_many_lines` 清零 |
| 5 测试重组 | 已完成 | `b519cb8`, `75c782c`, `405a76a`（3 个提交） | 合并 32 个 `official_enemy*.rs` 集成测试 crate 为单一 `tests/official_enemy/` crate（8 个超限文件拆至 ≤ 1,000 行）；拆分 `src-tauri/src/character_archive_tests.rs`（2,629 → 566 行，`teams_a.rs` + `teams_b.rs` + `archive_import.rs`）；消除全库剩余全部 34 处测试侧 `too_many_lines`，测试总数保持 1,184 项通过、测试编译耗时从 ~85s 降至 ~24s |
| 6 应用层、前端与脚本 | 已完成 | `9fd8486`（1 个提交） | 拆分 `RelicPage.tsx`（→ `RelicEditor.tsx`）、`Timeline.tsx`（→ `timelineFormat.ts`）、`CharacterPage.tsx`（→ `CharacterForm.tsx`）、`characters.css` / `styles.css` / `team.css`、`scripts/m03/import-enemy-combat.mjs`（→ `enemy-combat-ai.mjs` + `enemy-combat-report.mjs`）与 `scripts/m03/characters.mjs`（→ `character-variant.mjs`）；全部 8 个前端/脚本超限文件清零 |
| 7 收尾 | 已完成 | 见收尾提交 | `scripts/size-baseline.json` 清空为 `{}`（635 个受管文件、0 遗留文件），全工作区 `#[expect(clippy::too_many_lines)]` 清零（66 → 0），完整验证与 Release `.exe` 构建通过并推送至远端 |
