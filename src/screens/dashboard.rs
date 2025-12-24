use iced::widget::{Column, Row, Text, Container, Space, TextInput};
use iced::{Element, Length, Alignment};
use crate::app::{AppState, Message};
use crate::components::*;
use crate::utils::*;
use crate::styles::*;

pub fn view_dashboard(state: &AppState) -> Element<Message> {
    let header = Row::new()
        .push(Text::new("Dashboard").size(HEADING_SIZE))
        .push(Space::with_width(Length::Fill))
        .push(Text::new(format!("Welcome, {}", state.username)).size(TEXT_SIZE))
        .push(Space::with_width(Length::Fixed(SPACING_MD as f32)))
        .push(primary_button("Logout", Message::Logout))
        .width(Length::Fill)
        .align_items(Alignment::Center)
        .spacing(SPACING_MD)
        .padding(SPACING_LG);

    let nav_tabs = Row::new()
        .push(
            Container::new(Text::new("📊 Dashboard").size(TEXT_SIZE))
                .padding(SPACING_MD)
                .style(iced::theme::Container::Box)
        )
        .push(
            Container::new(
                primary_button("Queue Service", Message::GoToQueueService)
            )
            .width(Length::Fixed(200.0))
        )
        .width(Length::Fill)
        .spacing(SPACING_MD)
        .padding(SPACING_LG);

    // Left column - QR Generation
    let qr_section = Column::new()
        .push(Text::new("Generate QR Code").size(SUBHEADING_SIZE))
        .push(
            TextInput::new("Masukkan teks, URL, atau nomor antrian...", &state.qr_data_input)
                .on_input(Message::QRDataChanged)
                .size(TEXT_SIZE)
                .padding(SPACING_MD)
        )
        .push(Space::with_height(Length::Fixed(SPACING_MD as f32)))
        .push(Text::new("Pilih Printer").size(TEXT_SIZE))
        .push(
            Container::new(
                Row::new()
                    .push(Text::new("Pilih printer...").size(TEXT_SIZE))
                    .width(Length::Fill)
            )
            .style(iced::theme::Container::Box)
            .padding(SPACING_MD)
        )
        .push(Space::with_height(Length::Fixed(SPACING_MD as f32)))
        .push(primary_button("✨ Generate QR", Message::GenerateQR))
        .push(Space::with_height(Length::Fixed(SPACING_MD as f32)))
        .push(primary_button("🖨️ Cetak QR Code", Message::PrintQR))
        .spacing(SPACING_MD)
        .padding(SPACING_LG);

    // Right column - Preview
    let preview_section = Column::new()
        .push(Text::new("Preview QR Code").size(SUBHEADING_SIZE))
        .push(
            if state.qr_preview.is_some() {
                Container::new(Text::new("[QR Code Image]").size(TEXT_SIZE))
                    .width(Length::Fill)
                    .height(Length::Fixed(300.0))
                    .style(iced::theme::Container::Box)
                    .padding(SPACING_MD)
                    .center_x()
                    .center_y()
            } else {
                Container::new(Text::new("Preview akan muncul di sini").size(TEXT_SIZE))
                    .width(Length::Fill)
                    .height(Length::Fixed(300.0))
                    .style(iced::theme::Container::Box)
                    .padding(SPACING_MD)
                    .center_x()
                    .center_y()
            }
        )
        .push(Space::with_height(Length::Fixed(SPACING_MD as f32)))
        .push(
            Container::new(
                Text::new(format!("Data: {}", state.qr_data_input)).size(SMALL_TEXT_SIZE)
            )
            .width(Length::Fill)
            .style(iced::theme::Container::Box)
            .padding(SPACING_MD)
        )
        .spacing(SPACING_MD)
        .padding(SPACING_LG);

    let main_content = Row::new()
        .push(
            Container::new(qr_section)
                .width(Length::Fill)
                .style(iced::theme::Container::Box)
        )
        .push(
            Container::new(preview_section)
                .width(Length::Fill)
                .style(iced::theme::Container::Box)
        )
        .spacing(SPACING_LG)
        .padding(SPACING_LG)
        .width(Length::Fill);

    // History section
    let history_items: Vec<Element<Message>> = state.print_history
        .iter()
        .take(5)
        .map(|item| {
            Container::new(
                Column::new()
                    .push(Text::new(format!("📄 {}", item.data)).size(TEXT_SIZE))
                    .push(Text::new(format!("🖨️ {} | ⏰ {}", item.printer, item.timestamp)).size(SMALL_TEXT_SIZE))
                    .spacing(SPACING_SM)
            )
            .style(iced::theme::Container::Box)
            .padding(SPACING_MD)
            .width(Length::Fill)
            .into()
        })
        .collect();

    let history_section = Column::new()
        .push(Text::new(format!("Riwayat Cetak (Total: {})", state.total_printed)).size(SUBHEADING_SIZE))
        .push(
            if history_items.is_empty() {
                Container::new(Text::new("Belum ada riwayat cetak").size(TEXT_SIZE))
                    .width(Length::Fill)
                    .style(iced::theme::Container::Box)
                    .padding(SPACING_MD)
                    .center_x()
            } else {
                let mut col = Column::new().spacing(SPACING_SM);
                for item in history_items {
                    col = col.push(item);
                }
                Container::new(col)
                    .width(Length::Fill)
            }
        )
        .spacing(SPACING_MD)
        .padding(SPACING_LG)
        .width(Length::Fill);

    let full_content = Column::new()
        .push(header)
        .push(nav_tabs)
        .push(main_content)
        .push(history_section)
        .width(Length::Fill)
        .height(Length::Fill);

    Container::new(full_content)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
