//! Official enemy catalog deserialization, stat curves, and verified enemy registry.
//! Does not contain enemy-specific AI, skill kits, or combat resolution.

use std::{collections::BTreeMap, sync::OnceLock};

use serde::Deserialize;

use crate::{BattleError, fixture::Element};

const ENEMY_COMBAT_JSON: &str = include_str!("../../../data/enemy-combat-4.7.0.json");
const BP_SCALE: f64 = 10_000.0;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OfficialEnemyStats {
    pub level: u16,
    pub hp: u32,
    pub attack: u32,
    pub defense: u32,
    pub speed_micros: u64,
    pub max_toughness: u16,
    pub weaknesses: [bool; Element::COUNT],
    pub resist_bp: [i16; Element::COUNT],
    pub effect_hit_rate_bp: u32,
    pub effect_resistance_bp: u32,
    pub initial_delay_ratio_bp: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RawCatalog {
    pub(super) level_curves: BTreeMap<String, Vec<RawLevelCurve>>,
    pub(super) enemies: Vec<RawEnemy>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RawLevelCurve {
    pub(super) level: u16,
    pub(super) hp_ratio: f64,
    pub(super) attack_ratio: f64,
    pub(super) defense_ratio: f64,
    pub(super) speed_ratio: f64,
    pub(super) stance_ratio: f64,
    pub(super) status_resistance: f64,
    pub(super) status_probability: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RawDebuffResist {
    pub(super) key: String,
    pub(super) value: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RawCombatStats {
    pub(super) hard_level_group: u32,
    pub(super) hp_base: Option<f64>,
    pub(super) hp_modify_ratio: f64,
    pub(super) hp_elite_ratio: f64,
    pub(super) attack_base: Option<f64>,
    pub(super) attack_modify_ratio: f64,
    pub(super) attack_elite_ratio: f64,
    pub(super) defense_base: Option<f64>,
    pub(super) defense_modify_ratio: f64,
    pub(super) defense_elite_ratio: f64,
    pub(super) speed_base: Option<f64>,
    pub(super) speed_modify_ratio: f64,
    pub(super) speed_elite_ratio: f64,
    pub(super) speed_modify_value: Option<f64>,
    pub(super) stance_base: f64,
    pub(super) stance_modify_ratio: f64,
    pub(super) initial_delay_ratio: f64,
    pub(super) status_resistance_base: f64,
    pub(super) damage_type_resistance: BTreeMap<String, f64>,
    pub(super) debuff_resist: Vec<RawDebuffResist>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RawSkill {
    pub(super) id: String,
    pub(super) sp_hit_base: Option<f64>,
    #[serde(default)]
    pub(super) delay_ratio: Option<f64>,
    pub(super) params: Vec<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RawEnemy {
    pub(super) id: String,
    pub(super) rank: String,
    pub(super) weaknesses: Vec<String>,
    pub(super) combat_stats: RawCombatStats,
    pub(super) skill_sequence: Vec<String>,
    pub(super) skills: Vec<RawSkill>,
}

pub(super) struct EnemyCatalog {
    pub(super) level_curves: BTreeMap<u32, Vec<RawLevelCurve>>,
    pub(super) enemies: BTreeMap<String, RawEnemy>,
}

pub(super) fn catalog() -> Result<&'static EnemyCatalog, BattleError> {
    static CATALOG: OnceLock<Result<EnemyCatalog, String>> = OnceLock::new();
    CATALOG
        .get_or_init(|| {
            let raw: RawCatalog =
                serde_json::from_str(ENEMY_COMBAT_JSON).map_err(|error| error.to_string())?;
            let mut level_curves = BTreeMap::new();
            for (group_key, rows) in raw.level_curves {
                let group_id = group_key
                    .parse::<u32>()
                    .map_err(|error| format!("invalid hardLevelGroup {group_key}: {error}"))?;
                level_curves.insert(group_id, rows);
            }
            let mut enemies = BTreeMap::new();
            for enemy in raw.enemies {
                enemies.insert(enemy.id.clone(), enemy);
            }
            Ok(EnemyCatalog {
                level_curves,
                enemies,
            })
        })
        .as_ref()
        .map_err(|error| BattleError::InvalidInput(format!("enemy catalog: {error}")))
}

/// Verified 4.7.0 enemies (16 pure zero-passive `sequence_only` units + Batches 1–3, 5 & 8 of 21
/// representative Space Station / Jarilo-VI / Xianzhou Luofu / Penacony Elites + Batch 4 of 7
/// Xianzhou / Penacony passive-hook regular units + Batch 6 of 7 Space Station「黑塔」regular
/// units + Batch 7 of 7 Jarilo-VI & Xianzhou Luofu regular units + Batch 9 of 5 Penacony &
/// Xianzhou regular units + Batch 10 of 5 Jarilo-VI / Xianzhou Elites & IPC Performance Point team)
/// whose AI state machines, skill multipliers, hit splits, passive hooks, and secondary effects
/// have been verified against `ConfigAI`, `ConfigCharacter`, and `ConfigAbility`.
pub(super) const VERIFIED_OFFICIAL_ENEMIES: [&str; 159] = [
    "8001010", // 炎华造物
    "8001020", // 霜晶造物
    "1002040", // 银鬃近卫
    "1002050", // 银鬃射手
    "1012010", // 自动机兵•战犬
    "1012030", // 自动机兵•甲虫
    "1022010", // 永冬灾影
    "1022020", // 火焚灾影
    "2002030", // 幽府武弁
    "2011010", // 入魔机巧•率从狻猊
    "2011020", // 入魔机巧•浓云金蟾
    "2022060", // 「药王秘传」器元士
    "8001040", // 鸣雷造物
    "8001050", // 巽风造物
    "3001010", // 惊梦剧团的弹簧荷官
    "3011010", // 忆域迷因「视线无处不在」
    "8003010", // 外宇宙之冰
    "8003020", // 外宇宙之炎
    "8013010", // 虚卒•践踏者
    "1003010", // 银鬃尉官
    "1013010", // 自动机兵•灰熊
    "1013020", // 自动机兵•齿狼
    "1023010", // 炽燃徘徊者
    "8003050", // 兴风者
    "2013020", // 金人勾魂使
    "2023010", // 「药王秘传」炼形者
    "2023020", // 丰饶灵兽•长右
    "2012010", // 入魔机巧•灯昼龙鱼
    "2022040", // 丰饶灵兽•娄金
    "2032010", // 玄爪狼卒
    "2032020", // 蚀月狼卒
    "3002030", // 惊梦剧团的气泡锂犬
    "3012020", // 忆域迷因「我心支离破碎」
    "2002010", // 云骑巡防士卒
    "8003040", // 蚕食者之影
    "8003030", // 守护者之影
    "2023030", // 承露天人
    "2033010", // 咆哮灵柩
    "3003010", // 惊梦剧团的十七分熟
    "3003030", // 「身陷樊笼的往昔」
    "3003050", // 「醉于盛会的此刻」
    "3013010", // 忆域迷因「狂怒褪去之壳」
    "1002020", // 流浪者
    "1002030", // 银鬃炮手
    "1012020", // 自动机兵•蜘蛛
    "8001030", // 无想面具
    "2022010", // 魔阴身士卒
    "2022020", // 「药王秘传」内丹士
    "2022110", // 魔阴武弁
    "8002010", // 虚数织叶者
    "8011010", // 重子
    "8011020", // 反重子
    "8012010", // 虚卒•掠夺者
    "8012020", // 虚卒•篡改者
    "8012030", // 虚卒•抹消者
    "8022030", // 蚀蛰虫
    "1023020", // 深寒徘徊者
    "2013010", // 金人司阍
    "3003020", // 惊梦剧团的甜猿泰山
    "3003040", // 「同音共律的来日」
    "3002010", // 惊梦剧团的圆幕先生
    "3002020", // 惊梦剧团的幸运贩售
    "3002040", // 惊梦剧团的发条暴徒
    "3012040", // 忆域迷因「虚荣永无餍足」
    "2022050", // 丰饶灵兽•奎木
    "8032010", // 基层员工•外勤
    "8032020", // 基层员工•安保
    "8033010", // 资深员工•组长
    "5012010", // 全自动魔仙棒
    "5012020", // 治安忠犬
    "5012030", // 攻击性阅读物
    "5012040", // 助手涂鸦•拖稿
    "5012050", // 助手涂鸦•赶稿
    // Batch 14: Amphoreus Golden-Blood Memosprites + 二相乐园 Regulars Part 2
    "4062010", // 金血忆灵•雉形
    "4062020", // 金血忆灵•犬形
    "5012090", // SD民用机铠
    "5012100", // 魔法少女急袭剧团
    "5012110", // 狸猫记者
    // Batch 12: Amphoreus Black Tide & Sea Regulars
    "4032010", // 黑潮蚀刃
    "4032030", // 黑潮蚀斧
    "4032040", // 黑潮参议
    "4032050", // 黑潮朽弓
    "4052010", // 浪花侍女
    "4052020", // 泡影稚子
    // Batch 11: Space Station Stings + Amphoreus Strife/Sky Regulars
    "8022010", // 幼蛰虫
    "8022020", // 次蛰虫
    "4012010", // 天谴斗士
    "4012020", // 天谴哲人
    "4012030", // 天谴猎手
    "4012040", // 天谴歌队
    "4022010", // 流星铁鹰
    // Batch 16: Amphoreus Black Tide & Sea Elites
    "4033010", // 黑潮蚀魔
    "4033020", // 黑潮斗将
    "4033030", // 黑日狮鹫
    "4053020", // 飓风大母
    // Batch 17: Planarcadia Elites (Rock Rebel / Palette Peacock / Dawn Rangers)
    "5013010", // 摇滚狂徒
    "5013030", // 画板孔雀
    "5013040", // 破晓战队•苍翼
    "5013050", // 破晓战队•赤焰
    "5013060", // 破晓战队•曙光
    "5013070", // 破晓战队•灰烬
    // Batch 18: 二相乐园 & IPC Elites
    "5023010", // 乐变化天人
    "5023020", // 吞神子嗣
    "5033010", // 渊兽原体
    "8033020", // 「灯塔」
    // Batch 15: Amphoreus Strife / Sky / Sea / Golden-Blood Elites
    "4013010", // 天谴先锋
    "4023010", // 正阳狮鹫
    "4023020", // 月夜天马
    "4053010", // 波涛夫人
    "4063010", // 金血忆灵•翼蛇形
    // Batch 19: Final Regular Enemy (Mirror Meme) & Jarilo-VI Standard Bosses
    "3012010", // 忆域迷因「何物藏于镜中」
    "1004010", // 可可利亚
    "1004020", // 杰帕德
    "1004030", // 布洛妮娅
    "1014010", // 史瓦罗
    // Batch 20: Xianzhou Luofu Standard Bosses
    "2004010", // 「星核猎手」卡芙卡
    "2004020", // 云骑骁卫•彦卿
    "2024010", // 丰饶玄鹿
    "2034010", // 步离战首•呼雷
    // Batch 21: Herta Space Station Swarm Bosses
    "8024011", // 虫群•真蛰虫
    "8025010", // 碎星王虫•斯喀拉卡巴兹（拟造）
    // Batch 24: Penacony Bosses
    "3024030", // 示死祸源：深魇蝗灾
    "3025010", // 「齐响诗班」神主日
    // Batch 23: Penacony Standard Bosses
    "3024010", // 银枝
    "8034010", // 「石心十人」诡弈砂金
    // Batch 22: Penacony Dual Bosses (Something Unto Death & Sam)
    "3014020", // 忆域迷因「何物朝向死亡」
    "3024020", // 「星核猎手」萨姆
    // Batch 26: Amphoreus Dual Bosses (Aquila & Flame Reaver)
    "4015011", // 至高，至阳，天空的化身
    "4034010", // 至黑之剑，盗火行者
    // Batch 27: Amphoreus Dual Bosses (Anti-Creator & Irontomb)
    "4035010", // 反造物主，流溢之恨
    "4035020", // 铁墓，反诺斯，灵知的葬仪
    // Batch 25: Amphoreus Dual Bosses (Nikador & Pollux)
    "4014010", // 蛮神，疯王，纷争的化身
    "4014030", // 冥魂渡者，死龙残躯，玻吕刻斯
    // Batch 28: Amphoreus Dual Bosses (Zandar & Judge of Oblivion)
    "4044010", // 第一位天才，隐德来希，赞达尔
    "4064010", // 金血忆灵•裁定忘却之形
    // Batch 29: Planarcadia Dual Bosses (SparkleCon & Pom-Pom King)
    "5014010", // 火花大会@Official
    "5014020", // 合金机铠•帕姆王
    // Batch 30: Planarcadia Standard Bosses (Murata Painter & Evil Lotus)
    "5014030", // 始作画者，无量塔绘世
    "5024010", // 极乐颠倒•邪愿莲华主
    // Batch 31: Planarcadia Bosses (Apoli & Guiji)
    "5034010", // 堕神之血•亚婆离
    "8015030", // 万色返空主，归寂
    // Batch 32: Apocalyptic Shadow Bosses (Space Station & Jarilo-VI)
    "8015012", // 诛尽杀绝的灭星兽
    "8025011", // 遮天蔽日的噬星蠹
    "1004014", // 无望冽风的幻灭者
    // Batch 33: Apocalyptic Shadow Xianzhou Luofu First-Half Bosses
    "2004014", // 勾魂摄魄的支配者
    "2024016", // 弗有垂暮的不老仙
    "2034014", // 雷奔云谲的恶狼主
    // Batch 34: Xianzhou Luofu Apocalyptic Shadow Bosses (Part 2)
    "2035012", // 业火焚心的影将军
    "8015022", // 乘间抵隙的煽动者
    // Batch 35: Penacony Apocalyptic Shadow Bosses
    "3004021", // 心蕉如火的猴把戏
    "3024013", // 芒寒色正的银骑士
    "3025013", // 万籁齐响的指挥家
    "8034012", // 孤注一掷的掷骰者
    // Batch 36: Amphoreus Apocalyptic Shadow Bosses
    "4014013", // 兵戈扰攘的常胜军
    "4014036", // 枯茎朽骨的引路人
    "4034013", // 末日歧途的盗火者
    "4064012", // 迷惘之渊的裁定者
    // Batch 37: Planarcadia Apocalyptic Shadow Bosses (159/159 complete!)
    "5014014", // 万众瞩目的超偶像
    "5014024", // 含辛茹苦的列车长
];

pub fn supports_official_enemy(enemy_id: &str) -> bool {
    VERIFIED_OFFICIAL_ENEMIES.contains(&enemy_id)
}

pub fn official_enemy_stats(enemy_id: &str, level: u16) -> Result<OfficialEnemyStats, BattleError> {
    let catalog = catalog()?;
    let raw = catalog
        .enemies
        .get(enemy_id)
        .ok_or_else(|| BattleError::UnsupportedData(format!("enemy {enemy_id}")))?;
    resolve_enemy_stats(catalog, raw, level)
}

pub(super) fn rank_tier_for(rank: &str) -> u8 {
    match rank {
        "首领" => 3,
        "精英" => 2,
        "普通" => 1,
        _ => 0,
    }
}

pub(super) fn resolve_enemy_stats(
    catalog: &EnemyCatalog,
    raw: &RawEnemy,
    level: u16,
) -> Result<OfficialEnemyStats, BattleError> {
    if !(1..=100).contains(&level) {
        return Err(BattleError::InvalidInput(format!(
            "enemy {} level {level} out of range 1..=100",
            raw.id
        )));
    }
    let curves = catalog
        .level_curves
        .get(&raw.combat_stats.hard_level_group)
        .ok_or_else(|| {
            BattleError::UnsupportedData(format!(
                "enemy {} hardLevelGroup {}",
                raw.id, raw.combat_stats.hard_level_group
            ))
        })?;
    let curve = curves
        .get(usize::from(level - 1))
        .filter(|row| row.level == level)
        .ok_or_else(|| {
            BattleError::InvalidInput(format!("enemy {} missing level curve {level}", raw.id))
        })?;
    let cs = &raw.combat_stats;
    let hp_base = cs
        .hp_base
        .ok_or_else(|| BattleError::UnsupportedData(format!("enemy {} missing hpBase", raw.id)))?;
    let attack_base = cs.attack_base.ok_or_else(|| {
        BattleError::UnsupportedData(format!("enemy {} missing attackBase", raw.id))
    })?;
    let defense_base = cs.defense_base.ok_or_else(|| {
        BattleError::UnsupportedData(format!("enemy {} missing defenseBase", raw.id))
    })?;
    let speed_base = cs.speed_base.ok_or_else(|| {
        BattleError::UnsupportedData(format!("enemy {} missing speedBase", raw.id))
    })?;
    let speed_offset = cs.speed_modify_value.ok_or_else(|| {
        BattleError::UnsupportedData(format!("enemy {} ambiguous speedModifyValue", raw.id))
    })?;

    let hp = scaled_u32(
        hp_base * cs.hp_modify_ratio * cs.hp_elite_ratio * curve.hp_ratio,
        "hp",
        &raw.id,
    )?;
    let attack = scaled_u32(
        attack_base * cs.attack_modify_ratio * cs.attack_elite_ratio * curve.attack_ratio,
        "attack",
        &raw.id,
    )?;
    let defense = scaled_u32(
        defense_base * cs.defense_modify_ratio * cs.defense_elite_ratio * curve.defense_ratio,
        "defense",
        &raw.id,
    )?;
    let speed_value = speed_base * cs.speed_modify_ratio * cs.speed_elite_ratio * curve.speed_ratio
        + speed_offset;
    let speed_micros = scaled_u64(speed_value * 1_000_000.0, "speed", &raw.id)?;
    // TurnBasedGameData StanceBase uses 3x internal units (30 = 10 display toughness = 1 Basic).
    let toughness_raw = cs.stance_base * cs.stance_modify_ratio * curve.stance_ratio / 3.0;
    let max_toughness = u16::try_from(scaled_u32(toughness_raw, "toughness", &raw.id)?)
        .map_err(|_| BattleError::InvalidInput(format!("enemy {} toughness overflow", raw.id)))?;

    let mut weaknesses = [false; Element::COUNT];
    for name in &raw.weaknesses {
        let element = Element::from_id(name).ok_or_else(|| {
            BattleError::InvalidInput(format!("enemy {} unknown weakness {name}", raw.id))
        })?;
        weaknesses[element.index()] = true;
    }
    let mut resist_bp = [0_i16; Element::COUNT];
    for (name, ratio) in &cs.damage_type_resistance {
        let element = Element::from_id(name).ok_or_else(|| {
            BattleError::InvalidInput(format!("enemy {} unknown resistance {name}", raw.id))
        })?;
        resist_bp[element.index()] = signed_ratio_to_bp(*ratio, "resistance", &raw.id)?;
    }
    let effect_hit_rate_bp = ratio_to_bp(curve.status_probability, "effectHitRate", &raw.id)?;
    let effect_resistance_bp = ratio_to_bp(
        cs.status_resistance_base + curve.status_resistance,
        "effectResistance",
        &raw.id,
    )?;
    let initial_delay_ratio_bp = ratio_to_bp(cs.initial_delay_ratio, "initialDelayRatio", &raw.id)?;

    Ok(OfficialEnemyStats {
        level,
        hp,
        attack,
        defense,
        speed_micros,
        max_toughness,
        weaknesses,
        resist_bp,
        effect_hit_rate_bp,
        effect_resistance_bp,
        initial_delay_ratio_bp,
    })
}

pub(super) fn scaled_u32(value: f64, field: &str, enemy_id: &str) -> Result<u32, BattleError> {
    if !value.is_finite() || value < 0.0 || value > f64::from(u32::MAX) {
        return Err(BattleError::InvalidInput(format!(
            "enemy {enemy_id} invalid {field}: {value}"
        )));
    }
    Ok(value.round() as u32)
}

pub(super) fn scaled_u64(value: f64, field: &str, enemy_id: &str) -> Result<u64, BattleError> {
    if !value.is_finite() || value < 0.0 || value > u64::MAX as f64 {
        return Err(BattleError::InvalidInput(format!(
            "enemy {enemy_id} invalid {field}: {value}"
        )));
    }
    Ok(value.round() as u64)
}

pub(super) fn ratio_to_bp(value: f64, field: &str, enemy_id: &str) -> Result<u32, BattleError> {
    scaled_u32(value * BP_SCALE, field, enemy_id)
}

pub(super) fn signed_ratio_to_bp(
    value: f64,
    field: &str,
    enemy_id: &str,
) -> Result<i16, BattleError> {
    let scaled = value * BP_SCALE;
    if !scaled.is_finite() || scaled < f64::from(i16::MIN) || scaled > f64::from(i16::MAX) {
        return Err(BattleError::InvalidInput(format!(
            "enemy {enemy_id} invalid {field}: {value}"
        )));
    }
    Ok(scaled.round() as i16)
}
