use super::noise::{Random, seamless_noise, smoothstep};
use super::{Frame, Scene};
use std::f64::consts::{PI, TAU};

const WIDTH: usize = 960;
const HEIGHT: usize = 600;
const CAMERA_DISTANCE: f64 = 17.0;
const CAMERA_TILT: f64 = 0.17;
const CAMERA_ROLL: f64 = 1.12;
const CENTER: [f64; 2] = [0.70, 0.31];
const VIEW_HEIGHT: f64 = 0.92;
const DISK: std::ops::Range<f64> = 2.7..10.5;
const LONGEST_PATH: u32 = 700;
const FARTHEST_REACH: f64 = 11.0;
const EMPTY_SPACE_STEP: f64 = 0.8;
const RINGS: usize = 256;
const RING_STEPS: usize = 1024;
const ORBIT_SPEED: f64 = 0.42;
const STARS: usize = 150;
const GLOW_RADIUS: usize = 16;
const BRIGHTEST: f32 = 238.0;
const EXPOSURE: f32 = 0.38;
const PLANET: [f64; 3] = [0.80, 0.80, 11.0];

struct DiskSample {
    pixel: u32,
    ring: f32,
    angle: f32,
    light: f32,
}

struct Universe {
    backdrop: Vec<f32>,
    samples: Vec<DiskSample>,
    rings: Vec<f32>,
}

#[derive(Default)]
pub struct BlackHole {
    universe: Option<Universe>,
    light: Vec<f32>,
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn trace(x: usize, y: usize) -> Vec<DiskSample> {
    let across = (x as f64 / WIDTH as f64 - CENTER[0]) * WIDTH as f64 / HEIGHT as f64;
    let down = y as f64 / HEIGHT as f64 - CENTER[1];
    let (roll_sin, roll_cos) = CAMERA_ROLL.sin_cos();
    let right = (across * roll_cos - down * roll_sin) * VIEW_HEIGHT;
    let up = -(across * roll_sin + down * roll_cos) * VIEW_HEIGHT;
    let (tilt_sin, tilt_cos) = CAMERA_TILT.sin_cos();

    let mut position = [0.0, CAMERA_DISTANCE * tilt_sin, -CAMERA_DISTANCE * tilt_cos];
    let length = (1.0 + right * right + up * up).sqrt();
    let mut direction = [
        right / length,
        (up * tilt_cos - tilt_sin) / length,
        (tilt_cos + up * tilt_sin) / length,
    ];
    let momentum = cross(position, direction);
    let bending = -1.5 * dot(momentum, momentum);

    let mut samples = Vec::new();
    let mut transparency = 1.0;
    for _ in 0..LONGEST_PATH {
        let radius = dot(position, position).sqrt();
        if radius < 1.02 || (radius > FARTHEST_REACH && dot(position, direction) > 0.0) {
            break;
        }
        let step = if radius > FARTHEST_REACH + EMPTY_SPACE_STEP {
            EMPTY_SPACE_STEP
        } else {
            (radius * 0.045).min(0.3)
        };
        let squared = radius * radius;
        let pull = bending / (squared * squared * radius);
        let previous = position;
        for axis in 0..3 {
            direction[axis] += position[axis] * pull * step;
            position[axis] += direction[axis] * step;
        }
        if previous[1] * position[1] >= 0.0 {
            continue;
        }
        let t = previous[1] / (previous[1] - position[1]);
        let hit_x = previous[0] + (position[0] - previous[0]) * t;
        let hit_z = previous[2] + (position[2] - previous[2]) * t;
        let distance = hit_x.hypot(hit_z);
        if !DISK.contains(&distance) {
            continue;
        }
        let depth = (distance - DISK.start) / (DISK.end - DISK.start);
        let edge = smoothstep(depth / 0.06) * smoothstep((1.0 - depth) / 0.55);
        let speed = (0.5 / (distance - 1.0)).sqrt();
        let approach = (hit_x * direction[2] - hit_z * direction[0]) / distance;
        let boost = (1.0 + 0.45 * speed * approach).powi(3);
        let light = 5.2 * (DISK.start / distance).powf(2.1) * edge * boost * transparency;
        transparency *= 1.0 - 0.75 * edge;
        samples.push(DiskSample {
            pixel: (y * WIDTH + x) as u32,
            ring: (depth * (RINGS - 2) as f64) as f32,
            angle: ((hit_z.atan2(hit_x) + PI) / TAU * RING_STEPS as f64) as f32,
            light: light as f32,
        });
    }
    samples
}

fn disk_texture() -> Vec<f32> {
    (0..RINGS * RING_STEPS)
        .map(|index| {
            let ring = (index / RING_STEPS) as f64;
            let turn = (index % RING_STEPS) as f64 / RING_STEPS as f64;
            let bands = seamless_noise(turn, 0.5, ring * 0.16, 3);
            let wisps = seamless_noise(turn, 5.0, ring * 0.33 + 90.0, 3);
            (0.62 + 0.75 * bands + 0.6 * wisps).max(0.06).powf(1.6) as f32
        })
        .collect()
}

fn blurred(source: &[f32]) -> Vec<f32> {
    let mut current = source.to_vec();
    for _ in 0..2 {
        for (stride, count, length, next) in [(1, HEIGHT, WIDTH, WIDTH), (WIDTH, WIDTH, HEIGHT, 1)]
        {
            let mut result = vec![0.0; current.len()];
            for line in 0..count {
                let start = line * next;
                let at =
                    |i: isize| current[start + i.clamp(0, length as isize - 1) as usize * stride];
                let reach = GLOW_RADIUS as isize;
                let mut sum: f32 = (-reach..=reach).map(at).sum();
                for i in 0..length as isize {
                    result[start + i as usize * stride] = sum / (2 * reach + 1) as f32;
                    sum += at(i + reach + 1) - at(i - reach);
                }
            }
            current = result;
        }
    }
    current
}

impl Universe {
    fn new() -> Self {
        let workers = std::thread::available_parallelism().map_or(2, |count| count.get().min(4));
        let samples: Vec<DiskSample> = std::thread::scope(|scope| {
            let workers: Vec<_> = (0..workers)
                .map(|worker| {
                    scope.spawn(move || {
                        (worker..HEIGHT)
                            .step_by(workers)
                            .flat_map(|y| (0..WIDTH).flat_map(move |x| trace(x, y)))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            workers
                .into_iter()
                .flat_map(|worker| worker.join().unwrap_or_default())
                .collect()
        });

        let mut average = vec![0.0; WIDTH * HEIGHT];
        for sample in &samples {
            average[sample.pixel as usize] += sample.light * 0.5;
        }
        let mut backdrop = blurred(&average);
        for light in &mut backdrop {
            *light = *light * 0.38 + 0.022;
        }
        let mut random = Random::seeded(77);
        for _ in 0..STARS {
            let pixel = (random.unit() * backdrop.len() as f64) as usize;
            if average[pixel] == 0.0 {
                backdrop[pixel] += random.between(0.1, 0.8) as f32;
            }
        }
        Self {
            backdrop,
            samples,
            rings: disk_texture(),
        }
    }
}

fn draw_planet(seconds: f64, light: &mut [f32]) {
    let [x, y, radius] = PLANET;
    let center_x = x * WIDTH as f64 + 26.0 * (seconds * 0.05).sin();
    let center_y = y * HEIGHT as f64 + 9.0 * (seconds * 0.05).cos();
    let reach = radius as isize + 2;
    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let (column, row) = (center_x as isize + dx, center_y as isize + dy);
            if !(0..WIDTH as isize).contains(&column) || !(0..HEIGHT as isize).contains(&row) {
                continue;
            }
            let (from_x, from_y) = (column as f64 - center_x, row as f64 - center_y);
            let covered = (radius + 0.5 - from_x.hypot(from_y)).clamp(0.0, 1.0);
            let facing = (-(from_y + from_x * 0.3) / radius - 0.62).max(0.0) * 2.4;
            let pixel = &mut light[row as usize * WIDTH + column as usize];
            *pixel += (facing as f32 - *pixel) * covered as f32;
        }
    }
}

impl Scene for BlackHole {
    fn size(&self, _: &Frame) -> (usize, usize) {
        (WIDTH, HEIGHT)
    }

    fn draw(&mut self, frame: &Frame, pixels: &mut [u8]) {
        let universe = self.universe.get_or_insert_with(Universe::new);
        let orbit: Vec<f32> = (0..RINGS)
            .map(|ring| {
                let depth = ring as f64 / (RINGS - 1) as f64;
                let distance = DISK.start + (DISK.end - DISK.start) * depth;
                let turns = frame.seconds * ORBIT_SPEED * (DISK.start / distance).powf(1.5) / TAU;
                (turns.fract() * RING_STEPS as f64) as f32
            })
            .collect();

        self.light.clone_from(&universe.backdrop);
        for sample in &universe.samples {
            let ring = sample.ring as usize;
            let outward = sample.ring - ring as f32;
            let angle = sample.angle + orbit[ring];
            let step = angle as usize;
            let within = angle - step as f32;
            let [here, next] = [step % RING_STEPS, (step + 1) % RING_STEPS];
            let along = |ring: usize| {
                let texels = &universe.rings[ring * RING_STEPS..][..RING_STEPS];
                texels[here] + (texels[next] - texels[here]) * within
            };
            let (inner, outer) = (along(ring), along(ring + 1));
            self.light[sample.pixel as usize] += (inner + (outer - inner) * outward) * sample.light;
        }
        draw_planet(frame.seconds, &mut self.light);
        for (pixel, light) in pixels.iter_mut().zip(&self.light) {
            *pixel = (light / (EXPOSURE + light) * BRIGHTEST) as u8;
        }
    }
}
