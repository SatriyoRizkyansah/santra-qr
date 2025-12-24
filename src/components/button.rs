use iced::widget::{Column, Row, Text, Button, TextInput, Container};
use iced::{Element, Length, Padding, Background, Color};
use crate::utils::*;
use crate::styles::*;

pub fn primary_button<'a, Message: 'a + Clone>(
    label: &'a str,
    on_press: Message,
) -> Button<'a, Message> {
    Button::new(Text::new(label).size(TEXT_SIZE))
        .padding(SPACING_MD)
        .width(Length::Fill)
        .height(Length::Fixed(BUTTON_HEIGHT as f32))
        .style(iced::theme::Button::Primary)
        .on_press(on_press)
}

pub fn secondary_button<'a, Message: 'a + Clone>(
    label: &'a str,
    on_press: Message,
) -> Button<'a, Message> {
    Button::new(Text::new(label).size(TEXT_SIZE))
        .padding(SPACING_MD)
        .width(Length::Fill)
        .height(Length::Fixed(BUTTON_HEIGHT as f32))
        .style(iced::theme::Button::Secondary)
        .on_press(on_press)
}

pub fn danger_button<'a, Message: 'a + Clone>(
    label: &'a str,
    on_press: Message,
) -> Button<'a, Message> {
    Button::new(Text::new(label).size(TEXT_SIZE))
        .padding(SPACING_MD)
        .width(Length::Fill)
        .height(Length::Fixed(BUTTON_HEIGHT as f32))
        .style(iced::theme::Button::Secondary)
        .on_press(on_press)
}
