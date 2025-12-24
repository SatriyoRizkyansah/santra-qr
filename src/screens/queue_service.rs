use iced::widget::{Column, Row, Text, Container, Space, Button};
use iced::{Element, Length, Alignment};
use crate::app::{AppState, Message};
use crate::components::*;
use crate::utils::*;
use crate::styles::*;

pub fn view_queue_service(state: &AppState) -> Element<Message> {
    let header = Row::new()
        .push(Text::new("Sistem Antrian Otomatis").size(HEADING_SIZE))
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
            Container::new(
                primary_button("Dashboard", Message::GoToDashboard)
            )
            .width(Length::Fixed(200.0))
        )
        .push(
            Container::new(Text::new("📋 Queue Service").size(TEXT_SIZE))
                .padding(SPACING_MD)
                .style(iced::theme::Container::Box)
        )
        .width(Length::Fill)
        .spacing(SPACING_MD)
        .padding(SPACING_LG);

    // Category cards - 2x2 grid
    let categories_row1: Element<Message> = {
        let mut row = Row::new().spacing(SPACING_LG);
        for (i, category) in state.categories.iter().enumerate() {
            if i < 2 {
                let card = create_category_card(category);
                row = row.push(card);
            }
        }
        Container::new(row)
            .width(Length::Fill)
            .into()
    };

    let categories_row2: Element<Message> = {
        let mut row = Row::new().spacing(SPACING_LG);
        for (i, category) in state.categories.iter().enumerate() {
            if i >= 2 {
                let card = create_category_card(category);
                row = row.push(card);
            }
        }
        Container::new(row)
            .width(Length::Fill)
            .into()
    };

    // Current queue section
    let queue_items: Vec<Element<Message>> = state.queue_tickets
        .iter()
        .enumerate()
        .map(|(idx, ticket)| {
            let ticket_card = Column::new()
                .push(
                    Container::new(Text::new(ticket.ticket_number.to_string()).size(32))
                        .width(Length::Fill)
                        .center_x()
                        .padding(SPACING_LG)
                        .style(iced::theme::Container::Box)
                )
                .push(
                    Container::new(Text::new(&ticket.category_name).size(TEXT_SIZE))
                        .width(Length::Fill)
                        .center_x()
                )
                .push(
                    Container::new(Text::new(format!("Status: {}", ticket.status)).size(SMALL_TEXT_SIZE))
                        .width(Length::Fill)
                        .center_x()
                )
                .push(
                    Container::new(Text::new(&ticket.taken_at).size(SMALL_TEXT_SIZE))
                        .width(Length::Fill)
                        .center_x()
                )
                .push(Space::with_height(Length::Fixed(SPACING_MD as f32)))
                .push(
                    Row::new()
                        .push(primary_button("🖨️ Print", Message::PrintTicket(idx)))
                        .push(primary_button("✕ Batalkan", Message::CancelTicket(idx)))
                        .spacing(SPACING_SM)
                        .width(Length::Fill)
                )
                .spacing(SPACING_SM)
                .padding(SPACING_MD)
                .align_items(Alignment::Center);

            Container::new(ticket_card)
                .width(Length::Fill)
                .style(iced::theme::Container::Box)
                .padding(SPACING_MD)
                .into()
        })
        .collect();

    let current_queue = Column::new()
        .push(Text::new(format!("Antrian Saya ({})", state.queue_tickets.len())).size(SUBHEADING_SIZE))
        .push(
            if queue_items.is_empty() {
                Container::new(Text::new("Anda belum mengambil antrian").size(TEXT_SIZE))
                    .width(Length::Fill)
                    .style(iced::theme::Container::Box)
                    .padding(SPACING_MD)
                    .center_x()
            } else {
                let mut col = Column::new().spacing(SPACING_SM);
                for item in queue_items {
                    col = col.push(item);
                }
                Container::new(col)
                    .width(Length::Fill)
            }
        )
        .spacing(SPACING_MD)
        .padding(SPACING_LG)
        .width(Length::Fill);

    // Main content
    let categories_section = Column::new()
        .push(Text::new("Kategori Layanan").size(SUBHEADING_SIZE))
        .push(categories_row1)
        .push(categories_row2)
        .spacing(SPACING_LG)
        .padding(SPACING_LG)
        .width(Length::Fill);

    let main_content = Column::new()
        .push(categories_section)
        .push(current_queue)
        .spacing(SPACING_LG)
        .width(Length::Fill);

    // Printer modal if needed
    if state.show_printer_modal {
        let modal_content = Column::new()
            .push(Text::new("Pilih Printer").size(SUBHEADING_SIZE))
            .push(Space::with_height(Length::Fixed(SPACING_MD as f32)));

        let modal_content = if let Some(ticket_idx) = state.current_ticket_to_print {
            if ticket_idx < state.queue_tickets.len() {
                modal_content.push(
                    Text::new(format!("Nomor Antrian: {}", state.queue_tickets[ticket_idx].ticket_number))
                        .size(TEXT_SIZE)
                )
            } else {
                modal_content
            }
        } else {
            modal_content
        };

        let mut printers_col = Column::new().spacing(SPACING_MD);
        for printer in &state.printers {
            let is_selected = state.selected_printer_for_print.as_ref().map(|p| p == &printer.id).unwrap_or(false);
            let btn = if is_selected {
                Container::new(
                    Text::new(format!("🖨️ {} ({})", printer.name, printer.location)).size(TEXT_SIZE)
                )
                .width(Length::Fill)
                .style(iced::theme::Container::Box)
                .padding(SPACING_MD)
            } else {
                Container::new(
                    Button::new(
                        Text::new(format!("🖨️ {} ({})", printer.name, printer.location)).size(TEXT_SIZE)
                    )
                    .width(Length::Fill)
                    .on_press(Message::PrinterModalSelected(printer.id.clone()))
                )
                .width(Length::Fill)
                .style(iced::theme::Container::Box)
                .padding(SPACING_MD)
            };
            printers_col = printers_col.push(btn);
        }

        let modal = Column::new()
            .push(modal_content)
            .push(Space::with_height(Length::Fixed(SPACING_MD as f32)))
            .push(printers_col)
            .push(Space::with_height(Length::Fixed(SPACING_LG as f32)))
            .push(
                Row::new()
                    .push(primary_button("🖨️ Cetak Sekarang", Message::ConfirmPrint))
                    .push(primary_button("Batal", Message::CancelPrintModal))
                    .spacing(SPACING_MD)
                    .width(Length::Fill)
            )
            .spacing(SPACING_MD)
            .padding(SPACING_LG)
            .width(Length::Fixed(400.0));

        let modal_container = Container::new(
            Container::new(modal)
                .style(iced::theme::Container::Box)
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x()
        .center_y();

        let full = Column::new()
            .push(header)
            .push(nav_tabs)
            .push(main_content)
            .width(Length::Fill)
            .height(Length::Fill);

        // Return with overlay
        Column::new()
            .push(
                Container::new(full)
                    .width(Length::Fill)
                    .height(Length::Fill)
            )
            .push(modal_container)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    } else {
        Column::new()
            .push(header)
            .push(nav_tabs)
            .push(main_content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

fn create_category_card(category: &crate::models::QueueCategory) -> Element<Message> {
    let card = Column::new()
        .push(
            Container::new(Text::new(&category.icon).size(60))
                .width(Length::Fill)
                .center_x()
                .padding(SPACING_LG)
        )
        .push(
            Container::new(Text::new(&category.name).size(TEXT_SIZE))
                .width(Length::Fill)
                .center_x()
        )
        .push(
            Container::new(Text::new(format!("Kode: {}", category.id)).size(SMALL_TEXT_SIZE))
                .width(Length::Fill)
                .center_x()
        )
        .push(Space::with_height(Length::Fixed(SPACING_MD as f32)))
        .push(primary_button("Ambil Antrian", Message::TakeQueue(category.id.clone())))
        .spacing(SPACING_SM)
        .padding(SPACING_LG)
        .align_items(Alignment::Center)
        .width(Length::Fill);

    Container::new(card)
        .width(Length::Fill)
        .style(iced::theme::Container::Box)
        .into()
}
