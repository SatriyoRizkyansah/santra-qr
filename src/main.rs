mod app;
mod models;
mod components;
mod screens;
mod services;
mod styles;
mod utils;

use iced::{Application, Command, Element, Settings, window};
use app::{AppState, Message, Screen};

impl Application for AppState {
    type Message = Message;
    type Theme = iced::Theme;
    type Executor = iced::executor::Default;
    type Flags = ();

    fn new(_flags: Self::Flags) -> (Self, Command<Message>) {
        (AppState::new(), Command::none())
    }

    fn title(&self) -> String {
        "QR Printer App - Antrian Otomatis".to_string()
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        self.update(message);
        Command::none()
    }

    fn view(&self) -> Element<Message> {
        match self.screen {
            Screen::Login => screens::view_login(self),
            Screen::Dashboard => screens::view_dashboard(self),
            Screen::QueueService => screens::view_queue_service(self),
        }
    }

    fn theme(&self) -> Self::Theme {
        iced::Theme::Dark
    }
}

pub fn main() -> iced::Result {
    AppState::run(Settings {
        window: window::Settings {
            size: iced::Size::new(1400.0, 900.0),
            resizable: true,
            ..Default::default()
        },
        ..Default::default()
    })
}
