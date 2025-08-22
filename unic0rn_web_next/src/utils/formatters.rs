use uuid::Uuid;

pub fn format_uuid_short(uuid: &Uuid) -> String {
    uuid.to_string()[..8].to_string()
}

pub fn format_bytes(bytes: f32) -> String {
    if bytes < 1024.0 {
        format!("{:.0}B", bytes)
    } else if bytes < 1024.0 * 1024.0 {
        format!("{:.1}KB", bytes / 1024.0)
    } else if bytes < 1024.0 * 1024.0 * 1024.0 {
        format!("{:.1}MB", bytes / 1024.0 / 1024.0)
    } else {
        format!("{:.1}GB", bytes / 1024.0 / 1024.0 / 1024.0)
    }
}

pub fn v1b3c0r3_transform(text: &str) -> String {
    text.chars().map(|c| {
        match c.to_ascii_lowercase() {
            'a' => '4',
            'e' => '3',
            'i' => '1',
            'o' => '0',
            's' => '5',
            't' => '7',
            _ => c,
        }
    }).collect()
}