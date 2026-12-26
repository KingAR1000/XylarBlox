use super::noise::{Random, layered_noise, lerp, seamless_noise, smoothstep};
use super::{Frame, Scene};
use std::f64::consts::{FRAC_PI_2, TAU};

const WIDTH: usize = 1000;
const HEIGHT: usize = 625;
const WATERLINE: usize = 372;
const TRUNK_X: f64 = 262.0;
const CANOPY_CENTER: [f64; 2] = [262.0, 190.0];
const CANOPY_REACH: [f64; 2] = [212.0, 128.0];
const CLUSTERS: usize = 210;
const BLOSSOMS_PER_CLUSTER: usize = 85;
const PETALS: usize = 60;
const MIST_WIDTH: usize = 512;
const REFLECTION_SQUASH: f64 = 0.86;

#[derive(Clone, Copy, Default)]
struct Paint {
    tone: f32,
    cover: f32,
}

struct Petal {
    x: f64,
    y: f64,
    fall: f64,
    drift: f64,
    size: f64,
    spin: f64,
    tone: f64,
}

struct Garden {
    sky: Vec<f32>,
    tree: Vec<Paint>,
    reflection: Vec<Paint>,
    mist: Vec<f32>,
    petals: Vec<Petal>,
}

#[derive(Default)]
pub struct BlossomTree {
    garden: Option<Garden>,
}

fn dab(layer: &mut [Paint], x: f64, y: f64, radius: f64, tone: f64, strength: f64) {
    let reach = radius.ceil() as isize + 1;
    for row in y as isize - reach..=y as isize + reach {
        for column in x as isize - reach..=x as isize + reach {
            if !(0..WIDTH as isize).contains(&column) || !(0..HEIGHT as isize).contains(&row) {
                continue;
            }
            let distance = (column as f64 - x).hypot(row as f64 - y);
            let cover = ((radius + 0.5 - distance).clamp(0.0, 1.0) * strength) as f32;
            let paint = &mut layer[row as usize * WIDTH + column as usize];
            let total = cover + paint.cover * (1.0 - cover);
            if total > 0.0 {
                paint.tone =
                    (tone as f32 * cover + paint.tone * paint.cover * (1.0 - cover)) / total;
                paint.cover = total;
            }
        }
    }
}

fn grow(
    layer: &mut [Paint],
    random: &mut Random,
    from: [f64; 2],
    angle: f64,
    length: f64,
    width: f64,
) {
    if width < 0.7 {
        return;
    }
    let [mut x, mut y] = from;
    let mut heading = angle;
    let steps = length as usize;
    for step in 0..steps {
        heading += random.between(-0.045, 0.045);
        x += heading.cos();
        y -= heading.sin();
        let thickness = width * lerp(1.0, 0.68, step as f64 / steps as f64);
        dab(layer, x, y, thickness, 34.0, 1.0);
        dab(layer, x - thickness * 0.4, y, thickness * 0.35, 78.0, 0.6);
    }
    let branches = if random.unit() < 0.35 { 3 } else { 2 };
    for branch in 0..branches {
        let spread = random.between(0.28, 0.62) * if branch % 2 == 0 { 1.0 } else { -1.0 };
        let leaning = lerp(heading + spread, FRAC_PI_2, 0.06);
        let shorter = length * random.between(0.68, 0.86);
        grow(layer, random, [x, y], leaning, shorter, width * 0.64);
    }
}

fn plant_tree() -> Vec<Paint> {
    let mut random = Random::seeded(4242);
    let mut layer = vec![Paint::default(); WIDTH * HEIGHT];
    let base = [TRUNK_X, WATERLINE as f64 - 2.0];
    for root in 0..9 {
        let offset = (f64::from(root) - 4.0) * 4.0;
        dab(
            &mut layer,
            base[0] + offset,
            base[1],
            6.0 - offset.abs() * 0.25,
            34.0,
            1.0,
        );
    }

    let mut clusters: Vec<[f64; 3]> = (0..CLUSTERS)
        .map(|_| {
            let turn = random.between(0.0, TAU);
            let reach = random.unit().sqrt();
            let droop = if turn.sin() > 0.0 { 0.55 } else { 1.0 };
            [
                CANOPY_CENTER[0] + turn.cos() * reach * CANOPY_REACH[0],
                CANOPY_CENTER[1] + turn.sin() * reach * CANOPY_REACH[1] * droop,
                random.between(17.0, 32.0),
            ]
        })
        .collect();
    clusters.sort_by(|a, b| b[1].total_cmp(&a[1]));

    let (behind, front) = clusters.split_at(CLUSTERS / 3);
    bloom(&mut layer, &mut random, behind, 0.62);
    grow(&mut layer, &mut random, base, FRAC_PI_2 + 0.08, 62.0, 10.0);
    bloom(&mut layer, &mut random, front, 1.0);

    for _ in 0..420 {
        let x = TRUNK_X + (random.unit() + random.unit() - 1.0) * 190.0;
        let y = WATERLINE as f64 + random.between(-7.0, 3.0);
        let tone = random.between(16.0, 74.0);
        dab(&mut layer, x, y, random.between(1.5, 5.0), tone, 0.9);
    }
    layer
}

fn bloom(layer: &mut [Paint], random: &mut Random, clusters: &[[f64; 3]], light: f64) {
    for &[x, y, reach] in clusters {
        let height = 1.0 - (y - CANOPY_CENTER[1] + CANOPY_REACH[1]) / (2.2 * CANOPY_REACH[1]);
        for shadow in [true, false] {
            let count = if shadow {
                BLOSSOMS_PER_CLUSTER / 2
            } else {
                BLOSSOMS_PER_CLUSTER
            };
            for _ in 0..count {
                let turn = random.between(0.0, TAU);
                let away = random.unit().sqrt() * reach;
                let (dx, dy) = (turn.cos() * away * 1.25, turn.sin() * away * 0.8);
                let lit = 0.5 - dy / (1.9 * reach);
                let tone = if shadow {
                    random.between(44.0, 96.0)
                } else {
                    (112.0 + 96.0 * lit + 52.0 * height + random.between(-34.0, 26.0)).min(246.0)
                };
                let lowered = if shadow { 4.0 } else { 0.0 };
                let size = random.between(0.7, 2.3);
                dab(layer, x + dx, y + dy + lowered, size, tone * light, 0.92);
            }
        }
    }
}

fn mirror(tree: &[Paint]) -> Vec<Paint> {
    let rows = HEIGHT - WATERLINE;
    let mut reflection = vec![Paint::default(); WIDTH * rows];
    for row in 0..rows {
        let source = WATERLINE as f64 - row as f64 / REFLECTION_SQUASH;
        if source < 0.0 {
            break;
        }
        let reach = 2 + row / 22;
        let source_row = source as usize * WIDTH;
        for column in 0..WIDTH {
            let from = column.saturating_sub(reach);
            let to = (column + reach).min(WIDTH - 1);
            let nearby = &tree[source_row + from..=source_row + to];
            let count = nearby.len() as f32;
            let cover: f32 = nearby.iter().map(|paint| paint.cover).sum();
            let tone: f32 = nearby.iter().map(|paint| paint.cover * paint.tone).sum();
            if cover > 0.0 {
                reflection[row * WIDTH + column] = Paint {
                    tone: tone / cover,
                    cover: cover / count,
                };
            }
        }
    }
    reflection
}

impl Garden {
    fn new() -> Self {
        let tree = plant_tree();
        let sky = (0..WIDTH * WATERLINE)
            .map(|index| {
                let (x, y) = ((index % WIDTH) as f64, (index / WIDTH) as f64);
                let clouds = layered_noise(x / 210.0, y / 95.0, 3.3, 4);
                let high = 1.0 - y / WATERLINE as f64;
                let haze = 46.0 * (-high * WATERLINE as f64 / 20.0).exp();
                (17.0 + 30.0 * smoothstep(high * 1.2) + 34.0 * clouds * (0.35 + high) + haze)
                    .max(5.0) as f32
            })
            .collect();
        let mist = (0..MIST_WIDTH * (HEIGHT - WATERLINE))
            .map(|index| {
                let turn = (index % MIST_WIDTH) as f64 / MIST_WIDTH as f64;
                let row = (index / MIST_WIDTH) as f64;
                let near_shore = (-row / 34.0).exp();
                let banks = 0.5 + seamless_noise(turn, 1.1, row / 42.0, 4);
                (20.0 + 40.0 * near_shore + 62.0 * banks.max(0.0) * (0.3 + near_shore)) as f32
            })
            .collect();
        let mut random = Random::seeded(909);
        let petals = (0..PETALS)
            .map(|_| Petal {
                x: random.between(0.0, WIDTH as f64),
                y: random.between(0.0, HEIGHT as f64),
                fall: random.between(9.0, 24.0),
                drift: random.between(8.0, 26.0),
                size: random.between(1.5, 4.4),
                spin: random.between(0.5, 1.7),
                tone: random.between(120.0, 225.0),
            })
            .collect();
        Self {
            sky,
            reflection: mirror(&tree),
            tree,
            mist,
            petals,
        }
    }

    fn draw_above_water(&self, seconds: f64, pixels: &mut [u8]) {
        for (y, line) in pixels
            .as_chunks_mut::<WIDTH>()
            .0
            .iter_mut()
            .take(WATERLINE)
            .enumerate()
        {
            let height = (WATERLINE - y) as f64 / WATERLINE as f64;
            let wind = (seconds * 0.7 + y as f64 * 0.012).sin()
                + 0.5 * (seconds * 1.3 - y as f64 * 0.03).sin();
            let lean = 3.2 * height.powf(1.5) * wind + 8.0;
            let shift = lean as usize;
            let within = (lean - shift as f64) as f32;
            let sky = &self.sky[y * WIDTH..][..WIDTH];
            let tree = &self.tree[y * WIDTH..][..WIDTH];
            for (x, (pixel, sky)) in line.iter_mut().zip(sky).enumerate() {
                let near = tree[(x + 8).saturating_sub(shift).min(WIDTH - 1)];
                let far = tree[(x + 7).saturating_sub(shift).min(WIDTH - 1)];
                let near_cover = near.cover * (1.0 - within);
                let far_cover = far.cover * within;
                let bare = 1.0 - near_cover - far_cover;
                *pixel = (sky * bare + near.tone * near_cover + far.tone * far_cover) as u8;
            }
        }
    }

    fn draw_water(&self, seconds: f64, pixels: &mut [u8]) {
        for (row, line) in pixels
            .as_chunks_mut::<WIDTH>()
            .0
            .iter_mut()
            .skip(WATERLINE)
            .enumerate()
        {
            let depth = row as f64;
            let ripple = (0.8 + depth * 0.022)
                * ((depth * 0.55 - seconds * 1.9).sin()
                    + 0.6 * (depth * 0.21 + seconds * 1.1).sin());
            let flow = seconds * (3.0 + depth * 0.05) + 1000.0;
            let mist = &self.mist[row * MIST_WIDTH..][..MIST_WIDTH];
            let reflection = &self.reflection[row * WIDTH..][..WIDTH];
            let fade = (0.86 - depth / 480.0) as f32;
            let start = flow as usize;
            let within = (flow - start as f64) as f32;
            let offset = ripple.round() as isize;
            for (x, pixel) in line.iter_mut().enumerate() {
                let near = mist[(x + start) / 2 % MIST_WIDTH];
                let far = mist[(x + start + 2) / 2 % MIST_WIDTH];
                let step = (((x + start) % 2) as f32 + within) / 2.0;
                let surface = near + (far - near) * step;
                let mirrored =
                    reflection[(x as isize + offset).clamp(0, WIDTH as isize - 1) as usize];
                let cover = mirrored.cover * fade;
                *pixel = (surface * (1.0 - cover) + mirrored.tone * 0.86 * cover) as u8;
            }
        }
    }

    fn draw_petals(&self, seconds: f64, pixels: &mut [u8]) {
        for petal in &self.petals {
            let sway = 14.0 * (seconds * petal.spin * 0.6 + petal.x).sin();
            let x = (petal.x + petal.drift * seconds + sway).rem_euclid(WIDTH as f64);
            let y = (petal.y + petal.fall * seconds).rem_euclid(HEIGHT as f64);
            let (sine, cosine) = (seconds * petal.spin + petal.y).sin_cos();
            let flutter = 0.35 + 0.5 * (seconds * petal.spin * 1.7 + petal.x).sin().abs();
            let reach = petal.size as isize + 2;
            for row in y as isize - reach..=y as isize + reach {
                for column in x as isize - reach..=x as isize + reach {
                    if !(0..WIDTH as isize).contains(&column)
                        || !(0..HEIGHT as isize).contains(&row)
                    {
                        continue;
                    }
                    let (dx, dy) = (column as f64 - x, row as f64 - y);
                    let along = dx * cosine + dy * sine;
                    let across = (dy * cosine - dx * sine) / flutter;
                    let cover = (petal.size + 0.5 - along.hypot(across)).clamp(0.0, 1.0);
                    let pixel = &mut pixels[row as usize * WIDTH + column as usize];
                    *pixel = lerp(f64::from(*pixel), petal.tone, cover * 0.9) as u8;
                }
            }
        }
    }
}

impl Scene for BlossomTree {
    fn size(&self, _: &Frame) -> (usize, usize) {
        (WIDTH, HEIGHT)
    }

    fn draw(&mut self, frame: &Frame, pixels: &mut [u8]) {
        let garden = self.garden.get_or_insert_with(Garden::new);
        garden.draw_above_water(frame.seconds, pixels);
        garden.draw_water(frame.seconds, pixels);
        garden.draw_petals(frame.seconds, pixels);
    }
}
