use iced::widget::{Space, button, column, row, text};
use iced::{Element, Length, Subscription, Task, Theme};

use crate::components::sidebar::{Sidebar, SidebarMessage};

mod animations;
mod components;

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title("Sidebar Animation")
        .subscription(App::subscription)
        .theme(App::theme)
        .run()
}

#[derive(Default)]
struct App {
    sidebar: Sidebar,
}

#[derive(Debug, Clone)]
enum Message {
    ToggleSidebar,
    Sidebar(SidebarMessage),
}

impl App {
    fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::ToggleSidebar => self.sidebar.toggle(),
            Message::Sidebar(m) => self.sidebar.update(m),
        }
        Task::none()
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
        .spacing(8);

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
        .padding(24);

        row![self.sidebar.view(items), body]
            .height(Length::Fill)
            .into()
    }
}
