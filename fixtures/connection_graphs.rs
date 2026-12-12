use super::connection_cases::{request, Request};

pub const SEEDS: [u64; 2] = [60, 7];
pub const FAST_COUNT: usize = 512;
const INVALID_HEADINGS: [u64; 6] = [33, 32, 34, 255, 256, (1 << 48) - 1];

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % n
    }

    fn pick<T: Copy>(&mut self, choices: &[T]) -> T {
        choices[self.below(choices.len() as u64) as usize]
    }
}

fn field(items: impl IntoIterator<Item = impl ToString>) -> String {
    let text = items
        .into_iter()
        .map(|item| item.to_string())
        .collect::<Vec<_>>()
        .join(",");
    if text.is_empty() {
        "-".into()
    } else {
        text
    }
}

fn heading(rng: &mut Rng, label: &str, index: usize) -> String {
    let mode = index % 8;
    let round = index / 8;
    let requested = rng.below(32) as i32;
    let turn = rng.pick(&[
        -2_147_483_616,
        -97,
        -33,
        -16,
        -1,
        0,
        1,
        16,
        31,
        32,
        65,
        2_147_483_616,
    ]) + rng.below(32) as i32 * if requested < 16 { 1 } else { -1 };
    let turn = turn.clamp(-2_147_483_616, 2_147_483_616);
    let mut start = (requested - turn).rem_euclid(32) as u64;
    let max = rng.pick(&[0, 1, 14, 15, 16, 16, 17, 31, 255]);
    let offsets: &[i32] = match mode {
        0 | 1 => &[1, 1, 2, -2, -16, 15, -15],
        2 | 3 => &[16],
        4 => &[0, 1, -1, 15, -15, 16],
        _ => &[1, 2, 14, -14, 15, -15, 16],
    };
    let mut exits = (0..3 + rng.below(22))
        .map(|_| (requested + rng.pick(offsets)).rem_euclid(32) as u64)
        .collect::<Vec<_>>();
    let name = match mode {
        0 => {
            exits.push(requested as u64);
            "requested-last"
        }
        1 => "ambiguous-candidates",
        2 | 3 => "repeated-half-turn",
        4 => "long-exits",
        5 => {
            start = INVALID_HEADINGS[round % INVALID_HEADINGS.len()];
            "invalid-start"
        }
        _ => {
            let position = match (round / INVALID_HEADINGS.len() + usize::from(mode == 6)) % 3 {
                0 => 0,
                1 => exits.len() / 2,
                _ => exits.len(),
            };
            exits.insert(position, INVALID_HEADINGS[round % INVALID_HEADINGS.len()]);
            "invalid-exit"
        }
    };
    format!("H {label}/{name} {start} {turn} {max} {}", field(exits))
}

fn plan(rng: &mut Rng, label: &str, index: usize) -> String {
    let mode = index % 8;
    let (dx, dz, side, back) = rng.pick(&[
        (0, -1, 'N', 'S'),
        (1, 0, 'E', 'W'),
        (0, 1, 'S', 'N'),
        (-1, 0, 'W', 'E'),
    ]);
    let x = rng.below(17) as i32 - 8;
    let z = rng.below(17) as i32 - 8;
    let random_reach = 1 + rng.below(399) as i32;
    let reach = match mode {
        6 | 7 => 0,
        _ => rng.pick(&[1, 2, 3, 4, 399, random_reach]),
    };
    let low = rng.pick(&[-32768, -400, -2, 0, 32766 - reach]);
    let low_id = 1 + rng.below(184);
    let high_id = low_id + 1 + rng.below(40);
    let [first, second] = rng.pick(&[[low_id, high_id], [high_id, low_id]]);
    let mut floors = vec![(first, x, z, low), (second, x + dx, z + dz, low + reach)];
    let mut boundaries = Vec::new();
    let mut portals = Vec::new();
    let name = match mode {
        0 | 5 => {
            floors.extend([
                (high_id + 1, x + dx, z + dz, low + reach - 1),
                (high_id + 2, x + dx, z + dz, low + reach + 1),
                (high_id + 3, x, z, low + 1),
            ]);
            let faces = [None, Some("wall"), Some("door"), Some("open")];
            let pair = (index / 8 + 8 * usize::from(mode == 5)) % 16;
            boundaries.extend(
                [
                    (first, side, faces[pair / 4]),
                    (second, back, faces[pair % 4]),
                ]
                .into_iter()
                .filter_map(|(id, side, face)| Some((id, side, face?))),
            );
            "stacked"
        }
        1 => {
            boundaries.extend([
                (first, back, "open"),
                (second, back, "door"),
                (first, side, "door"),
            ]);
            "doors-both-faces"
        }
        2 => "exact-reach",
        3 => {
            portals.extend([(first, second), (second, second), (first, second)]);
            for _ in 0..rng.below(6) {
                portals.push((rng.pick(&[first, second]), rng.pick(&[first, second])));
            }
            "repeated-portals"
        }
        4 => {
            match (index / 8) % 6 {
                0 => floors[1].0 = first,
                1 => floors[1] = (second, x, z, low),
                2 => boundaries.push((0, side, "door")),
                3 => portals.push((first, 0)),
                4 => portals.push((0, second)),
                _ => {
                    floors[1].3 = low;
                    boundaries.extend([(first, side, "open"), (second, back, "door")]);
                }
            }
            "malformed-plan"
        }
        6 => {
            boundaries.push(rng.pick(&[
                (first, side, "door"),
                (second, back, "wall"),
                (second, back, "open"),
            ]));
            "level-edge"
        }
        _ => {
            floors[1] = (second, x + 2 * dx, z + 2 * dz, low);
            match rng.below(4) {
                0 => floors.clear(),
                1 => floors[1] = (second, x, z, low + 1),
                2 => floors[1] = (second, x + 1, z + 1, low),
                _ => {}
            }
            "apart"
        }
    };
    if rng.below(2) == 0 {
        floors.reverse();
    }
    if rng.below(2) == 0 {
        boundaries.reverse();
    }
    let floors = field(
        floors
            .into_iter()
            .map(|(id, x, z, level)| format!("{id}:{x}:{z}:{level}")),
    );
    let boundaries = field(
        boundaries
            .into_iter()
            .map(|(id, side, face)| format!("{id}:{side}:{face}")),
    );
    let portals = field(portals.into_iter().map(|(from, to)| format!("{from}:{to}")));
    format!("M {label}/{name} {reach} {floors} {boundaries} {portals}")
}

pub fn generated(seed: u64, count: usize) -> impl Iterator<Item = Result<Request, String>> {
    let mut rng = Rng(seed);
    (0..count).map(move |i| {
        let label = format!("generated/{seed}/{i}");
        let line = if i % 2 == 0 {
            heading(&mut rng, &label, i / 2)
        } else {
            plan(&mut rng, &label, i / 2)
        };
        request(&line).map_err(|e| format!("{line}: {e}"))
    })
}
