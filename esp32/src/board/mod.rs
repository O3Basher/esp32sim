//! Boards wired for the classic ESP32, independent of S3 pin assignments.
//!
//! - `TtgoTDisplay` — the LilyGO TTGO T-Display: an ST7789 135×240 on VSPI, two buttons
//! - `UlanziTc001` — the Ulanzi TC001 pixel clock: a 32×8 WS2812 matrix on RMT, three buttons
//! - `Wroom32` — the bare Espressif ESP32-WROOM-32 module (`wroom32`, `esp32-wroom-32`, ESP32-D0WDQ6, 4 MB flash, no PSRAM)
//! - `NoBoard` — a bare module (`none`, `bare`, `esp32dev`): nothing on the pins, console only
//! - `esp32dev-loopback` — the SPI loopback fixture in `crate::spi`
pub mod tdisplay;
pub mod aithinker;
pub mod ulanzi;
pub mod cyd;

pub use tdisplay::*;

/// Bare Espressif ESP32-WROOM-32 module (ESP32-D0WDQ6, 4 MB SPI flash, no PSRAM): console only,
/// with `uses_gpio_edges() == false` so the scheduler skips board edge polling as on `NoBoard`.
pub struct Wroom32;
impl esp_soc::BoardModel for Wroom32 {
    fn name(&self) -> &'static str { "wroom32" }
    fn uses_gpio_edges(&self) -> bool { false }
}

pub fn make_board(name: &str) -> Option<esp_soc::Board> {
    match name {
        "none" | "bare" | "esp32dev" => Some(Box::new(esp_soc::NoBoard)),
        "wroom32" | "esp32-wroom-32" => Some(Box::new(Wroom32)),
        "ttgo-tdisplay" | "tdisplay" => Some(Box::new(TtgoTDisplay::new())),
        "ai-thinker-cam" | "esp32cam" => Some(Box::new(aithinker::AiThinkerCam::default())),
        "cyd" | "esp32-2432s028" => Some(Box::new(cyd::Cyd::new())),
        "ulanzi-tc001" | "tc001" => Some(Box::new(ulanzi::UlanziTc001::new())),
        _ => crate::spi::make_board(name),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn classic_boards_reject_s3_names() {
        for name in ["none", "bare", "esp32dev", "wroom32", "esp32-wroom-32", "ttgo-tdisplay", "tdisplay", "ulanzi-tc001", "tc001"] { assert!(super::make_board(name).is_some()); }
        for alias in ["wroom32", "esp32-wroom-32"] {
            let b = super::make_board(alias).unwrap();
            assert_eq!(b.name(), "wroom32");
            assert!(!b.uses_gpio_edges());
        }
        for name in ["waveshare-amoled18-v2", "waveshare-lcd4b", "atech14", "waveshare-c6-lcd147"] { assert!(super::make_board(name).is_none()); }
    }
}
