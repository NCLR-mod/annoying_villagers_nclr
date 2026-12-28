use mod_api::*;
use std::collections::BTreeMap;
const PREFIX: &str = "annoying_villagers_nclr:encounter/";
fn theme(id: &str) -> Option<(&'static str, BossBarColor)> {
    use BossBarColor::*;
    Some(match id.strip_prefix("annoying_villagers_nclr:")? {
        "animation_entity_303" => ("实体303 · 心相试炼", White),
        "animation_grave" => ("格雷夫 · 反抗军", Red),
        "animation_mustard_hotdog" => ("热狗 · 烈焰傀儡", Red),
        "animation_mustard_blueberry" => ("蓝莓 · 附魔傀儡", Blue),
        "animation_mustard_doug" => ("道格 · 黑曜石护卫", Purple),
        "animation_mustard_netherite" => ("芥末 · 下界合金傀儡", White),
        "animation_mustard" => ("芥末 · 傀儡研究者", Blue),
        "animation_joe" => ("河豚乔 · 海洋之力", Yellow),
        "animation_notch" => ("Notch · 创世神", White),
        "animation_red_zombie" => ("红衣僵尸 · 指挥官", Red),
        "animation_villager_king" => ("村民国王", Yellow),
        "animation_dinnerbone" => ("Dinnerbone · 创世神", Purple),
        "angry_steve" => ("史蒂夫 · 暴怒", Red),
        "steve" => ("史蒂夫 · 传奇之剑", Yellow),
        "blue_demon" => ("蓝魔 · 雷霆", Blue),
        "bedrock_enchanted_golem" => ("附魔铁傀儡 · 电击", Blue),
        "bedrock_squall_golem" => ("暴风傀儡 · 风暴", White),
        "bedrock_axe_golem" => ("战斧铁傀儡 · 重装", Red),
        "iron_golem_warrior" => ("铁傀儡战士 · 铁壁", Red),
        "null" => ("Null · 虚无", White),
        "elite_raider" => ("精英袭击者", Red),
        "purple_villager_knight" => ("紫村骑将军", Purple),
        "villager_scout_captain" => ("村民侦察队长", Green),
        "herobrine_greg" => ("HIM · Greg", Yellow),
        "herobrine_7" => ("HIM · 七号", Red),
        "armored_herobrine" => ("HIM · 钻甲", Blue),
        "shadow_herobrine" => ("HIM · 暗影", Purple),
        "glaive_herobrine" => ("HIM · 镰影", Green),
        "reaper_herobrine" => ("HIM · 死神", Red),
        "swordsman_herobrine" => ("HIM · 蛇刃", Red),
        "sledgehammer_herobrine" => ("HIM · 影锤", Yellow),
        "aegis_herobrine" => ("HIM · 宙斯盾", White),
        "alex" => ("Alex", Green),
        "chris" => ("Chris", Yellow),
        "jev" => ("Jev", Blue),
        _ => return None,
    })
}
#[derive(Default)]
pub struct View(BTreeMap<String, (String, BossBarColor, i32, i32, Vec<PlayerRef>)>);
impl View {
    pub fn collect(
        &mut self,
        h: &dyn ServerHost,
        p: PlayerRef,
        at: [f64; 3],
        near: &[(EntityRef, [f64; 3], String)],
    ) {
        let mut list = vec![];
        for (e, pos, k) in near {
            let Some((name, color)) = theme(k) else {
                continue;
            };
            let d = super::dist2(at, *pos);
            if d > 24. * 24. {
                continue;
            }
            let Some(l) = h.living(*e) else { continue };
            let (Some(hp), Some(max)) = (l.health(h), l.max_health(h)) else {
                continue;
            };
            if hp <= 0. || max <= 0. {
                continue;
            }
            let phase=if super::boss_phase::supported(k){super::boss_phase::form(h,*e)}else{0};
            let name=match phase{1=>format!("{name} · 献祭中"),2=>format!("{name} · 第二形态"),_=>name.to_owned()};
            let fighting = phase==1||hp < max
                || l.last_attacker(h).is_some()
                || h.mob(*e).and_then(|m| m.target(h)).is_some();
            if !fighting && (d > 144. || matches!(super::team(k), Some(super::Team::Players))) {
                continue;
            }
            let Some(uuid) = e.known_uuid(h) else {
                continue;
            };
            list.push((!fighting, d, uuid, name, color, hp, max));
        }
        list.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
        for (_, _, uuid, name, color, hp, max) in list.into_iter().take(2) {
            let full = (max * 10.).round().max(1.) as i32;
            self.0
                .entry(format!("{PREFIX}{uuid:032x}"))
                .or_insert((
                    name,
                    color,
                    (hp * 10.).round().clamp(1., full as f32) as i32,
                    full,
                    vec![],
                ))
                .4
                .push(p);
        }
    }
    pub fn flush(self, h: &mut dyn ServerHost) {
        for b in h.boss_bars() {
            if b.id(h)
                .is_some_and(|id| id.starts_with(PREFIX) && !self.0.contains_key(&id))
            {
                b.remove(h);
            }
        }
        for (id, (name, color, value, max, viewers)) in self.0 {
            let b = if let Some(b) = h.boss_bar(&id) {
                b
            } else {
                let Ok(Some(b)) = h.create_boss_bar(&id, Text::literal(name.clone())) else {
                    continue;
                };
                b.set_color(h, color);
                b.set_overlay(h, BossBarOverlay::Progress);
                b
            };
            let title=Text::literal(name);
            if b.name(h).ok().flatten().as_ref()!=Some(&title){let _=b.set_name(h,title);}
            if b.max(h) != Some(max) {
                b.set_max(h, max);
            }
            if b.value(h) != Some(value) {
                b.set_value(h, value);
            }
            let current = b.players(h).unwrap_or_default();
            for &p in &current {
                if !viewers.iter().any(|v| v.uuid() == p.uuid()) {
                    b.remove_player(h, p);
                }
            }
            for p in viewers {
                if !current.iter().any(|v| v.uuid() == p.uuid()) {
                    b.add_player(h, p);
                }
            }
            if b.visible(h) != Some(true) {
                b.set_visible(h, true);
            }
        }
    }
}
