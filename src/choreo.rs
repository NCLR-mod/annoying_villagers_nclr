pub type Point = [f64; 3];
pub fn motion(t: f32, style: i32) -> (f32, f32, f32, f32) {
    let t = t.clamp(0., 1.);
    let pulse = |lo: f32, hi: f32| {
        let x = ((t - lo) / (hi - lo)).clamp(0., 1.);
        x * x * (3. - 2. * x)
    };
    let load = pulse(0., 0.22);
    let cut = pulse(0.22, 0.57);
    let ease = pulse(0.57, 1.);
    let twist = load - 2. * cut + ease;
    let weight = load - ease;
    let side = match style {
        1 => -1.,
        2 => 0.18,
        _ => 1.,
    };
    let pitch = if style == 2 {
        -158. * weight + 101. * (cut - ease)
    } else {
        -104. * weight + 48. * (cut - ease)
    };
    (weight, twist * side * 27., -twist * side * 54., pitch)
}
pub fn crescent(p: Point, q: Point, style: i32) -> Vec<Point> {
    let dx = q[0] - p[0];
    let dz = q[2] - p[2];
    let d = dx.hypot(dz);
    let (cx, cz) = if d < 0.01 { (0., 1.) } else { (dx / d, dz / d) };
    let radius = (d - 0.15).clamp(0.8, 2.35);
    (0..15)
        .map(|i| {
            let u = (i as f64 - 7.) / 7.;
            let angle = u * 1.12;
            let (sn, cs) = angle.sin_cos();
            let (f, r, y) = match style {
                2 => (0.45 + cs * radius * 0.7, sn * 0.23, 1.38 - u * 1.23),
                1 => (cs * radius, sn * radius, 1.03 - u * 0.62),
                _ => (cs * radius, sn * radius, 1.03 + u * 0.42),
            };
            [p[0] + cx * f - cz * r, p[1] + y, p[2] + cz * f + cx * r]
        })
        .collect()
}
pub fn ring(p: Point, r: f64) -> Vec<Point> {
    (0..16)
        .map(|i| {
            let a = i as f64 * std::f64::consts::TAU / 16.;
            [p[0] + r * a.cos(), p[1] + 0.13, p[2] + r * a.sin()]
        })
        .collect()
}
#[test]
fn return_to_rest() {
    for s in 0..3 {
        for t in [0., 1.] {
            assert_eq!(motion(t, s), (0., 0., 0., 0.))
        }
        assert!(motion(0.3, s).3 < -90.);
    }
    assert!(motion(0.3, 0).1 * motion(0.3, 1).1 < 0.);
}
#[test]
fn bounded() {
    for s in 0..3 {
        for q in [[0.; 3], [40., 0., 0.], [0., 0., -9.]] {
            let points = crescent([0.; 3], q, s);
            assert_eq!(points.len(), 15);
            assert!(points.iter().all(|p| p[0].hypot(p[2]) < 2.5 && p[1] > 0.));
        }
    }
    assert_eq!(ring([0.; 3], 1.).len(), 16);
}
