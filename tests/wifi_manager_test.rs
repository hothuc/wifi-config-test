use wifi_config_test::{WiFiManager, WifiControl, WiFiStatus};

struct MockWifi {
    pub log: Vec<String>,
    pub fail_connect: bool,
    pub status: Vec<WiFiStatus>,
}

impl WifiControl for MockWifi {
    fn set_station_config(&mut self, ssid: &str, password: &str) -> Result<(), String> {
        self.log.push(format!("set_station_config:{ssid}:{password}"));
        Ok(())
    }
    fn set_ap_config(&mut self, ssid: &str, password: &str) -> Result<(), String> {
        self.log.push(format!("set_ap_config:{ssid}:{password}"));
        Ok(())
    }
    fn start(&mut self) -> Result<(), String> {
        self.log.push("start".to_string());
        Ok(())
    }
    fn connect(&mut self) -> Result<(), String> {
        self.log.push("connect".to_string());
        if self.fail_connect {
            Err("fail".to_string())
        } else {
            Ok(())
        }
    }
    fn send_status(&mut self, status: WiFiStatus) {
        self.status.push(status);
    }
}

#[test]
fn test_connect_success() {
    let mut wifi = MockWifi { log: vec![], fail_connect: false, status: vec![] };
    let mut manager = WiFiManager::new(&mut wifi);
    let result = manager.connect_or_ap_mode("ssid", "pass");
    assert!(result.is_ok());
    assert_eq!(wifi.log, vec![
        "set_station_config:ssid:pass",
        "connect"
    ]);
    assert_eq!(wifi.status, vec![
        WiFiStatus::Connected { ip: [192,168,1,100] }
    ]);
}

#[test]
fn test_connect_fail_then_ap() {
    let mut wifi = MockWifi { log: vec![], fail_connect: true, status: vec![] };
    let mut manager = WiFiManager::new(&mut wifi);
    let result = manager.connect_or_ap_mode("ssid", "pass");
    assert!(result.is_ok());
    assert_eq!(wifi.log, vec![
        "set_station_config:ssid:pass",
        "connect",
        "set_ap_config:Notibox-Setup:notibox123",
        "start"
    ]);
    assert_eq!(wifi.status, vec![
        WiFiStatus::ApMode { ip: [192,168,4,1] }
    ]);
}