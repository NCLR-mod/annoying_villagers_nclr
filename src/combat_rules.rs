pub fn hungry(hp: f32, max: f32) -> bool {
    hp > 0. && hp < max * 0.7
}
pub fn pearl(d: f64) -> bool {
    (100.0..=2304.0).contains(&d)
}
pub fn jump_roll(now: u64, id: u32) -> (bool, u64) {
    let mut x = now
        .wrapping_add(id as u64 * 7919)
        .wrapping_mul(0x9e3779b97f4a7c15);
    x ^= x >> 29;
    (x & 3 == 0, 15 + (x >> 8) % 31)
}
// Segment versus the actual entity hitbox expanded by the source goal's margin.
pub fn incoming(p: [f64; 3], v: [f64; 3], bounds: [[f64; 3]; 2]) -> Option<f64> {
    let mut enter = 0.0_f64;
    let mut exit = 8.0_f64;
    let mut d = 0.;
    let mut dot = 0.;
    for i in 0..3 {
        let offset = p[i] - (bounds[0][i] + bounds[1][i]) * 0.5;
        d += offset * offset;
        dot += offset * v[i];
        let lo = bounds[0][i] - 0.45 - p[i];
        let hi = bounds[1][i] + 0.45 - p[i];
        if v[i].abs() < 1e-6 {
            if lo > 0. || hi < 0. {
                return None;
            }
            continue;
        }
        let (a, b) = (lo / v[i], hi / v[i]);
        enter = enter.max(a.min(b));
        exit = exit.min(a.max(b));
        if enter > exit {
            return None;
        }
    }
    (d <= 144. && dot < 0.).then_some(enter)
}
#[test]
fn trajectory() {
    let b = [[-0.3, 0., -0.3], [0.3, 1.8, 0.3]];
    assert!(incoming([8., 1., 0.], [-1., 0., 0.], b).is_some());
    for (p, v) in [
        ([8., 1., 0.], [1., 0., 0.]),
        ([8., 1., 0.], [-0.5, 0., 0.]),
        ([7., 3., 0.], [-2., 0., 0.]),
        ([13., 1., 0.], [-3., 0., 0.]),
        ([4., 1., 0.], [0.; 3]),
    ] {
        assert!(incoming(p, v, b).is_none())
    }
}
#[test]
fn limits() {
    assert!(hungry(69., 100.));
    assert!(!hungry(70., 100.));
    assert!(!hungry(0., 100.));
    assert!(pearl(100.) && pearl(2304.) && !pearl(99.) && !pearl(2305.));
    let mut hits = 0;
    for i in 0..10000 {
        let (hit, n) = jump_roll(i * 10, 123);
        hits += hit as i32;
        assert!((15..=45).contains(&n))
    }
    assert!((2200..2800).contains(&hits));
}
pub fn toxic(time: u64, shot: u32) -> bool {
    let x = time.rotate_left(17) ^ u64::from(shot);
    x.wrapping_mul(0x9e3779b97f4a7c15) >> 63 == 1
}
#[test]
fn egg_chance() {
    let n = (0..10000).filter(|&i| toxic(10, i)).count();
    assert!((4950..5050).contains(&n));
}
