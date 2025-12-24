use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueTicket {
    pub id: String,
    pub category: String,
    pub category_name: String,
    pub ticket_number: u32,
    pub status: String,
    pub taken_at: String,
    pub qr_data: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueCategory {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub color: [f32; 3],
}

pub fn get_default_categories() -> Vec<QueueCategory> {
    vec![
        QueueCategory {
            id: "A".to_string(),
            name: "Pemeriksaan Umum".to_string(),
            icon: "🏥".to_string(),
            color: [0.239, 0.518, 0.655], // Blue 500
        },
        QueueCategory {
            id: "B".to_string(),
            name: "Kesehatan Ibu dan Anak".to_string(),
            icon: "👶".to_string(),
            color: [0.275, 0.804, 0.812], // Cyan 500
        },
        QueueCategory {
            id: "C".to_string(),
            name: "Kesehatan Gigi dan Mulut".to_string(),
            icon: "😁".to_string(),
            color: [0.278, 0.275, 0.427], // Dark Blue 600
        },
        QueueCategory {
            id: "D".to_string(),
            name: "Keluarga Berencana".to_string(),
            icon: "👨‍👩‍👧".to_string(),
            color: [0.671, 0.933, 0.847], // Light Green 500
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrintHistoryItem {
    pub id: String,
    pub data: String,
    pub printer: String,
    pub timestamp: String,
}
