use iced::time::Instant;
use iced::widget::container;
use iced::{Background, Border, Element, Length, Subscription, Theme, window};

use crate::animations::ease_in_out::ease_in_out_cubic;
use crate::components::clipped_fixed::ClippedFixed;

pub const SIDEBAR_WIDTH: f32 = 260.0;
pub const ANIM_DURATION_SECS: f32 = 0.35;

#[derive(Default)]
pub struct Sidebar {
    open: bool,
    progress: f32,
    last_tick: Option<Instant>,
}

#[derive(Debug, Clone)]
pub enum SidebarMessage {
    Tick(Instant),
}

impl Sidebar {
    pub fn toggle(&mut self) {
        self.open = !self.open;
        self.last_tick = None;
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn update(&mut self, msg: SidebarMessage) {
        match msg {
            SidebarMessage::Tick(now) => {
                let target = if self.open { 1.0 } else { 0.0 };
                let delta = match self.last_tick {
                    Some(prev) => (now - prev).as_secs_f32(),
                    None => 0.0,
                };
                self.last_tick = Some(now);

                let step = delta / ANIM_DURATION_SECS;
                if (self.progress - target).abs() <= step {
                    self.progress = target;
                } else if self.progress < target {
                    self.progress += step;
                } else {
                    self.progress -= step;
                }
            }
        }
    }

    pub fn subscription(&self) -> Subscription<SidebarMessage> {
        let target = if self.open { 1.0 } else { 0.0 };
        if (self.progress - target).abs() > 0.0001 {
            window::frames().map(SidebarMessage::Tick)
        } else {
            Subscription::none()
        }
    }

    pub fn view<'a, M: 'a>(&self, content: impl Into<Element<'a, M>>) -> Element<'a, M> {
        let eased = ease_in_out_cubic(self.progress.clamp(0.0, 1.0));
        let width = SIDEBAR_WIDTH * eased;

        let padded = container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(16)
            .style(|theme: &Theme| {
                let palette = theme.extended_palette();
                container::Style {
                    background: Some(Background::Color(palette.background.weak.color)),
                    border: Border {
                        color: palette.background.strong.color,
                        width: 1.0,
                        ..Border::default()
                    },
                    ..container::Style::default()
                }
            });

        ClippedFixed::new(padded, width, SIDEBAR_WIDTH).into()
    }
}
