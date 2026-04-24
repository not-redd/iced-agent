use iced::widget::{Space, button, column, row, text};
use iced::{Element, Length, Size, Subscription, Task, Theme, window};

use crate::components::sidebar::{Sidebar, SidebarMessage};
use crate::components::title_bar::{TitleBar, TitleBarMessage};

mod components;
mod utils;

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title("Sidebar Animation")
        .subscription(App::subscription)
        .theme(App::theme)
        .window(window::Settings {
            decorations: false,
            size: Size::new(1000.0, 700.0),
            min_size: Some(Size::new(480.0, 320.0)),
            ..window::Settings::default()
        })
        .run()
}

#[derive(Default)]
struct App {
    sidebar: Sidebar,
    is_maximized: bool,
}

#[derive(Debug, Clone)]
enum Message {
    ToggleSidebar,
    Sidebar(SidebarMessage),
    TitleBar(TitleBarMessage),
}

impl App {
    fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::ToggleSidebar => {
                self.sidebar.toggle();
                Task::none()
            }
            Message::Sidebar(m) => {
                self.sidebar.update(m);
                Task::none()
            }
            Message::TitleBar(m) => match m {
                TitleBarMessage::Drag => window::latest().and_then(window::drag),
                TitleBarMessage::Close => window::latest().and_then(window::close),
                TitleBarMessage::Minimize => {
                    window::latest().and_then(|id| window::minimize(id, true))
                }
                TitleBarMessage::ToggleMaximize => {
                    self.is_maximized = !self.is_maximized;
                    let maximized = self.is_maximized;
                    window::latest().and_then(move |id| window::maximize(id, maximized))
                }
            },
        }
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }

    fn subscription(&self) -> Subscription<Message> {
        self.sidebar.subscription().map(Message::Sidebar)
    }

    fn view(&self) -> Element<'_, Message> {
        let items = column![
            text("My Sidebar").size(22),
            Space::new().height(8),
            button("Dashboard").width(Length::Fill),
            button("Projects").width(Length::Fill),
            button("Settings").width(Length::Fill),
            button("About").width(Length::Fill),
        ]
        .spacing(8)
        .padding(0);

        let toggle_label = if self.sidebar.is_open() {
            "< Fold"
        } else {
            "Unfold >"
        };

        let body = column![
            button(toggle_label).on_press(Message::ToggleSidebar),
            Space::new().height(16),
            text("Main content area").size(20),
            text("Click the button to fold or unfold the sidebar."),
        ]
        .spacing(10)
        .padding(12);

        let content = row![self.sidebar.view(items), body].height(Length::Fill);

        column![
            TitleBar::new("Sidebar Animation")
                .view()
                .map(Message::TitleBar),
            content,
        ]
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
    }
}
