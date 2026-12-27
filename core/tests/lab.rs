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

#[test]
fn outages_are_unions() {
    use constellation_core::coverage::Coverage;
    let i = Input::default();
    let mut p = Plan::from_frame(i);
    for _ in 0..9 {
        for _ in 0..4 {
            let grid = p.grid(i);
            let mut c = Coverage::new(&grid);
            assert_eq!(c.gap(None), 0.);
            for j in 0..grid.count {
                c.select(j);
                c.toggle();
                assert!((c.gap(None) - grid.at(j).loss()).abs() < 1e-9);
                c.toggle();
            }
            for j in 0..grid.count {
                c.select(j);
                c.toggle()
            }
            assert!((c.gap(None) - 1.).abs() < 1e-9);
            c.clear();
            assert_eq!(c.gap(None), 0.);
            p.change_overlap(1)
        }
        p.change_size(1)
    }
    let mut app = App::default();
    app.demo("outages");
    assert!(app.scene().headline.contains("31.55"));
    app.key('→', "", None);
    app.key(F1, "", None);
    assert_eq!(app.scene().headline, "100.00% missing");
}

#[test]
fn marginal_gains_match_every_individual_return() {
    use constellation_core::coverage::Coverage;
    for body in BODIES {
        let i = Input {
            body,
            margin_pct: 20,
            ..Default::default()
        };
        let mut p = Plan::from_frame(i);
        p.change_size(-1);
        for _ in 0..4 {
            let g = p.grid(i);
            let mut c = Coverage::new(&g);
            for j in 0..g.count {
                if (j * 37) % 11 < 6 {
                    c.select(j);
                    c.toggle()
                }
            }
            let start = c.gap(None);
            let wins = c.gains();
            let best = c.best().unwrap();
            for j in c.missing().collect::<Vec<_>>() {
                c.select(j);
                c.toggle();
                let diff = start - c.gap(None);
                assert!((diff - wins[j]).abs() < 1e-9);
                assert!(diff <= best.1 + 1e-9);
                c.toggle();
            }
            c.recover();
            assert_eq!(best.0, c.cursor);
            assert!((start - c.gap(None) - best.1).abs() < 1e-9);
            assert!(c.bytes() < 37000);
            p.change_overlap(1)
        }
    }
}

#[test]
fn again_has_no_residual_scenario() {
    let mut a = App::default();
    assert!(a.demo("repair"));
    let frozen = serde_json::to_string(&a.scene()).unwrap();
    for prev in ["repair", "wide", "test", "offset", "risk", "panels"] {
        assert!(a.demo(prev));
        a.key('→', "", None);
        assert!(a.demo("repair"));
        assert_eq!(frozen, serde_json::to_string(&a.scene()).unwrap());
    }
}

#[test]
fn prefix_has_unique_tiles_and_counts_overlap_once() {
    use constellation_core::{clock::Route, coverage::Coverage};
    let mut app = App::default();
    app.demo("limit");
    for body in BODIES {
        let i = Input {
            body,
            margin_pct: 20,
            ..Input::default()
        };
        let mut p = Plan::from_frame(i);
        p.change_size(-1);
        p.change_overlap(1);
        p.change_overlap(1);
        let g = p.grid(i);
        for center in [false, true] {
            let mut x = Coverage::new(&g);
            let order = Route::simulate(&g, &x, center, 0, None);
            let mut ids = order.tiles.clone();
            ids.sort();
            assert_eq!(ids, (1..=g.count).collect::<Vec<_>>());
            for j in 0..g.count {
                x.select(j);
                x.toggle();
            }
            for k in 0..=g.count {
                let r = Route::simulate(&g, &x, center, k, None);
                assert!((r.covered_pct - 100. * (1. - x.gap(None))).abs() < 1e-8);
                if k < g.count {
                    x.select(order.tiles[k] - 1);
                    x.toggle()
                }
            }
        }
    }
    assert!(app.scene().detail.contains("6/77"));
    let old = app.scene().headline;
    app.key(F3, "", None);
    println!("One minute: rows {old}, center {}", app.scene().headline);
    assert_ne!(old, app.scene().headline);
}

#[test]
fn selector_matches_exhaustive_sort() {
    use constellation_core::fit::Choice;
    for body in BODIES {
        for margin_pct in [0, 10, 20] {
            let i = Input {
                body,
                margin_pct,
                ..Default::default()
            };
            let mut p = Plan::from_frame(i);
            for _ in 0..9 {
                let mut all = vec![];
                for _ in 0..6 {
                    for _ in 0..4 {
                        all.push(Audit::run(i, &p));
                        p.change_overlap(1);
                    }
                    p.change_lens(1);
                }
                all.sort_by_key(|a| {
                    (
                        std::cmp::Reverse(a.focal_mm),
                        (a.worst_pct * 1e9).round() as i64,
                        a.panels,
                        a.overlap_pct,
                    )
                });
                for cap in [0, 1, 2, 3, 4, 6, 9, 12, 16, 24, 48, 96, 300] {
                    for min in [15, 25, 35, 45, 46] {
                        let expected = all
                            .iter()
                            .filter(|a| a.panels <= cap && a.overlap_pct >= min)
                            .collect::<Vec<_>>();
                        let result = Choice::search(i, &p, cap, min);
                        assert_eq!(result.as_ref().map(|r| &r.audit), expected.first().copied());
                        if let Some(x) = result {
                            assert_eq!(x.eligible, expected.len());
                        }
                    }
                }
                p.change_size(1)
            }
        }
    }
}
#[test]
fn selection_preserves_pin() {
    let mut a = App::default();
    a.demo("cap");
    let pin = a.lab.pair().0.clone();
    a.key('←', "", None);
    assert!(a.scene().headline.contains("600 mm"));
    a.key(F3, "", None);
    assert_eq!(a.lab.pair().0, &pin);
    assert_eq!(a.lab.pair().1.focal_mm, 600);
}

#[test]
fn optical_codes_are_one_to_one_and_catch_every_single_digit_error() {
    let mut seen = std::collections::HashSet::new();
    for body in BODIES {
        for angle_mdeg in (480..=560).step_by(5) {
            for margin_pct in (0..=20).step_by(5) {
                for glass in GLASS {
                    let input = Input {
                        body,
                        glass,
                        angle_mdeg,
                        margin_pct,
                    };
                    let mut p = Plan::from_frame(input);
                    for _ in 0..9 {
                        for _ in 0..4 {
                            let code = p.field_code(input).unwrap();
                            assert!(seen.insert(code.clone()));
                            let (i, q) = Plan::from_field_code(&code).unwrap();
                            assert_eq!(i, input);
                            assert_eq!(q.subject(i), p.subject(i));
                            assert_eq!(q.glass(), glass);
                            assert_eq!(q.grid(i).overlap_pct, p.grid(i).overlap_pct);
                            let mut bytes = code.as_bytes().to_vec();
                            for j in 0..7 {
                                let before = bytes[j];
                                for n in b'0'..=b'9' {
                                    if n == before {
                                        continue;
                                    }
                                    bytes[j] = n;
                                    assert!(Plan::from_field_code(
                                        std::str::from_utf8(&bytes).unwrap()
                                    )
                                    .is_none());
                                }
                                bytes[j] = before;
                            }
                            p.change_overlap(1);
                        }
                        p.change_size(1);
                    }
                }
            }
        }
    }
    assert_eq!(seen.len(), 36720);
    for invalid in [
        "", "💫abc", "0000000", "1999990", "1 00000", "00000000", "1999999",
    ] {
        assert!(Plan::from_field_code(invalid).is_none());
    }
}

#[test]
fn code_is_a_preview_until_load_and_f4_restores_source() {
    let mut app = App::default();
    app.demo("recall");
    let before = app.lab.pair().0.clone();
    app.key(F3, "", None);
    assert_eq!(&before, app.lab.pair().0);
    assert!(app.scene().title.starts_with("FIELD CODE"));
    app.key(F2, "", None);
    assert!(app.scene().lines.contains(&"Canon 2000D".to_owned()));
    app.demo("code");
    let i = Input {
        body: Body::SonyPreview,
        glass: Glass::Ef300,
        margin_pct: 20,
        angle_mdeg: 530,
    };
    let mut p = Plan::from_frame(i);
    p.change_size(-1);
    let code = p.field_code(i).unwrap();
    for k in code.chars() {
        app.key(k, "", None);
    }
    assert_eq!(&before, app.lab.pair().0);
    app.key(F3, "", None);
    assert_eq!(app.lab.frame(), i);
    assert_eq!(app.lab.pair().0, &Audit::run(i, &p));
    assert_eq!(app.scene().body, i.body);
    app.key(F4, "", None);
    assert_eq!(app.view, View::Frame);
    assert_eq!(app.input, Input::default());
}

#[test]
fn study_replay_rederives_every_result() {
    use study::Study;
    for id in [
        "cap", "code", "repair", "range", "center", "outages", "risk",
    ] {
        let mut a = App::default();
        a.demo(id);
        for key in [F2, F1, '→', '↓', F3] {
            let study = a.lab.study().unwrap();
            let encoded = serde_json::to_vec_pretty(&study).unwrap();
            let lab = Study::replay(&encoded).unwrap();
            assert_eq!(lab.study().unwrap(), study);
            a.key(key, "", None);
        }
    }
    let mut a = App::default();
    a.demo("repair");
    let x = serde_json::to_value(a.lab.study().unwrap()).unwrap();
    for (path, bad) in [
        ("/source", "physical"),
        ("/schema", "v2"),
        ("/missing", "[1,1]"),
        ("/route/tiles/0", "0"),
        ("/a/panels", "0"),
        ("/clock/work_s", "0"),
        ("/b_code", "1000000"),
        ("/gain_pct", "1.1"),
        ("/range/low", "1000000"),
        ("/stop/total_s", "0"),
        ("/cap", "5"),
    ] {
        let mut y = x.clone();
        *y.pointer_mut(path).unwrap() = serde_json::from_str(bad).unwrap_or_else(|_| bad.into());
        assert!(
            Study::replay(&serde_json::to_vec(&y).unwrap()).is_none(),
            "{path}"
        );
    }
    assert!(Study::replay(&vec![0; Study::MAX + 1]).is_none());
}

#[test]
fn failed_attempts_exclude_future_tiles_and_reconcile() {
    for id in ["break", "rescue"] {
        let mut a = App::default();
        a.demo(id);
        for _ in 0..80 {
            let v = serde_json::to_value(a.lab.study().unwrap()).unwrap();
            let n = v["stop"]["completed"].as_u64().unwrap() as usize;
            let tiles: Vec<usize> = serde_json::from_value(v["route"]["tiles"].clone()).unwrap();
            let mut independent = coverage::Coverage::new(&a.lab.candidate().grid(a.lab.frame()));
            let missing = a.lab.coverage.missing().collect::<Vec<_>>();
            for tile in 0..tiles.len() {
                if missing.contains(&tile) || !tiles[..n].contains(&(tile + 1)) {
                    independent.select(tile);
                    independent.toggle();
                }
            }
            let mut gain = 0_f64;
            for &t in &tiles[..n] {
                if missing.contains(&(t - 1)) {
                    independent.select(t - 1);
                    independent.toggle();
                    let gap = independent.gap(None);
                    independent.toggle();
                    gain = gain.max(independent.gap(None) - gap);
                }
            }
            let r = &v["interrupted"];
            assert!(
                (r["usable_pct"].as_f64().unwrap() - 100. * (1. - independent.gap(None))).abs()
                    < 1e-8
            );
            assert!((r["gain_pct"].as_f64().unwrap() - 100. * gain).abs() < 1e-8);
            a.key('→', "", None);
        }
    }
}

#[test]
fn all_engraved_surfaces_fit_the_screen() {
    let check = |a: &App| {
        let s = a.scene();
        let drawing = &s.etch;
        assert_eq!(
            drawing.lines.is_empty(),
            s.diagram.is_some() || a.view == View::Frame
        );
        assert!(drawing.lines.len() <= 192 && drawing.caption.len() <= 30);
        for &[x, y, r, b] in &drawing.lines {
            assert!(
                x >= 0 && r >= 0 && x < 288 && r < 288 && y >= 0 && b >= 0 && y < 72 && b < 72,
                "{:?}",
                s.view
            );
        }
    };
    use View::*;
    for i in [
        Frame, Math, Solve, Compare, Test, Visual, Keep, Book, Help, Link, Note, Plan, Drift,
        Mosaic, Review, Lab,
    ] {
        let mut a = App::default();
        a.open(i);
        check(&a);
        if i == Lab {
            for j in 0..8 {
                a.lab.goto(j);
                check(&a);
                assert_eq!(a.scene().etch.page, j + 1)
            }
        }
    }
}
