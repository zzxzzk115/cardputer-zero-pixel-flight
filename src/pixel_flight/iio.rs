use std::fs::{self, File};
use std::io::{self, ErrorKind};
use std::os::unix::fs::FileExt;
use std::path::Path;

type Vector = [f32; 3];

struct Channels {
    axes: [File; 3],
    scale: f32,
}

fn number(bytes: &[u8]) -> io::Result<f32> {
    std::str::from_utf8(bytes)
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .ok_or_else(|| io::Error::new(ErrorKind::InvalidData, "invalid IIO value"))
}

impl Channels {
    fn open(path: &Path, prefix: &str) -> io::Result<Self> {
        let axis = |c| File::open(path.join(format!("in_{prefix}_{c}_raw")));
        Ok(Self {
            axes: [axis('x')?, axis('y')?, axis('z')?],
            scale: number(&fs::read(path.join(format!("in_{prefix}_scale")))?)?,
        })
    }

    fn read(&self) -> io::Result<Vector> {
        let mut values = [0.0; 3];
        for (out, fd) in values.iter_mut().zip(&self.axes) {
            let mut buf = [0; 32];
            let n = fd.read_at(&mut buf, 0)?;
            *out = number(&buf[..n])? * self.scale;
        }
        // CardputerZero/Compass: screen +X right, +Y top, +Z out of the glass.
        let [x, y, z] = values;
        Ok([y, -x, z])
    }
}

pub(super) struct Imu {
    accel: Channels,
    gyro: Channels,
}

impl Imu {
    pub fn open() -> io::Result<Self> {
        for entry in fs::read_dir("/sys/bus/iio/devices")? {
            let path = entry?.path();
            if fs::read_to_string(path.join("name")).is_ok_and(|s| s.trim() == "bmi270") {
                return Ok(Self {
                    accel: Channels::open(&path, "accel")?,
                    gyro: Channels::open(&path, "anglvel")?,
                });
            }
        }
        Err(io::Error::new(ErrorKind::NotFound, "BMI270"))
    }

    pub fn read(&self) -> io::Result<(Vector, Vector)> {
        Ok((self.accel.read()?, self.gyro.read()?))
    }
}
