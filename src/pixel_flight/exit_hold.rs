use std::time::{Duration, Instant};

const HOLD: Duration = Duration::from_secs(1);
const ENTER: Duration = Duration::from_millis(130);
const RETRACT: Duration = Duration::from_millis(160);

#[derive(Clone, Copy, Default)]
pub(super) enum ExitHold {
    #[default]
    Idle,
    Held(Instant),
    Releasing {
        start: Instant,
        fill: f32,
        lift: f32,
    },
    Full(Instant),
}

fn fraction(elapsed: Duration, duration: Duration) -> f32 {
    (elapsed.as_secs_f32() / duration.as_secs_f32()).min(1.0)
}

impl ExitHold {
    pub fn key(&mut self, down: bool, now: Instant) {
        match (*self, down) {
            (Self::Idle | Self::Releasing { .. }, true) => *self = Self::Held(now),
            (Self::Held(start), false) => {
                let elapsed = now.saturating_duration_since(start);
                *self = if elapsed >= HOLD {
                    Self::Full(now)
                } else {
                    Self::Releasing {
                        start: now,
                        fill: fraction(elapsed, HOLD),
                        lift: fraction(elapsed, ENTER),
                    }
                };
            }
            _ => {}
        }
    }

    // Fill and lift are normalized independently so a brief tap never fills the bar.
    pub fn sample(&mut self, now: Instant) -> (f32, f32, bool) {
        match *self {
            Self::Idle => (0.0, 0.0, false),
            Self::Held(start) => {
                let elapsed = now.saturating_duration_since(start);
                if elapsed >= HOLD {
                    *self = Self::Full(now);
                }
                (fraction(elapsed, HOLD), fraction(elapsed, ENTER), false)
            }
            Self::Releasing { start, fill, lift } => {
                let remaining = 1.0 - fraction(now.saturating_duration_since(start), RETRACT);
                if remaining == 0.0 {
                    *self = Self::Idle;
                }
                (fill * remaining, lift * remaining, false)
            }
            Self::Full(start) => (
                1.0,
                1.0,
                now.saturating_duration_since(start) >= Duration::from_millis(80),
            ),
        }
    }
}
