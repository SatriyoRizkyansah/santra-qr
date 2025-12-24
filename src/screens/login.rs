use iced::widget::{Column, Row, Text, Container, Space};
use iced::{Element, Length, Alignment};
use crate::app::{AppState, Message};
use crate::components::*;
use crate::utils::*;
use crate::styles::*;

pub fn view_login(state: &AppState) -> Element<Message> {
    let form = Column::new()
        .push(Text::new("QR Printer App").size(HEADING_SIZE))
        .push(Space::with_height(Length::Fixed(SPACING_LG as f32)))
        .push(Text::new("Username").size(TEXT_SIZE))
        .push(
            text_input("Masukkan username", &state.username, |s| {
                Message::UsernameChanged(s)
            })
        )
        .push(Space::with_height(Length::Fixed(SPACING_MD as f32)))
        .push(Text::new("Password").size(TEXT_SIZE))
        .push(
            password_input("Masukkan password", &state.password, |s| {
                Message::PasswordChanged(s)
            })
        )
        .push(Space::with_height(Length::Fixed(SPACING_LG as f32)));

    let form_with_button = if state.is_loading {
        form.push(
            Container::new(Text::new("Loading...").size(TEXT_SIZE))
                .width(Length::Fill)
                .center_x()
        )
    } else {
        form.push(primary_button("Login", Message::LoginPressed))
    };

    let form_with_error = if let Some(error) = &state.error_message {
        form_with_button
            .push(Space::with_height(Length::Fixed(SPACING_MD as f32)))
            .push(
                Container::new(Text::new(error).size(TEXT_SIZE))
                    .width(Length::Fill)
                    .style(iced::theme::Container::Box)
                    .padding(SPACING_MD)
            )
    } else {
        form_with_button
    };

    let form_container = Container::new(
        Container::new(form_with_error)
            .width(Length::Fixed(400.0))
            .padding(CARD_PADDING)
            .style(iced::theme::Container::Box)
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .center_x()
    .center_y();

    Column::new()
        .push(form_container)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
