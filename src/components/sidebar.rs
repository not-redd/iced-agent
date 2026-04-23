use iced::time::Instant;
use iced::widget::container;
use iced::{Background, Border, Element, Length, Subscription, Theme};

use crate::components::clipped_fixed::ClippedFixed;
use crate::utils::animations::{Animation, easing};

pub const SIDEBAR_WIDTH: f32 = 260.0;
pub const ANIM_DURATION_SECS: f32 = 0.35;

pub struct Sidebar {
    open: bool,
    animation: Animation,
}

impl Default for Sidebar {
    fn default() -> Self {
        Self {
            open: false,
            animation: Animation::new(ANIM_DURATION_SECS, easing::ease_in_out_cubic),
        }
    }
}

#[derive(Debug, Clone)]
pub enum SidebarMessage {
    Tick(Instant),
}

impl Sidebar {
    pub fn toggle(&mut self) {
        self.open = !self.open;
        self.animation
            .set_target(if self.open { 1.0 } else { 0.0 });
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn update(&mut self, msg: SidebarMessage) {
        match msg {
            SidebarMessage::Tick(now) => self.animation.tick(now),
        }
    }

    pub fn subscription(&self) -> Subscription<SidebarMessage> {
        self.animation.subscription(SidebarMessage::Tick)
    }

    pub fn view<'a, M: 'a>(&self, content: impl Into<Element<'a, M>>) -> Element<'a, M> {
        let width = SIDEBAR_WIDTH * self.animation.value();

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
