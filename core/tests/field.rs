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
