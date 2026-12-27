use constellation_core::{optics::*, planning::Plan, records::Plate, *};

fn hit(a: &mut App, c: char) {
    assert_eq!(a.key(c, "", None), None)
}

#[test]
fn grids_cover_without_an_extra_row_or_column() {
    let mut total = 0usize;
    let mut largest = 0;
    for body in BODIES {
        for glass in GLASS {
            for angle_mdeg in (480..=560).step_by(5) {
                for margin_pct in (0..=20).step_by(5) {
                    let input = Input {
                        body,
                        glass,
                        angle_mdeg,
                        margin_pct,
                    };
                    let mut plan = Plan::from_frame(input);
                    for _ in 0..9 {
                        let s = plan.result(input);
                        let b = plan.budget(input);
                        assert_eq!(b.seconds.is_some(), s.verdict == "Fits");
                        let candidates = plan.solutions(input);
                        assert!(candidates.windows(2).all(|w| w[0].focal_mm > w[1].focal_mm));
                        for _ in 0..4 {
                            let g = plan.grid(input);
                            for (n, width, step) in
                                [(g.cols, g.width, g.step_x), (g.rows, g.height, g.step_y)]
                            {
                                let extent = width + (n - 1) as f64 * step;
                                assert!(extent + 1e-8 >= s.diameter_px);
                                assert!(n == 1 || extent - step < s.diameter_px);
                                assert!(step > 0. && step < width)
                            }
                            assert_eq!(g.count == 1, s.verdict == "Fits");
                            let d = g.diagram();
                            assert_eq!(d.boxes.len(), g.count);
                            for [x, y, r, t] in d.boxes {
                                assert!(x >= 0 && x < r && r <= 276 && y >= 0 && y < t && t <= 146)
                            }
                            total += 1;
                            largest = largest.max(g.count);
                            plan.change_overlap(1);
                        }
                        plan.change_size(1);
                    }
                    assert!(plan.is_moon());
                }
            }
        }
    }
    println!("{total} grids, largest {largest} tiles");
    assert_eq!(total, 36720);
}
#[test]
fn serpentine_is_reversible_and_all_centers_are_unique() {
    let i = Input {
        margin_pct: 20,
        ..Input::default()
    };
    let mut p = Plan::from_frame(i);
    p.change_size(-1);
    p.change_overlap(-1);
    p.change_overlap(-1);
    let mut points = std::collections::HashSet::new();
    let start = p.grid(i);
    assert!(start.count > 255);
    for step in 0..start.count {
        let q = p.grid(i);
        assert_eq!(step, q.index);
        assert!(points.insert((q.col, q.row)));
        p.step(i, 1);
        let next = p.grid(i);
        if next.index != 0 {
            assert_eq!(q.col.abs_diff(next.col) + q.row.abs_diff(next.row), 1)
        }
    }
    assert_eq!(p.grid(i).index, 0);
    p.step(i, -1);
    let end = p.grid(i);
    assert_eq!(end.index + 1, start.count);
    assert!((end.center_y + start.center_y).abs() < 1e-8);
    p.change_overlap(1);
    assert_eq!(p.grid(i).index, 0)
}
#[test]
fn plan_requires_explicit_choice() {
    let mut a = App::default();
    let orig = a.input;
    hit(&mut a, 'p');
    assert!(a.scene().detail.contains("600 mm"));
    hit(&mut a, F3);
    let grid = a.plan.grid(a.input);
    assert_eq!((grid.cols, grid.rows), (1, 2));
    assert!(grid.center_y < 0.);
    hit(&mut a, F1);
    assert!(a.plan.grid(a.input).center_y > 0.);
    hit(&mut a, F4);
    hit(&mut a, F2);
    assert!(a.plan.budget(orig).seconds.is_none());
    hit(&mut a, F4);
    hit(&mut a, '→');
    hit(&mut a, F2);
    let a1 = a.plan.budget(orig).seconds.unwrap();
    hit(&mut a, F1);
    let a2 = a.plan.budget(orig).seconds.unwrap();
    assert_eq!(a2, a1 / 2);
    hit(&mut a, F4);
    assert_eq!(a.input, orig);
    hit(&mut a, '↑');
    assert_eq!(a.plan.subject(orig), "3 deg");
    hit(&mut a, 'k');
    assert_eq!(a.view, View::Plan);
    hit(&mut a, F4);
    assert_eq!(a.input, orig);
    hit(&mut a, 'P');
    hit(&mut a, '→');
    hit(&mut a, ENTER);
    assert_eq!(a.input.glass, Glass::Sigma600);
    assert_eq!(a.input.angle_mdeg, 500);
    assert!(a.book.is_empty());
    hit(&mut a, 's');
    hit(&mut a, '→');
    hit(&mut a, F4);
    assert_eq!(a.row, 0);
}
#[test]
fn old_book_full_note_parent_and_refresh() {
    let bytes = include_bytes!("../../docs/sample.json");
    let p = Plate::checked(bytes).unwrap();
    let mut a = App::default();
    a.load(vec![p.clone()], None);
    hit(&mut a, 'b');
    hit(&mut a, F3);
    assert!(a.scene().lines.contains(&"Original frame".into()));
    hit(&mut a, F4);
    hit(&mut a, ENTER);
    hit(&mut a, '→');
    hit(&mut a, F3);
    let note = "DKS ".repeat(78) + "last";
    assert!(a.replace_text(&note));
    let effect = a.key(ENTER, "aa11aa11aa11aa11aa11aa11", None).unwrap();
    a.done(effect);
    hit(&mut a, F4);
    hit(&mut a, F3);
    assert!(a
        .scene()
        .lines
        .iter()
        .any(|l| l.contains("Parent #fcf32dcb")));
    hit(&mut a, F1);
    hit(&mut a, F1);
    assert!(a.scene().lines.join("").ends_with("last"));
    let child = a.book[0].clone();
    a.load(vec![child.clone(), p], None);
    assert_eq!(a.scene().reference, Some(child.id.clone()));
    a.load(vec![child], None);
    hit(&mut a, F1);
    assert!(a.scene().lines.contains(&"Parent unavailable".into()));
    assert_eq!(a.book[0].annotation.text, note)
}

#[test]
fn lost_tile_math_agrees_with_independent_image_sampling() {
    let i = Input::default();
    let mut p = Plan::from_frame(i);
    let mut witnessed = [false; 3];
    let mut compared = 0;
    // Rasterize the union directly. Use actual panel footprints, without the
    // implementation's unique bounds, circles integral, or rounded drawing.
    for _ in 0..9 {
        for _ in 0..4 {
            let first = p.grid(i);
            let mut panels = Vec::new();
            for _ in 0..first.count {
                panels.push(p.grid(i));
                p.step(i, 1);
            }
            let mut total = 0usize;
            let mut unique = vec![0usize; panels.len()];
            for y in -100..100 {
                for x in -100..100 {
                    let a = x as f64 + 0.5;
                    let b = y as f64 + 0.5;
                    if a * a + b * b > 10000. {
                        continue;
                    }
                    let (u, v) = (a * first.diameter / 200., b * first.diameter / 200.);
                    let mut hits = panels.iter().filter(|g| {
                        (u - g.center_x).abs() < g.width / 2.
                            && (v - g.center_y).abs() < g.height / 2.
                    });
                    let index = hits.next().unwrap().index;
                    if hits.next().is_none() {
                        unique[index] += 1;
                    }
                    total += 1;
                }
            }
            for (k, g) in panels.iter().enumerate() {
                let loss = g.loss();
                assert!(
                    (loss - unique[k] as f64 / total as f64).abs() < 0.006,
                    "{g:?} loss {loss}"
                );
                assert!((g.loss() - panels[panels.len() - 1 - k].loss()).abs() < 1e-12);
                let mut d = g.diagram();
                g.shade_loss(&mut d);
                for [l, r, j] in d.hatch {
                    assert!(l < r && l >= 0 && r < 276 && (0..146).contains(&j));
                    for x in [l, r] {
                        assert!((x - 138).pow(2) + (j - 73).pow(2) <= d.radius.pow(2));
                    }
                }
                witnessed[if loss == 1. {
                    0
                } else if loss == 0. {
                    1
                } else {
                    2
                }] = true;
                compared += 1;
            }
            assert!(panels.iter().map(|g| g.loss()).sum::<f64>() <= 1. + 1e-10);
            p.change_overlap(1);
        }
        p.change_size(1);
    }
    assert_eq!(witnessed, [true; 3]);
    println!("{compared} panel removals compared");
}

#[test]
fn missing_panel_is_a_reversible_preview() {
    let mut a = App::default();
    assert!(a.demo("panels"));
    let s = a.scene();
    hit(&mut a, ENTER);
    let loss = a.plan.grid(a.input).loss();
    assert!((0.36..0.38).contains(&loss));
    assert!(a.missing);
    hit(&mut a, F4);
    assert_eq!(s.headline, a.scene().headline);
    hit(&mut a, 'x');
    hit(&mut a, F2);
    assert!(a.plan.grid(a.input).loss() < loss);
    hit(&mut a, ENTER);
    hit(&mut a, F4);
    assert_eq!(a.view, View::Frame);
    assert!(a.book.is_empty() && !a.missing);
    assert!(a.demo("loss") && a.missing);
    assert!(a.demo("panels") && !a.missing);
}

#[test]
fn displaced_panel_matches_union_and_first_gap() {
    let mut tested = 0usize;
    for body in BODIES {
        let i = Input {
            body,
            ..Input::default()
        };
        let mut p = Plan::from_frame(i);
        for _ in 0..9 {
            for _ in 0..4 {
                let mut panels = Vec::new();
                for _ in 0..p.grid(i).count {
                    panels.push(p.grid(i));
                    p.step(i, 1);
                }
                for g in &panels {
                    tested += 1;
                    assert_eq!(g.shifted_loss(0), 0.);
                    for dy in [-12000, 12000] {
                        assert!((g.shifted_loss(dy) - g.loss()).abs() < 1e-12);
                    }
                    if let Some((up, down)) = g.gap_limits() {
                        assert!(up < 0 && down > 0);
                        for edge in [up, down] {
                            assert!(g.shifted_loss(edge) > 0., "{edge} {g:?}");
                            assert!(g.shifted_loss(edge - edge.signum()) < 1e-12, "{edge} {g:?}");
                        }
                        let mirror = panels
                            .iter()
                            .find(|m| m.col == g.col && m.row + g.row + 1 == g.rows)
                            .unwrap();
                        assert_eq!(mirror.gap_limits(), Some((-down, -up)));
                    } else {
                        assert_eq!(g.loss(), 0.)
                    }
                }
                for (idx, dy) in [(0, 1300), (panels.len() / 2, -2400)] {
                    let moved = &panels[idx];
                    let (mut total, mut missing) = (0, 0);
                    for y in -80..80 {
                        for x in -80..80 {
                            let (x, y) = (x as f64 + 0.5, y as f64 + 0.5);
                            if x * x + y * y > 6400. {
                                continue;
                            }
                            let (u, v) = (x * moved.diameter / 160., y * moved.diameter / 160.);
                            total += 1;
                            if !panels.iter().any(|g| {
                                (u - g.center_x).abs() <= g.width / 2.
                                    && (v
                                        - g.center_y
                                        - if g.index == idx { dy as f64 } else { 0. })
                                    .abs()
                                        <= g.height / 2.
                            }) {
                                missing += 1;
                            }
                        }
                    }
                    assert!((moved.shifted_loss(dy) - missing as f64 / total as f64).abs() < 0.008);
                }
                p.change_overlap(1);
            }
            p.change_size(1);
        }
    }
    println!("{tested} placements, 144 independent rasterizations");
}
#[test]
fn vertical_shift_has_no_side_effects() {
    let mut a = App::default();
    assert!(a.demo("panels"));
    let frame = a.scene().headline;
    hit(&mut a, 'y');
    assert_eq!(a.offset_y, Some(0));
    hit(&mut a, F3);
    assert_eq!(a.offset_y, Some(1123));
    hit(&mut a, F3);
    assert_eq!(a.offset_y, Some(-1003));
    hit(&mut a, '→');
    assert!(a.scene().headline.starts_with("0.00%"));
    hit(&mut a, '↑');
    assert!(!a.scene().diagram.unwrap().hatch.is_empty());
    hit(&mut a, F4);
    assert_eq!(frame, a.scene().headline);
    hit(&mut a, 'Y');
    hit(&mut a, F2);
    hit(&mut a, F1);
    assert_eq!(a.plan.grid(a.input).overlap_pct, 35);
    hit(&mut a, ENTER);
    assert_eq!(frame, a.scene().headline);
    assert_eq!(a.plan.grid(a.input).overlap_pct, 25);
    assert!(a.book.is_empty() && a.offset_y.is_none());
}
