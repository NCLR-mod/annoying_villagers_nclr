//! Player-like NPCs: explicit compatibility design, not real connected players.
use super::Team;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    Low,
    Mid,
    High,
}
pub fn tier(id: &str) -> Option<Tier> {
    match id {
        "annoying_villagers_nclr:player_low" => Some(Tier::Low),
        "annoying_villagers_nclr:player_mid" => Some(Tier::Mid),
        "annoying_villagers_nclr:player_high" => Some(Tier::High),
        _ => None,
    }
}
pub fn damage(t: Tier) -> f32 {
    match t {
        Tier::Low => 3.,
        Tier::Mid => 5.,
        Tier::High => 8.,
    }
}
pub fn delay(t: Tier) -> u64 {
    match t {
        Tier::Low => 30,
        Tier::Mid => 20,
        Tier::High => 20,
    }
}
pub fn speed(t: Tier) -> f64 {
    match t {
        Tier::Low => 0.95,
        Tier::Mid => 1.10,
        Tier::High => 1.22,
    }
}
pub fn willing(
    t: Tier,
    side: Option<Team>,
    vanilla_enemy: bool,
    retaliated: bool,
    is_player: bool,
    player_attackable: bool,
    d2: f64,
) -> bool {
    if is_player || !player_attackable && side==Some(Team::Players) {
        return false;
    }
    let close = match t {
        Tier::Low => 12. * 12.,
        Tier::Mid => 12. * 12.,
        Tier::High => 20. * 20.,
    };
    if d2 > close {
        return false;
    }
    if matches!(side, Some(Team::Players)) {
        return false;
    }
    if retaliated {
        return true;
    }
    if t == Tier::Low && side.is_none() && !vanilla_enemy {
        return false;
    }
    side.is_some_and(|b|super::hostile(Team::Players,b)) || (side.is_none() && vanilla_enemy)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tiers_differ_and_do_not_target_creative() {
        assert!(willing(
            Tier::Low,
            Some(Team::Raider),
            false,
            false,
            false,
            false,
            16.
        ));
        assert!(willing(
            Tier::Low,
            Some(Team::Raider),
            false,
            true,
            false,
            false,
            16.
        ));
        assert!(willing(
            Tier::Mid,
            Some(Team::Raider),
            false,
            false,
            false,
            false,
            100.
        ));
        assert!(!willing(
            Tier::Mid,
            Some(Team::Raider),
            false,
            false,
            false,
            false,
            200.
        ));
        assert!(willing(
            Tier::High,
            Some(Team::Raider),
            false,
            false,
            false,
            false,
            200.
        ));
        assert!(!willing(Tier::High, None, false, true, true, false, 16.));
        assert!(!willing(Tier::High, None, false, true, true, true, 16.));
        assert!(!willing(
            Tier::High,
            Some(Team::Players),
            false,
            false,
            false,
            false,
            16.
        ));
    }
}

// Only rank targets already accepted by willing(). An ally's last attacker
// cannot turn a neutral player into a new enemy.
pub fn priority(t: Option<Tier>, self_defense: bool, ally_defense: bool) -> u8 {
    match t {
        Some(Tier::High) if self_defense => 2,
        Some(Tier::High) if ally_defense => 1,
        _ => 0,
    }
}
#[test]
fn support_only_prioritizes_existing_enemies() {
    assert!(priority(Some(Tier::High), false, true) > priority(Some(Tier::High), false, false));
    assert!(priority(Some(Tier::High), true, false) > priority(Some(Tier::High), false, true));
    assert_eq!(priority(Some(Tier::Mid), false, true), 0);
    assert!(!willing(Tier::High, None, false, false, true, true, 9.));
    assert!(!willing(
        Tier::High,
        Some(Team::Players),
        false,
        true,
        false,
        false,
        9.
    ));
}
