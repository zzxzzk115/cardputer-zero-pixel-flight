type Vector = [f32; 3];

#[derive(Default)]
pub(crate) struct Tilt {
    up: Option<Vector>,
    neutral: Option<[f32; 2]>,
}

fn magnitude([x, y, z]: Vector) -> f32 {
    (x * x + y * y + z * z).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settled(tilt: &mut Tilt, g: Vector) -> [i32; 2] {
        (0..90)
            .map(|_| tilt.update(g, [0.0; 3], 1.0 / 30.0))
            .last()
            .unwrap()
    }

    #[test]
    fn grip_is_neutral_and_lower_right_edge_turns_right() {
        let mut tilt = Tilt::default();
        assert_eq!(settled(&mut tilt, [0.0, 4.9, 8.49]), [0; 2]);
        assert!(settled(&mut tilt, [-4.9, 4.9, 6.93])[0] > 240);
        assert!(settled(&mut tilt, [4.9, 4.9, 6.93])[0] < -240);
    }

    #[test]
    fn raised_top_climbs_and_small_motion_stays_neutral() {
        let mut tilt = Tilt::default();
        assert_eq!(settled(&mut tilt, [0.0, 0.0, 9.81]), [0; 2]);
        assert_eq!(settled(&mut tilt, [0.1, -0.1, 9.81]), [0; 2]);
        assert_eq!(settled(&mut tilt, [0.0, 4.9, 8.5]), [0, 256]);
        assert_eq!(settled(&mut tilt, [0.0, -4.9, 8.5]), [0, -256]);
    }

    #[test]
    fn transient_acceleration_leaves_attitude_to_the_gyro() {
        let mut tilt = Tilt::default();
        tilt.update([0.0, 0.0, 9.81], [0.0; 3], 0.02);
        for _ in 0..5 {
            tilt.update([15.0, 0.0, 9.81], [0.0, 2.0, 0.0], 0.02);
        }
        assert!(tilt.update([0.0; 3], [0.0; 3], 0.02)[0] > 60);
    }
}

impl Tilt {
    pub fn update(&mut self, accel: Vector, gyro: Vector, dt: f32) -> [i32; 2] {
        let norm = magnitude(accel);
        let gravity_ok = (7.6..12.0).contains(&norm);
        let measured = accel.map(|a| a / norm.max(0.01));
        let up = match self.up {
            None if gravity_ok => measured,
            None => return [0; 2],
            Some([x, y, z]) => {
                let [p, q, r] = gyro;
                let dt = dt.min(0.10);
                let predicted = [
                    x + (y * r - z * q) * dt,
                    y + (z * p - x * r) * dt,
                    z + (x * q - y * p) * dt,
                ];
                let weight = if gravity_ok { dt / (0.24 + dt) } else { 0.0 };
                let fused: Vector =
                    std::array::from_fn(|i| predicted[i] + weight * (measured[i] - predicted[i]));
                let length = magnitude(fused).max(0.01);
                fused.map(|v| v / length)
            }
        };
        self.up = Some(up);
        let [x, y, z] = up;
        let angles = [(-x).atan2(y.hypot(z)), y.atan2(z)];
        let zero = *self.neutral.get_or_insert(angles);
        std::array::from_fn(|i| {
            let delta = angles[i] - zero[i];
            let degrees = delta.sin().atan2(delta.cos()).to_degrees();
            let amount = ((degrees.abs() - 3.0) / 22.0).clamp(0.0, 1.0);
            (degrees.signum() * amount * 256.0).round() as i32
        })
    }
}
