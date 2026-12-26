use super::noise::layered_noise;
use super::{Frame, Scene};

const LATTICE_SPACING: f64 = 14.0;
const HILL_SIZE: f64 = 215.0;
const LINES_PER_HEIGHT: f32 = 9.0;
const HALF_LINE_WIDTH: f32 = 0.75;
const LINE_BRIGHTNESS: f32 = 176.0;
const MORPH_SPEED: f64 = 0.045;

#[derive(Default)]
pub struct Contours {
    heights: Vec<f32>,
}

#[derive(Clone, Copy)]
struct Knot {
    first: usize,
    weights: [f32; 4],
    slopes: [f32; 4],
}

impl Knot {
    fn at(position: f64, spacing: f64) -> Self {
        let cells = position / spacing;
        let t = cells.fract() as f32;
        let (t2, t3) = (t * t, t * t * t);
        Self {
            first: cells as usize,
            weights: [
                (1.0 - t).powi(3) / 6.0,
                (3.0 * t3 - 6.0 * t2 + 4.0) / 6.0,
                (-3.0 * t3 + 3.0 * t2 + 3.0 * t + 1.0) / 6.0,
                t3 / 6.0,
            ],
            slopes: [
                -(1.0 - t).powi(2) / 2.0,
                (3.0 * t2 - 4.0 * t) / 2.0,
                (-3.0 * t2 + 2.0 * t + 1.0) / 2.0,
                t2 / 2.0,
            ],
        }
    }
}

fn blend(values: &[f32], weights: [f32; 4]) -> f32 {
    values[0] * weights[0]
        + values[1] * weights[1]
        + values[2] * weights[2]
        + values[3] * weights[3]
}

impl Scene for Contours {
    fn draw(&mut self, frame: &Frame, pixels: &mut [u8]) {
        let spacing = LATTICE_SPACING * frame.scale;
        let columns = (frame.width as f64 / spacing) as usize + 4;
        let rows = (frame.height as f64 / spacing) as usize + 4;
        let drift = frame.seconds * MORPH_SPEED;
        self.heights.clear();
        for row in 0..rows {
            for column in 0..columns {
                let x = column as f64 * LATTICE_SPACING / HILL_SIZE;
                let y = row as f64 * LATTICE_SPACING / HILL_SIZE;
                let height = layered_noise(x + drift * 0.35, y, drift, 2);
                self.heights.push(height as f32 * LINES_PER_HEIGHT);
            }
        }

        let across: Vec<Knot> = (0..frame.width)
            .map(|x| Knot::at(x as f64, spacing))
            .collect();
        let per_pixel = 1.0 / spacing as f32;
        let half_width = HALF_LINE_WIDTH * frame.scale as f32 + 0.5;
        let mut level = vec![0.0; columns];
        let mut steepness = vec![0.0; columns];
        for (y, line) in pixels.chunks_exact_mut(frame.width).enumerate() {
            let down = Knot::at(y as f64, spacing);
            for column in 0..columns {
                let above: [f32; 4] =
                    std::array::from_fn(|i| self.heights[(down.first + i) * columns + column]);
                level[column] = blend(&above, down.weights);
                steepness[column] = blend(&above, down.slopes);
            }
            for (pixel, knot) in line.iter_mut().zip(&across) {
                let nearby = knot.first..knot.first + 4;
                let height = blend(&level[nearby.clone()], knot.weights);
                let slope_x = blend(&level[nearby.clone()], knot.slopes) * per_pixel;
                let slope_y = blend(&steepness[nearby], knot.weights) * per_pixel;
                let slope = (slope_x * slope_x + slope_y * slope_y).sqrt().max(1e-3);
                let distance = (height - height.round()).abs() / slope;
                *pixel = ((half_width - distance).clamp(0.0, 1.0) * LINE_BRIGHTNESS) as u8;
            }
        }
    }
}
