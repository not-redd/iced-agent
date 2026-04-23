use iced::time::Instant;
use iced::{Subscription, window};

use super::easing::Easing;

pub struct Animation {
    progress: f32,
    target: f32,
    duration_secs: f32,
    last_tick: Option<Instant>,
    easing: Easing,
}

impl Animation {
    pub fn new(duration_secs: f32, easing: Easing) -> Self {
        Self {
            progress: 0.0,
            target: 0.0,
            duration_secs,
            last_tick: None,
            easing,
        }
    }

    pub fn set_target(&mut self, target: f32) {
        self.target = target.clamp(0.0, 1.0);
        self.last_tick = None;
    }

    pub fn tick(&mut self, now: Instant) {
        let delta = match self.last_tick {
            Some(prev) => (now - prev).as_secs_f32(),
            None => 0.0,
        };
        self.last_tick = Some(now);

        let step = delta / self.duration_secs;
        if (self.progress - self.target).abs() <= step {
            self.progress = self.target;
        } else if self.progress < self.target {
            self.progress += step;
        } else {
            self.progress -= step;
        }
    }

    pub fn value(&self) -> f32 {
        (self.easing)(self.progress.clamp(0.0, 1.0))
    }

    pub fn is_running(&self) -> bool {
        (self.progress - self.target).abs() > 0.0001
    }

    pub fn subscription<M, F>(&self, wrap: F) -> Subscription<M>
    where
        M: 'static,
        F: Fn(Instant) -> M + Clone + Send + 'static,
    {
        if self.is_running() {
            window::frames().map(wrap)
        } else {
            Subscription::none()
        }
    }
}
