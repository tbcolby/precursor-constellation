use constellation_core::optics::*;
#[test]
fn reference_grid() {
    let mut count = 0;
    for line in include_str!("optics.csv").lines().skip(1) {
        let v: Vec<_> = line.split(',').collect();
        let a = |j: usize| v[j].parse::<f64>().unwrap();
        let i = Input {
            body: BODIES[a(0) as usize],
            glass: GLASS[a(1) as usize],
            angle_mdeg: a(6) as u16,
            margin_pct: a(7) as u8,
        };
        let r = i.predict().unwrap();
        assert_eq!(
            [r.focal_mm, r.width_mm, r.height_mm, r.width_px as f64],
            [a(2), a(3), a(4), a(5)]
        );
        assert_eq!(r.verdict, v[15]);
        for (j, x) in r.numbers().iter().enumerate() {
            let y = a(j + 8);
            assert!((x - y).abs() <= 1e-9 * y.abs().max(1.), "{line} column {j}");
        }
        count += 1
    }
    assert_eq!(count, 1020);
}
#[test]
fn boundaries() {
    let i = Input::default();
    let r = i.predict().unwrap();
    assert!(!r.clip_x && r.clip_y);
    assert_eq!(r.headline(), "119.01%");
    let f = |h| solve(22.3, h, 6000, 2032., 0.5, 0.).unwrap();
    assert_eq!(f(r.diameter_mm).verdict, "Fits");
    assert!(f(r.diameter_mm - 1e-10).clip_y);
    assert!(!f(r.diameter_mm + 1e-10).clip_y);
    assert!(solve(14.9, 22.3, 4000, 2032., 0.5, 0.).unwrap().clip_x);
    for x in [0., -1., f64::NAN, f64::INFINITY, f64::MAX] {
        assert!(solve(x, 14.9, 6000, 2032., 0.5, 0.).is_none());
        assert!(solve(22.3, 14.9, 6000, x, 0.5, 0.).is_none());
        assert!(angle_factor(x).is_none());
    }
    assert!(angle_factor(180.).is_none());
    assert!(solve(22., 15., 0, 50., 0.5, 0.).is_none());
    assert!(solve(22., 15., 200, 50., 0.5, 0.5).is_none());
    assert!(serde_json::from_str::<Body>("\"bad\"").is_err());
    assert!(solve(22.3, 14.9, 6000, 1536., 0.5, 0.05).unwrap().verdict == "Fits");
    assert_eq!(
        solve(22.3, 14.9, 6000, 1537., 0.5, 0.05).unwrap().verdict,
        "Margin lost"
    );
    let mut limit = f64::MAX;
    for m in (0..=20).step_by(5) {
        let n = Input { margin_pct: m, ..i }.predict().unwrap();
        assert!(n.limit_mm < limit);
        limit = n.limit_mm;
    }
    let mut last = (0., 180.);
    for f in [18., 55., 150., 300., 600., 2032.] {
        let s = solve(22.3, 14.9, 6000, f, 0.5, 0.).unwrap();
        assert!(s.diameter_px > last.0 && s.field_x_deg < last.1);
        last = (s.diameter_px, s.field_x_deg);
    }
}
#[test]
fn estimates() {
    let i = Input::default();
    let e = |p| chord(i, p, Evidence::Fixture).unwrap().estimated_mm;
    assert!(e(4590) < e(4600) && e(4600) < e(4610));
    assert!((e(4600) - 1959.12).abs() < 0.01);
    assert!(chord(i, 4600, Evidence::Unknown).is_none());
    assert!(chord(i, 0, Evidence::BothLimbsOriginal).is_none());
    assert!(chord(i, 6001, Evidence::BothLimbsOriginal).is_none());
    for mm in EYE {
        assert_eq!(
            visual(mm, true).unwrap().0,
            2. * visual(mm, false).unwrap().0
        )
    }
}
