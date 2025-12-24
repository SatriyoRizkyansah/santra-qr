use iced::widget::{TextInput, Column, Text};
use iced::{Element, Length, Padding};
use crate::utils::*;

pub fn text_input<'a, Message: 'a + Clone>(
    placeholder: &str,
    value: &str,
    on_change: impl Fn(String) -> Message + 'a,
) -> TextInput<'a, Message> {
    TextInput::new(placeholder, value)
        .on_input(on_change)
        .size(TEXT_SIZE)
        .padding(SPACING_MD)
}

pub fn password_input<'a, Message: 'a + Clone>(
    placeholder: &str,
    value: &str,
    on_change: impl Fn(String) -> Message + 'a,
) -> TextInput<'a, Message> {
    TextInput::new(placeholder, value)
        .on_input(on_change)
        .size(TEXT_SIZE)
        .padding(SPACING_MD)
}
