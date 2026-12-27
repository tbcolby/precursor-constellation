use constellation_core::{
    night::{CopyState, Night},
    optics::*,
    records::*,
    *,
};
use serde_json::{json, Value};
const ID: &str = "abcdef0123456789abcdef01";
const CHILD: &str = "123456789abcdef012345678";
fn send(a: &mut App, k: char) {
    if let Some(e) = a.key(k, ID, Some(42)) {
        a.done(e)
    }
}
#[test]
fn keys_and_drafts() {
    let mut a = App::default();
    for (c, row) in [('↑', 3), (ENTER, 0), ('↓', 1), ('↓', 2)] {
        send(&mut a, c);
        assert_eq!(a.row, row)
    }
    for _ in 0..25 {
        send(&mut a, ']')
    }
    assert_eq!(a.input.angle_mdeg, 560);
    for _ in 0..25 {
        send(&mut a, '[')
    }
    assert_eq!(a.input.angle_mdeg, 480);
    send(&mut a, 'r');
    send(&mut a, '←');
    assert_eq!(a.input.glass, Glass::Efs18);
    send(&mut a, '→');
    assert_eq!(a.input, Input::default());
    send(&mut a, 'z');
    assert_eq!(a.view, View::Frame);
    send(&mut a, F1);
    send(&mut a, F2);
    assert_eq!(a.view, View::Solve);
    send(&mut a, '→');
    assert_eq!(a.scene().detail, "1536 mm whole limit");
    send(&mut a, BACK);
    assert_eq!(a.view, View::Math);
    send(&mut a, F3);
    for c in "DKS B 123".chars() {
        send(&mut a, c)
    }
    assert_eq!(a.text(), Some("DKS B 123"));
    assert!(!a.replace_text(&"😺".repeat(81)));
    send(&mut a, F4);
    send(&mut a, 'l');
    send(&mut a, F2);
    send(&mut a, 's');
    send(&mut a, F4);
    assert_eq!((&a.link_draft[..], &a.draft[..]), ("s", "DKS B 123"));
    for id in [
        "poles", "back", "math", "drift", "bodies", "test", "visual", "link", "plate",
    ] {
        assert!(a.demo(id));
        let v = a.view;
        if v != View::Frame {
            send(&mut a, F4);
            assert_eq!(a.view, View::Frame)
        }
        assert!(a.demo(id));
        assert_eq!(a.view, v);
        assert_eq!(a.draft, "DKS B 123")
    }
    assert!(!a.demo("arbitrary"));
    assert_eq!(a.view, View::Keep);
}
#[test]
fn save_only_after_commit_and_restore() {
    let mut a = App::default();
    a.demo("test");
    send(&mut a, F3);
    a.replace_text("<stars> \"\u{263e}\"");
    a.input.glass = Glass::Sigma600;
    let e = a.key(ENTER, ID, Some(42)).unwrap();
    assert!(a.key(ENTER, ID, None).is_none());
    assert!(a.book.is_empty());
    let Effect::Write(p) = e.clone() else {
        panic!()
    };
    assert_eq!(p.input.glass, Glass::Se8);
    assert_eq!(p.measurement.as_ref().unwrap().px, 4600);
    let original = serde_json::to_vec(&p).unwrap();
    assert_eq!(Plate::checked(&original).unwrap(), *p);
    for n in 0..original.len() {
        assert!(Plate::checked(&original[..n]).is_none())
    }
    for (k, v) in [
        ("version", json!(2)),
        ("unexpected", json!(true)),
        ("id", json!("bad")),
        ("source", json!("physical")),
    ] {
        let mut j = json!(p);
        j[k] = v;
        assert!(Plate::checked(&serde_json::to_vec(&j).unwrap()).is_none())
    }
    a.fail("full");
    assert!(a.book.is_empty());
    assert_eq!(a.draft, p.annotation.text);
    assert_eq!(a.view, View::Keep);
    a.blocked = true;
    assert!(a.key(F1, ID, None).is_none());
    a.blocked = false;
    let retry = a.key(F1, ID, Some(42)).unwrap();
    assert_eq!(retry, e);
    a.done(retry);
    let mut b = App::default();
    b.load(vec![Plate::checked(&original).unwrap()], None);
    send(&mut b, '→');
    send(&mut b, F4);
    assert_eq!(b.scene().reference.as_deref(), Some(ID));
    send(&mut b, ENTER);
    assert_eq!(b.input, p.input);
    assert_eq!(b.measurement, p.measurement);
    b.row = 2;
    send(&mut b, '→');
    assert!(b.measurement.is_none());
    send(&mut b, F3);
    assert!(b.key(F1, ID, None).is_none());
    let child = b.key(F1, CHILD, Some(42)).unwrap();
    b.done(child);
    assert_eq!(b.book[0].parent.as_deref(), Some(ID));
    assert_ne!(b.book[0].annotation.id, b.book[1].annotation.id);
    assert_eq!(serde_json::to_vec(&b.book[1]).unwrap(), original);
    assert_eq!(b.book[0].input.angle_mdeg, 505);
    b.book.resize(MAX_BOOK, *p);
    send(&mut b, F3);
    assert!(b.key(ENTER, CHILD, None).is_none());
    assert!(Plate::checked(&vec![b' '; MAX_RECORD + 1]).is_none());
}
fn mask(ids: &Value) -> u16 {
    ids.as_array().unwrap().iter().fold(0, |bits, k| {
        let i = k
            .as_str()
            .unwrap()
            .strip_prefix("sim-")
            .unwrap()
            .parse::<u8>()
            .unwrap();
        assert!((1..=12).contains(&i));
        bits | 1 << (i - 1)
    })
}
#[test]
fn rehearsed_loss() {
    let trace: Value = serde_json::from_str(include_str!("night.json")).unwrap();
    let mut n = Night::default();
    for e in trace["events"].as_array().unwrap() {
        match e["type"].as_str().unwrap() {
            "snapshot" => assert!(n.snapshot(
                1,
                if e["id"] == "a" { 1 } else { 3 },
                mask(&e["captured"]),
                mask(&e["verified"])
            )),
            "cut" => n.cut(),
            "note" => {
                assert!(n.annotate(e["note_id"].as_str().unwrap(), e["text"].as_str().unwrap()))
            }
            "receipt" => assert!(n.receipt(1, 4, e["capture"].as_str().unwrap())),
            _ => panic!(),
        }
        assert_eq!(json!(n.counts()), e["expect"]);
        if !e["pending"].is_null() {
            assert_eq!(n.captured & !n.verified, mask(&e["pending"]))
        }
        let bytes = serde_json::to_vec(&n).unwrap();
        n = Night::checked(&bytes).unwrap();
        assert_eq!(n.last_tick, None);
    }
    let before = n.clone();
    n.cut();
    n.reconnect();
    assert!(!n.annotate("note-1", "conflict"));
    assert_eq!(before, n);
    assert!(!n.snapshot(1, 4, 0, 0));
    assert!(!n.snapshot(0, 5, 0, 0));
    assert_eq!(n, before);
    assert!(!n.acknowledge("note-1", 1, false));
    assert!(!n.acknowledge("note-1", 2, true));
    assert!(n.acknowledge("note-1", 1, true));
    assert!(n.acknowledge("note-1", 1, true));
}
#[test]
fn stale_and_unknown() {
    let mut a = App::default();
    send(&mut a, 'l');
    send(&mut a, F1);
    send(&mut a, F2);
    send(&mut a, F4);
    assert_eq!(a.night.counts(), (7, 7, 0, true));
    assert_eq!(a.night.status(8), CopyState::Unknown);
    assert!(!a.night.receipt(1, 4, "sim-08"));
    assert!(!a.night.snapshot(1, 9, 0xfff, 0xfff));
    send(&mut a, F3);
    assert_eq!(a.night.status(8), CopyState::Pending);
    assert_eq!(a.night.counts(), (12, 11, 0, false));
    assert!(!a.night.receipt(2, 4, "sim-08"));
    assert!(!a.night.receipt(1, 4, "sim-09"));
    send(&mut a, F3);
    assert_eq!(a.night.status(8), CopyState::Verified);
}
#[test]
fn round_trip_profiles() {
    for body in BODIES {
        for glass in GLASS {
            for angle_mdeg in (480..=560).step_by(5) {
                for margin_pct in (0..=20).step_by(5) {
                    let i = Input {
                        body,
                        glass,
                        angle_mdeg,
                        margin_pct,
                    };
                    let p = Plate::new(ID.into(), None, i, None, String::new(), None).unwrap();
                    assert_eq!(Plate::checked(&serde_json::to_vec(&p).unwrap()).unwrap(), p)
                }
            }
        }
    }
}
