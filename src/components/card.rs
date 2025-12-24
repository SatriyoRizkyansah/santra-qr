use iced::widget::{Container, Column, Text};
use iced::{Element, Length, Padding, Background, Color};
use crate::utils::*;
use crate::styles::*;

pub fn card<'a, Message: 'a + Clone>(
    content: Element<'a, Message>,
) -> Container<'a, Message> {
    Container::new(content)
        .padding(CARD_PADDING)
        .width(Length::Fill)
        .style(iced::theme::Container::Box)
}

pub fn card_with_title<'a, Message: 'a + Clone>(
    title: &'a str,
    content: Element<'a, Message>,
) -> Column<'a, Message> {
    Column::new()
        .push(Text::new(title).size(SUBHEADING_SIZE))
        .push(
            Container::new(content)
                .padding(CARD_PADDING)
                .width(Length::Fill)
                .style(iced::theme::Container::Box)
        )
        .spacing(SPACING_MD)
}
