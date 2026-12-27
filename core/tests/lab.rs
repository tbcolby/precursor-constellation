use constellation_core::{lab::Audit, optics::*, planning::Plan, *};
#[test]
fn pinned_body_and_subject_never_drift() {
    let mut a = App::default();
    a.demo("wide");
    let original = a.scene().headline;
    a.key('j', "", None);
    let pin = a.lab.pair().0.clone();
    for k in [F1, F2, '←', '↓', F1] {
        a.key(k, "", None);
        assert_eq!(a.lab.pair().0, &pin)
    }
    let candidate = a.lab.pair().1.clone();
    a.key(F3, "", None);
    assert_eq!(a.lab.pair(), (&candidate, &pin));
    a.key(F4, "", None);
    assert_eq!(a.scene().headline, original);
    assert_eq!(a.input, Input::default());
}
#[test]
fn ranked_losses_agree_with_raw_union() {
    let i = Input::default();
    let mut p = Plan::from_frame(i);
    for _ in 0..9 {
        for _ in 0..4 {
            let g = p.grid(i);
            let audit = Audit::run(i, &p);
            let mut hits = vec![0usize; g.count];
            let mut disk = 0;
            let panels = (0..g.count)
                .map(|_| {
                    let t = p.grid(i);
                    p.step(i, 1);
                    t
                })
                .collect::<Vec<_>>();
            for (j, t) in panels.iter().enumerate() {
                assert_eq!(g.at(j).center_x, t.center_x);
                assert_eq!(g.at(j).center_y, t.center_y);
            }
            for y in -100..100 {
                for x in -100..100 {
                    let (u, v) = (x as f64 + 0.5, y as f64 + 0.5);
                    if u * u + v * v >= 10000. {
                        continue;
                    }
                    disk += 1;
                    let mut seen = panels.iter().filter(|t| {
                        (t.center_x - u * g.diameter / 200.).abs() <= t.width / 2.
                            && (t.center_y - v * g.diameter / 200.).abs() <= t.height / 2.
                    });
                    let ix = seen.next().unwrap().index;
                    if seen.next().is_none() {
                        hits[ix] += 1
                    }
                }
            }
            let pct = |n: usize| n as f64 * 100. / disk as f64;
            assert!((pct(*hits.iter().max().unwrap()) - audit.worst_pct).abs() < 0.65);
            assert!((pct(hits[audit.worst_tile - 1]) - audit.worst_pct).abs() < 0.65);
            assert!((100. - pct(hits.iter().sum()) - audit.repeated_pct).abs() < 2.0);
            p.change_overlap(1)
        }
        p.change_size(1)
    }
}
