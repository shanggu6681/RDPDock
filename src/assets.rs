pub fn embedded_background(name: &str) -> Option<&'static [u8]> {
    match name.trim().to_ascii_lowercase().as_str() {
        "bg1.jpg" | "bg1" => Some(include_bytes!("../assets/backgrounds/bg1.jpg")),
        "bg2.jpg" | "bg2" => Some(include_bytes!("../assets/backgrounds/bg2.jpg")),
        "bg3.jpg" | "bg3" => Some(include_bytes!("../assets/backgrounds/bg3.jpg")),
        "bg4.jpg" | "bg4" => Some(include_bytes!("../assets/backgrounds/bg4.jpg")),
        "bg5.jpg" | "bg5" => Some(include_bytes!("../assets/backgrounds/bg5.jpg")),
        "bg6.jpg" | "bg6" => Some(include_bytes!("../assets/backgrounds/bg6.jpg")),
        _ => None,
    }
}
