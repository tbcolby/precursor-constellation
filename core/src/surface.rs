//! Four-bit illustrative albedo, converted to horizontal ink spans. No per-pixel floats.
//! The cache contains exactly one centered disk and carries no personal data.
pub static SURFACE: &[u8; 8192] = include_bytes!("luna.bin");
const LIMIT: usize = 1536;
const SCREEN: [u8; 8] = [0, 8, 4, 12, 2, 10, 6, 14];
#[derive(Default)]
pub struct Disk {
    radius: u8,
    spans: Vec<[u8; 3]>,
    pub builds: usize,
}
impl Disk {
    pub fn rows(&mut self, radius: u8) -> &[[u8; 3]] {
        if radius == 0 || radius > 127 {
            return &[];
        }
        if self.radius != radius {
            self.builds += 1;
            self.radius = radius;
            self.spans.clear();
            if self.spans.capacity() == 0 {
                self.spans.reserve_exact(LIMIT)
            }
            let r = i32::from(radius);
            let mut point = [0usize; 255];
            for i in 0..=radius * 2 {
                point[i as usize] = i as usize * 127 / (2 * radius as usize);
            }
            let mut edge = 0;
            for j in 0..=2 * r {
                // Integer circle extent. Adjacent scanlines share the previous endpoint.
                let area = r * r - (j - r) * (j - r);
                while (edge + 1) * (edge + 1) <= area {
                    edge += 1
                }
                while edge * edge > area {
                    edge -= 1
                }
                let row = point[j as usize] * 64;
                let threshold = SCREEN[j as usize % 8];
                let (left, right) = ((r - edge) as usize, (r + edge) as usize);
                let mut start = None;
                for (i, &x) in point.iter().enumerate().take(right + 1).skip(left) {
                    let both = SURFACE[row + x / 2];
                    let shade = if x % 2 == 0 { both >> 4 } else { both & 15 };
                    let ink = threshold >= shade || i == left || i == right || radius <= 3;
                    if ink && start.is_none() {
                        start = Some(i)
                    }
                    if !ink || i == right {
                        let Some(a) = start.take() else { continue };
                        // Reserve room for at least one complete run on all remaining rows.
                        if self.spans.len() + ((2 * r - j) as usize) + 1 >= LIMIT {
                            self.spans.push([a as u8, right as u8, j as u8]);
                            break;
                        }
                        self.spans
                            .push([a as u8, (i - usize::from(!ink)) as u8, j as u8]);
                    }
                }
            }
        }
        &self.spans
    }
}
#[test]
fn ink_is_bounded_and_reusable() {
    let mut d = Disk::default();
    let mut most = 0;
    for r in 1..=127 {
        let rows = d.rows(r);
        most = most.max(rows.len());
        assert!(rows.len() < LIMIT);
        let mut seen = [false; 255];
        for &[start, end, row] in rows {
            assert!(start <= end && end <= r * 2 && row <= r * 2);
            seen[row as usize] = true;
            for i in [start, end] {
                assert!(
                    (i as i32 - r as i32).pow(2) + (row as i32 - r as i32).pow(2)
                        <= (r as i32).pow(2)
                );
            }
        }
        assert!(seen[..=2 * r as usize].iter().all(|s| *s));
        for _ in 0..10 {
            d.rows(r);
        }
        assert_eq!(d.builds, r as usize);
    }
    assert!(d.rows(255).is_empty());
    println!("peak {most} spans, {} at 124px", d.rows(124).len());
}
