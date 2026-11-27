use mirui::app::plugin::Plugin;
use mirui::ecs::{FrameOperation, TimingOutcome, TimingSample, World};
use mirui::prelude::*;
use std::{cell::Cell, rc::Rc};

mod pixel_flight;

fn cpu_seconds() -> f64 {
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    assert_eq!(
        unsafe { libc::clock_gettime(libc::CLOCK_PROCESS_CPUTIME_ID, &mut ts) },
        0
    );
    ts.tv_sec as f64 + ts.tv_nsec as f64 * 1e-9
}

#[derive(Clone, Default)]
struct Presented {
    count: Rc<Cell<u64>>,
    failures: Rc<Cell<u64>>,
}

impl<B: Surface, F: RendererFactory<B>> Plugin<B, F> for Presented {
    fn build(&mut self, app: &mut App<B, F>) {
        app.request_timings(true);
    }

    fn on_timing(&mut self, _: &mut World, sample: &TimingSample<'_>) {
        if sample.operation == FrameOperation::Tick {
            self.count
                .set(self.count.get() + sample.accepted_submissions);
            if sample.outcome == TimingOutcome::Failed {
                self.failures.set(self.failures.get() + 1);
            }
        }
    }
}

fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args().collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match pixel_flight::run(&args) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}
