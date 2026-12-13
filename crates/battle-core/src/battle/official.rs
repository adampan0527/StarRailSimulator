//! Official character kit registry and module exports.

mod acheron;
mod aeon_aha;
mod aglaea;
mod anaxa;
mod archer;
mod argenti;
mod arlan;
mod ashveil;
mod asta;
mod aventurine;
mod aventurine_surf;
mod bailu;
mod black_swan;
mod blade;
mod blade_recast;
mod boothill;
mod bronya;
mod castorice;
mod cerydra;
mod cipher;
mod clara;
mod cyrene;
mod dahlia;
mod dan_heng;
mod dan_heng_il;
mod dan_heng_permansor;
mod dr_ratio;
mod evanescia;
mod evernight;
mod feixiao;
mod firefly;
mod fu_xuan;
mod fugue;
mod gallagher;
mod gepard;
mod gilgamesh;
mod guinaifen;
mod hanya;
mod healing;
mod herta;
mod himeko;
mod himeko_departure;
mod hook;
mod huohuo;
mod hyacine;
mod hysilens;
mod jade;
mod jiaoqiu;
mod jing_yuan;
mod jingliu;
mod kafka;
mod lingsha;
mod luka;
mod luocha;
mod lynx;
mod march_hunt;
mod march_preservation;
mod mechanics;
mod misha;
mod moze;
mod mydei;
mod natasha;
mod pearl;
mod pela;
mod phainon;
mod qingque;
mod rappa;
mod rin;
mod robin;
mod robin_sunny;
mod ruan_mei;
mod saber;
mod sampo;
mod seele;
mod serval;
mod silver_wolf;
mod silver_wolf_999;
mod sparkle;
mod sparxie;
mod sunday;
mod sushang;
mod the_herta;
mod tingyun;
mod topaz;
mod trailblazer_destruction;
mod trailblazer_elation;
mod trailblazer_harmony;
mod trailblazer_preservation;
mod trailblazer_remembrance;
mod tribbie;
mod types;
mod welt;
mod xueyi;
mod yanqing;
mod yao_guang;
mod yukong;
mod yunli;

pub use types::{CombatPath, CombatType, OfficialCharacter, OfficialStats};
pub(super) use {
    acheron::AcheronState,
    aeon_aha::AeonAhaState,
    aglaea::AglaeaState,
    anaxa::AnaxaState,
    archer::ArcherState,
    ashveil::AshveilState,
    aventurine::AventurineState,
    aventurine_surf::AventurineSurfState,
    bailu::{BailuState, Invigoration},
    black_swan::BlackSwanTarget,
    blade::BladeState,
    blade_recast::BladeRecastState,
    boothill::BoothillState,
    castorice::CastoriceState,
    cerydra::CerydraState,
    cipher::CipherState,
    cyrene::CyreneState,
    dahlia::DahliaState,
    dan_heng_il::DanHengIlState,
    dan_heng_permansor::PermansorState,
    dr_ratio::DrRatioState,
    evanescia::EvanesciaState,
    evernight::EvernightState,
    feixiao::FeixiaoState,
    firefly::FireflyState,
    fu_xuan::FuXuanState,
    fugue::FugueState,
    gilgamesh::GilgameshState,
    hanya::HanyaState,
    himeko_departure::HimekoDepartureState,
    huohuo::HuohuoState,
    hyacine::HyacineState,
    hysilens::HysilensState,
    jade::JadeState,
    jiaoqiu::Field as JiaoqiuField,
    jing_yuan::JingYuanState,
    jingliu::JingliuState,
    lingsha::LingshaState,
    march_hunt::MarchHuntState,
    misha::MishaState,
    moze::MozeState,
    pearl::PearlState,
    phainon::PhainonState,
    qingque::QingqueState,
    rappa::RappaState,
    rin::RinState,
    robin::RobinState,
    robin_sunny::RobinSunnyState,
    ruan_mei::RuanMeiState,
    saber::SaberState,
    seele::SeeleState,
    silver_wolf_999::SilverWolf999State,
    sparkle::SparkleState,
    sparxie::SparxieState,
    sunday::SundayState,
    sushang::SushangState,
    the_herta::TheHertaState,
    topaz::TopazState,
    trailblazer_destruction::DestructionTrailblazerState,
    trailblazer_elation::ElationTrailblazerState,
    trailblazer_harmony::HarmonyTrailblazerState,
    trailblazer_preservation::PreservationTrailblazerState,
    trailblazer_remembrance::RemembranceTrailblazerState,
    tribbie::TribbieState,
    welt::WeltState,
    xueyi::XueyiState,
    yanqing::YanqingState,
    yukong::YukongState,
    yunli::YunliState,
};
pub(super) use {
    gallagher::GallagherState, luocha::LuochaState, lynx::LynxResponse, mydei::MydeiState,
};
pub(super) use {
    mechanics::{Mechanics, MechanicsStats},
    types::{MemospriteProfile, OfficialAbility, OfficialKit, SkillPoints},
};

use crate::BattleError;

pub fn supports_official_dpr(form_id: &str) -> bool {
    kit_builder(form_id).is_some()
}

pub fn supports_official_dpr_variant(form_id: &str, variant: &str) -> bool {
    supports_official_dpr(form_id)
        && (variant == "base"
            || (variant == "novaflare"
                && matches!(
                    form_id,
                    "character.1005"
                        | welt::FORM
                        | black_swan::FORM
                        | blade::FORM
                        | firefly::FORM
                        | silver_wolf::FORM
                        | huohuo::FORM
                        | jingliu::FORM
                        | seele::FORM
                        | sparkle::FORM
                )))
}

pub(super) fn build(input: &OfficialCharacter) -> Result<OfficialKit, BattleError> {
    let build = kit_builder(&input.form_id)
        .ok_or_else(|| BattleError::UnsupportedData(format!("character form {}", input.form_id)))?;
    build(input)
}

type KitBuilder = fn(&OfficialCharacter) -> Result<OfficialKit, BattleError>;

fn kit_builder(form_id: &str) -> Option<KitBuilder> {
    match form_id {
        aeon_aha::FORM => Some(aeon_aha::build),
        pearl::FORM => Some(pearl::build),
        silver_wolf_999::FORM => Some(silver_wolf_999::build),
        archer::FORM => Some(archer::build),
        rin::FORM => Some(rin::build),
        aglaea::FORM => Some(aglaea::build),
        "character.1003" => Some(himeko::build),
        himeko_departure::FORM => Some(himeko_departure::build),
        sparxie::FORM => Some(sparxie::build),
        yao_guang::FORM => Some(yao_guang::build),
        welt::FORM => Some(welt::build),
        "character.1005" => Some(kafka::build),
        silver_wolf::FORM => Some(silver_wolf::build),
        "character.1008" => Some(arlan::build),
        "character.1009" => Some(asta::build),
        "character.1013" => Some(herta::build),
        "character.1101" => Some(bronya::build),
        seele::FORM => Some(seele::build),
        "character.1103" => Some(serval::build),
        "character.1104" => Some(gepard::build),
        "character.1106" => Some(pela::build),
        "character.1107" => Some(clara::build),
        "character.1108" => Some(sampo::build),
        "character.1109" => Some(hook::build),
        "character.1110" => Some(lynx::build),
        "character.1111" => Some(luka::build),
        "character.1112" => Some(topaz::build),
        qingque::FORM => Some(qingque::build),
        "character.1202" => Some(tingyun::build),
        jing_yuan::FORM => Some(jing_yuan::build),
        blade::FORM => Some(blade::build),
        blade_recast::FORM => Some(blade_recast::build),
        luocha::FORM => Some(luocha::build),
        "character.1206" => Some(sushang::build),
        "character.1207" => Some(yukong::build),
        fu_xuan::FORM => Some(fu_xuan::build),
        "character.1210" => Some(guinaifen::build),
        "character.1211" => Some(bailu::build),
        jingliu::FORM => Some(jingliu::build),
        xueyi::FORM => Some(xueyi::build),
        dan_heng_il::FORM => Some(dan_heng_il::build),
        dan_heng_permansor::FORM => Some(dan_heng_permansor::build),
        "character.1215" => Some(hanya::build),
        huohuo::FORM => Some(huohuo::build),
        hysilens::FORM => Some(hysilens::build),
        "character.1218" => Some(jiaoqiu::build),
        feixiao::FORM => Some(feixiao::build),
        lingsha::FORM => Some(lingsha::build),
        firefly::FORM => Some(firefly::build),
        "character.1223" => Some(moze::build),
        fugue::FORM => Some(fugue::build),
        dahlia::FORM => Some(dahlia::build),
        "character.1301" => Some(gallagher::build),
        argenti::FORM => Some(argenti::build),
        saber::FORM => Some(saber::build),
        gilgamesh::FORM => Some(gilgamesh::build),
        ashveil::FORM => Some(ashveil::build),
        evanescia::FORM => Some(evanescia::build),
        ruan_mei::FORM => Some(ruan_mei::build),
        aventurine::FORM => Some(aventurine::build),
        aventurine_surf::FORM => Some(aventurine_surf::build),
        "character.1305" => Some(dr_ratio::build),
        sparkle::FORM => Some(sparkle::build),
        black_swan::FORM => Some(black_swan::build),
        acheron::FORM => Some(acheron::build),
        robin::FORM => Some(robin::build),
        robin_sunny::FORM => Some(robin_sunny::build),
        "character.1312" => Some(misha::build),
        rappa::FORM => Some(rappa::build),
        sunday::FORM => Some(sunday::build),
        jade::FORM => Some(jade::build),
        the_herta::FORM => Some(the_herta::build),
        tribbie::FORM => Some(tribbie::build),
        mydei::FORM => Some(mydei::build),
        anaxa::FORM => Some(anaxa::build),
        phainon::FORM => Some(phainon::build),
        cipher::FORM => Some(cipher::build),
        cerydra::FORM => Some(cerydra::build),
        castorice::FORM => Some(castorice::build),
        hyacine::FORM => Some(hyacine::build),
        evernight::FORM => Some(evernight::build),
        cyrene::FORM => Some(cyrene::build),
        boothill::FORM => Some(boothill::build),
        yunli::FORM => Some(yunli::build),
        "dan_heng.hunt" => Some(dan_heng::build),
        march_hunt::FORM => Some(march_hunt::build),
        "march_7th.preservation" => Some(march_preservation::build),
        "natasha.abundance" => Some(natasha::build),
        trailblazer_destruction::FORM => Some(trailblazer_destruction::build),
        trailblazer_elation::FORM => Some(trailblazer_elation::build),
        trailblazer_harmony::FORM => Some(trailblazer_harmony::build),
        trailblazer_preservation::FORM => Some(trailblazer_preservation::build),
        trailblazer_remembrance::FORM => Some(trailblazer_remembrance::build),
        "character.1209" => Some(yanqing::build),
        _ => None,
    }
}
