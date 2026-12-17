//! QR Version 3-L, Byte-Modus, ein Reed-Solomon-Block, feste Maske 0.
use eframe::egui::*;
fn mul(mut x: u8, mut y: u8) -> u8 {
    let mut out = 0;
    while y != 0 {
        if y & 1 != 0 {
            out ^= x
        }
        y >>= 1;
        x = (x << 1) ^ if x >= 128 { 29 } else { 0 }
    }
    out
}
pub fn code(text: &str) -> [[bool; 29]; 29] {
    assert!(text.len() <= 53);
    let mut data = vec![0x40 | (text.len() >> 4) as u8];
    let mut tail = (text.len() as u8) << 4;
    for b in text.bytes() {
        data.push(tail | (b >> 4));
        tail = b << 4
    }
    data.push(tail);
    let n = data.len();
    for i in n..55 {
        data.push([236, 17][(i - n) % 2])
    }
    let mut g = [0u8; 15];
    g[14] = 1;
    let mut root = 1;
    for _ in 0..15 {
        for i in 0..15 {
            g[i] = mul(g[i], root) ^ g.get(i + 1).copied().unwrap_or(0)
        }
        root = mul(root, 2)
    }
    let mut ecc = [0u8; 15];
    for b in &data {
        let a = ecc[0] ^ b;
        ecc.rotate_left(1);
        ecc[14] = 0;
        for i in 0..15 {
            ecc[i] ^= mul(g[i], a)
        }
    }
    data.extend(ecc);
    let mut m = [[None; 29]; 29];
    for i in 0..29 {
        m[6][i] = Some(i % 2 == 0);
        m[i][6] = Some(i % 2 == 0)
    }
    for (x, y) in [(3usize, 3usize), (25, 3), (3, 25), (22, 22)] {
        for (j, row) in m.iter_mut().enumerate() {
            for (i, c) in row.iter_mut().enumerate() {
                let d = i.abs_diff(x).max(j.abs_diff(y));
                if x == 22 && d <= 2 {
                    *c = Some(d != 1)
                } else if x != 22 && d <= 4 {
                    *c = Some(d != 2 && d != 4)
                }
            }
        }
    }
    for i in 0..15 {
        let b = Some(0x77c4 & (1 << i) != 0);
        let (x, y) = match i {
            0..=5 => (8, i),
            6 => (8, 7),
            7 => (8, 8),
            8 => (7, 8),
            _ => (14 - i, 8),
        };
        m[y][x] = b;
        if i < 8 {
            m[8][28 - i] = b
        } else {
            m[14 + i][8] = b
        }
    }
    m[21][8] = Some(true);
    let mut k = 0;
    for pair in 0..14 {
        let right = 28 - 2 * pair - usize::from(pair >= 11);
        for j in 0..29 {
            let y = if pair % 2 == 0 { 28 - j } else { j };
            for x in [right, right - 1] {
                if m[y][x].is_none() {
                    let bit = data.get(k / 8).is_some_and(|b| b & (128 >> (k % 8)) != 0);
                    m[y][x] = Some(bit ^ ((x + y) % 2 == 0));
                    k += 1;
                }
            }
        }
    }
    debug_assert_eq!(k, 567);
    m.map(|r| r.map(Option::unwrap))
}
pub fn zeigen(ui: &mut Ui, t: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(185.), Sense::hover());
    ui.painter().rect_filled(rect, 0., Color32::WHITE);
    for (y, row) in code(t).iter().enumerate() {
        for (x, b) in row.iter().enumerate() {
            if *b {
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        rect.min + vec2((x + 4) as f32, (y + 4) as f32) * 5.,
                        Vec2::splat(5.),
                    ),
                    0.,
                    Color32::BLACK,
                );
            }
        }
    }
}
#[cfg(test)]
#[test]
fn papier() {
    let _ = code("cde:0/0123456789abcdef0123456789abcdef");
}
