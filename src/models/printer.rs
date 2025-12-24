use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Printer {
    pub id: String,
    pub name: String,
    pub location: String,
}

pub fn get_default_printers() -> Vec<Printer> {
    vec![
        Printer {
            id: "1".to_string(),
            name: "Printer A".to_string(),
            location: "Meja 1".to_string(),
        },
        Printer {
            id: "2".to_string(),
            name: "Printer B".to_string(),
            location: "Meja 2".to_string(),
        },
        Printer {
            id: "3".to_string(),
            name: "Printer C".to_string(),
            location: "Lobi".to_string(),
        },
        Printer {
            id: "4".to_string(),
            name: "Printer D".to_string(),
            location: "Farmasi".to_string(),
        },
    ]
}
