use qrcode::QrCode;

/// Generate QR code dari text input
pub fn generate_qr(data: &str) -> Result<Vec<u8>, String> {
    if data.is_empty() {
        return Err("Data tidak boleh kosong".to_string());
    }

    let code = QrCode::new(data)
        .map_err(|e| format!("Gagal generate QR: {}", e))?;

    let image = code.render::<image::Luma<u8>>()
        .min_dimensions(300, 300)
        .build();

    // Konversi image ke PNG bytes
    let dynamic_image = image::DynamicImage::ImageLuma8(image);
    let mut buffer = Vec::new();
    dynamic_image
        .write_to(&mut std::io::Cursor::new(&mut buffer), image::ImageFormat::Png)
        .map_err(|e| format!("Gagal konversi image: {}", e))?;

    Ok(buffer)
}

/// Generate ticket number
pub fn generate_ticket_number(category: &str) -> u32 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap();
    let timestamp = duration.as_secs() % 10000; // Last 4 digits
    (timestamp as u32) * 10 + category.chars().next().unwrap() as u32 % 10
}

/// Format current timestamp
pub fn get_current_timestamp() -> String {
    use chrono::Local;
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}
