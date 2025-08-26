
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WiFiStatus {
    Disconnected,
    Connecting,
    Connected { ip: [u8; 4] },
    ApMode { ip: [u8; 4] },
}

pub trait WifiControl {
    fn set_station_config(&mut self, ssid: &str, password: &str) -> Result<(), String>;
    fn set_ap_config(&mut self, ssid: &str, password: &str) -> Result<(), String>;
    fn start(&mut self) -> Result<(), String>;
    fn connect(&mut self) -> Result<(), String>;
    fn send_status(&mut self, status: WiFiStatus);
}

#[cfg(feature = "esp32")]
mod esp32_impl {
    // Đặt code thực tế cho ESP32 ở đây, dùng esp-idf-svc, esp-idf-hal, ...
    // pub struct WiFiManager<'a> { ... }
    // impl<'a> WiFiManager<'a> { ... }
    // pub use ...;
    // (Bạn có thể copy code từ firmware thật vào đây)
}

#[cfg(not(feature = "esp32"))]
mod std_impl {
    use super::{WifiControl, WiFiStatus};

    pub struct WiFiManager<'a> {
        pub wifi: &'a mut dyn WifiControl,
    }

    impl<'a> WiFiManager<'a> {
        pub fn new(wifi: &'a mut dyn WifiControl) -> Self {
            Self { wifi }
        }

        pub fn connect_or_ap_mode(&mut self, ssid: &str, password: &str) -> Result<(), String> {
            self.wifi.set_station_config(ssid, password)?;
            match self.wifi.connect() {
                Ok(_) => {
                    self.wifi.send_status(WiFiStatus::Connected { ip: [192, 168, 1, 100] });
                }
                Err(_) => {
                    self.start_ap_mode()?;
                }
            }
            Ok(())
        }

        pub fn start_ap_mode(&mut self) -> Result<(), String> {
            self.wifi.set_ap_config("Notibox-Setup", "notibox123")?;
            self.wifi.start()?;
            self.wifi.send_status(WiFiStatus::ApMode { ip: [192, 168, 4, 1] });
            Ok(())
        }
    }
}

// Export chung tên WiFiManager cho cả hai trường hợp
#[cfg(feature = "esp32")]
pub use esp32_impl::WiFiManager;

#[cfg(not(feature = "esp32"))]
pub use std_impl::WiFiManager;