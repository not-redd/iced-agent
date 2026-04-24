use iced::widget::{button, container, mouse_area, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};

const TITLE_BAR_HEIGHT: f32 = 28.0;
const TRAFFIC_LIGHT_SIZE: f32 = 12.0;

#[derive(Debug, Clone)]
pub enum TitleBarMessage {
    Drag,
    Minimize,
    ToggleMaximize,
    Close,
}

pub struct TitleBar<'a> {
    title: &'a str,
}

impl<'a> TitleBar<'a> {
    pub fn new(title: &'a str) -> Self {
        Self { title }
    }

    pub fn view(self) -> Element<'a, TitleBarMessage> {
        let lights = row![
            traffic_light(TrafficLight::Close, TitleBarMessage::Close),
            traffic_light(TrafficLight::Minimize, TitleBarMessage::Minimize),
            traffic_light(TrafficLight::Zoom, TitleBarMessage::ToggleMaximize),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let lights_area = container(lights)
            .padding([0, 12])
            .height(Length::Fill)
            .align_y(Alignment::Center);

        let title = container(text(self.title).size(13))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center);

        let right_spacer = container(text("")).width(84).height(Length::Fill);

        let bar = row![lights_area, title, right_spacer].align_y(Alignment::Center);

        mouse_area(
            container(bar)
                .height(TITLE_BAR_HEIGHT)
                .width(Length::Fill)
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
                }),
        )
        .on_press(TitleBarMessage::Drag)
        .into()
    }
}

#[derive(Clone, Copy)]
enum TrafficLight {
    Close,
    Minimize,
    Zoom,
}

impl TrafficLight {
    fn color(self) -> Color {
        match self {
            Self::Close => Color::from_rgb(1.0, 0.373, 0.341),
            Self::Minimize => Color::from_rgb(0.996, 0.737, 0.180),
            Self::Zoom => Color::from_rgb(0.157, 0.784, 0.251),
        }
    }

    fn border(self) -> Color {
        match self {
            Self::Close => Color::from_rgb(0.878, 0.243, 0.216),
            Self::Minimize => Color::from_rgb(0.867, 0.596, 0.090),
            Self::Zoom => Color::from_rgb(0.106, 0.620, 0.180),
        }
    }
}

fn traffic_light<'a>(
    kind: TrafficLight,
    msg: TitleBarMessage,
) -> Element<'a, TitleBarMessage> {
    let fill = kind.color();
    let stroke = kind.border();

    button(text(""))
        .width(TRAFFIC_LIGHT_SIZE)
        .height(TRAFFIC_LIGHT_SIZE)
        .padding(0)
        .on_press(msg)
        .style(move |_theme: &Theme, status| {
            let (bg, border_color) = match status {
                button::Status::Pressed => {
                    (scale(fill, 0.8), scale(stroke, 0.8))
                }
                _ => (fill, stroke),
            };
            button::Style {
                background: Some(Background::Color(bg)),
                text_color: Color::TRANSPARENT,
                border: Border {
                    color: border_color,
                    width: 0.5,
                    radius: (TRAFFIC_LIGHT_SIZE / 2.0).into(),
                },
                ..button::Style::default()
            }
        })
        .into()
}

fn scale(color: Color, factor: f32) -> Color {
    Color::from_rgb(color.r * factor, color.g * factor, color.b * factor)
}
