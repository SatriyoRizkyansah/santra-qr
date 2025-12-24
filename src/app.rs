use crate::models::{QueueTicket, QueueCategory, Printer, PrintHistoryItem};
use crate::models::queue::get_default_categories;
use crate::models::printer::get_default_printers;

#[derive(Debug, Clone)]
pub enum Screen {
    Login,
    Dashboard,
    QueueService,
}

#[derive(Debug, Clone)]
pub struct AppState {
    pub screen: Screen,
    pub username: String,
    pub password: String,
    pub is_loading: bool,
    pub error_message: Option<String>,
    pub queue_tickets: Vec<QueueTicket>,
    pub print_history: Vec<PrintHistoryItem>,
    pub selected_printer: Option<String>,
    pub printers: Vec<Printer>,
    pub categories: Vec<QueueCategory>,
    pub qr_data_input: String,
    pub selected_category: Option<String>,
    pub selected_printer_for_print: Option<String>,
    pub show_printer_modal: bool,
    pub current_ticket_to_print: Option<usize>,
    pub current_dashboard_printer: Option<String>,
    pub qr_preview: Option<Vec<u8>>,
    pub total_printed: u32,
}

#[derive(Debug, Clone)]
pub enum Message {
    // Login messages
    UsernameChanged(String),
    PasswordChanged(String),
    LoginPressed,
    LoginSuccess,
    LoginFailed(String),
    
    // Navigation
    GoToDashboard,
    GoToQueueService,
    Logout,
    
    // Dashboard messages
    QRDataChanged(String),
    DashboardPrinterSelected(String),
    GenerateQR,
    PrintQR,
    
    // Queue messages
    TakeQueue(String),
    PrintTicket(usize),
    CancelTicket(usize),
    PrinterModalSelected(String),
    ConfirmPrint,
    CancelPrintModal,
    CloseErrorMessage,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            screen: Screen::Login,
            username: String::new(),
            password: String::new(),
            is_loading: false,
            error_message: None,
            queue_tickets: Vec::new(),
            print_history: Vec::new(),
            selected_printer: None,
            printers: get_default_printers(),
            categories: get_default_categories(),
            qr_data_input: String::new(),
            selected_category: None,
            selected_printer_for_print: None,
            show_printer_modal: false,
            current_ticket_to_print: None,
            current_dashboard_printer: None,
            qr_preview: None,
            total_printed: 0,
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::UsernameChanged(name) => {
                self.username = name;
                self.error_message = None;
            }
            Message::PasswordChanged(pwd) => {
                self.password = pwd;
                self.error_message = None;
            }
            Message::LoginPressed => {
                if self.username.is_empty() {
                    self.error_message = Some("Username tidak boleh kosong".to_string());
                } else if self.password.len() < 3 {
                    self.error_message = Some("Password minimal 3 karakter".to_string());
                } else {
                    self.is_loading = true;
                    self.screen = Screen::Dashboard;
                    self.is_loading = false;
                }
            }
            Message::GoToDashboard => {
                self.screen = Screen::Dashboard;
                self.error_message = None;
            }
            Message::GoToQueueService => {
                self.screen = Screen::QueueService;
                self.error_message = None;
            }
            Message::Logout => {
                self.screen = Screen::Login;
                self.username.clear();
                self.password.clear();
                self.queue_tickets.clear();
                self.print_history.clear();
                self.qr_data_input.clear();
                self.error_message = None;
            }
            Message::QRDataChanged(data) => {
                self.qr_data_input = data;
                // Auto-generate QR preview
                if !self.qr_data_input.is_empty() {
                    if let Ok(qr) = crate::services::generate_qr(&self.qr_data_input) {
                        self.qr_preview = Some(qr);
                    }
                }
            }
            Message::DashboardPrinterSelected(printer_id) => {
                self.current_dashboard_printer = Some(printer_id);
            }
            Message::GenerateQR => {
                if self.qr_data_input.is_empty() {
                    self.error_message = Some("Input QR tidak boleh kosong".to_string());
                } else if let Ok(qr) = crate::services::generate_qr(&self.qr_data_input) {
                    self.qr_preview = Some(qr);
                    self.error_message = None;
                }
            }
            Message::PrintQR => {
                if self.qr_preview.is_none() {
                    self.error_message = Some("Generate QR terlebih dahulu".to_string());
                } else if self.current_dashboard_printer.is_none() {
                    self.error_message = Some("Pilih printer terlebih dahulu".to_string());
                } else {
                    let history_item = PrintHistoryItem {
                        id: uuid::Uuid::new_v4().to_string(),
                        data: self.qr_data_input.clone(),
                        printer: self.current_dashboard_printer.clone().unwrap_or_default(),
                        timestamp: crate::services::get_current_timestamp(),
                    };
                    self.print_history.insert(0, history_item);
                    self.total_printed += 1;
                    self.qr_data_input.clear();
                    self.qr_preview = None;
                    self.current_dashboard_printer = None;
                }
            }
            Message::TakeQueue(category) => {
                let ticket_num = crate::services::generate_ticket_number(&category);
                let qr_data = format!("TICKET_{}_{}_{}", category, ticket_num, chrono::Local::now().timestamp());
                let ticket = QueueTicket {
                    id: uuid::Uuid::new_v4().to_string(),
                    category: category.clone(),
                    category_name: self.categories
                        .iter()
                        .find(|c| c.id == category)
                        .map(|c| c.name.clone())
                        .unwrap_or_default(),
                    ticket_number: ticket_num,
                    status: "Antri".to_string(),
                    taken_at: crate::services::get_current_timestamp(),
                    qr_data: qr_data.clone(),
                };
                self.queue_tickets.insert(0, ticket);
            }
            Message::PrintTicket(idx) => {
                if idx < self.queue_tickets.len() {
                    self.show_printer_modal = true;
                    self.current_ticket_to_print = Some(idx);
                    self.selected_printer_for_print = None;
                }
            }
            Message::CancelTicket(idx) => {
                if idx < self.queue_tickets.len() {
                    self.queue_tickets.remove(idx);
                }
            }
            Message::PrinterModalSelected(printer_id) => {
                self.selected_printer_for_print = Some(printer_id);
            }
            Message::ConfirmPrint => {
                if let Some(idx) = self.current_ticket_to_print {
                    if let Some(printer) = &self.selected_printer_for_print {
                        let history_item = PrintHistoryItem {
                            id: uuid::Uuid::new_v4().to_string(),
                            data: self.queue_tickets[idx].qr_data.clone(),
                            printer: printer.clone(),
                            timestamp: crate::services::get_current_timestamp(),
                        };
                        self.print_history.insert(0, history_item);
                        self.total_printed += 1;
                        self.show_printer_modal = false;
                        self.current_ticket_to_print = None;
                        self.selected_printer_for_print = None;
                    }
                }
            }
            Message::CancelPrintModal => {
                self.show_printer_modal = false;
                self.current_ticket_to_print = None;
                self.selected_printer_for_print = None;
            }
            Message::CloseErrorMessage => {
                self.error_message = None;
            }
            Message::LoginSuccess => {
                // Already handled in LoginPressed
            }
            Message::LoginFailed(_) => {
                // Already handled in LoginPressed
            }
        }
    }
}
