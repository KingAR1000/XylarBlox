use std::f64::consts::TAU;

pub fn smoothstep(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn lerp(from: f64, to: f64, t: f64) -> f64 {
    from + (to - from) * t
}

fn scrambled(x: i64, y: i64, z: i64) -> u64 {
    let mut bits = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ (z as u64).wrapping_mul(0x1656_67B1_9E37_79F9);
    bits ^= bits >> 29;
    bits = bits.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    bits ^ (bits >> 32)
}

fn slope(corner: [i64; 3], offset: [f64; 3]) -> f64 {
    let [x, y, z] = offset;
    match scrambled(corner[0], corner[1], corner[2]) % 12 {
        0 => x + y,
        1 => x - y,
        2 => -x + y,
        3 => -x - y,
        4 => x + z,
        5 => x - z,
        6 => -x + z,
        7 => -x - z,
        8 => y + z,
        9 => y - z,
        10 => -y + z,
        _ => -y - z,
    }
}

pub fn gradient_noise(x: f64, y: f64, z: f64) -> f64 {
    let cell = [x.floor(), y.floor(), z.floor()];
    let within = [x - cell[0], y - cell[1], z - cell[2]];
    let ease = within.map(|t| t * t * t * (t * (t * 6.0 - 15.0) + 10.0));
    let corner = |dx: usize, dy: usize, dz: usize| {
        slope(
            [
                cell[0] as i64 + dx as i64,
                cell[1] as i64 + dy as i64,
                cell[2] as i64 + dz as i64,
            ],
            [
                within[0] - dx as f64,
                within[1] - dy as f64,
                within[2] - dz as f64,
            ],
        )
    };
    let face = |dz: usize| {
        lerp(
            lerp(corner(0, 0, dz), corner(1, 0, dz), ease[0]),
            lerp(corner(0, 1, dz), corner(1, 1, dz), ease[0]),
            ease[1],
        )
    };
    lerp(face(0), face(1), ease[2])
}

pub fn layered_noise(x: f64, y: f64, z: f64, octaves: u32) -> f64 {
    let mut total = 0.0;
    let mut strength = 1.0;
    let mut frequency = 1.0;
    for _ in 0..octaves {
        total += gradient_noise(x * frequency, y * frequency, z * frequency) * strength;
        strength *= 0.5;
        frequency *= 2.0;
    }
    total
}

pub fn seamless_noise(turn: f64, radius: f64, y: f64, octaves: u32) -> f64 {
    let (sine, cosine) = (turn * TAU).sin_cos();
    layered_noise(cosine * radius + 40.0, sine * radius + 40.0, y, octaves)
}

pub struct Random(u64);

impl Random {
    pub fn seeded(seed: u64) -> Self {
        Self(seed | 1)
    }

    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn between(&mut self, low: f64, high: f64) -> f64 {
        lerp(low, high, self.unit())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seamless_noise_meets_itself_after_a_full_turn() {
        let start = seamless_noise(0.0, 3.0, 1.7, 3);
        let end = seamless_noise(1.0, 3.0, 1.7, 3);
        assert!((start - end).abs() < 1e-6);
    }

    #[test]
    fn noise_changes_smoothly_between_neighbours() {
        for step in 0..500 {
            let x = f64::from(step) * 0.037;
            let difference = gradient_noise(x, 0.4, 2.0) - gradient_noise(x + 0.001, 0.4, 2.0);
            assert!(difference.abs() < 0.01);
        }
    }
}
