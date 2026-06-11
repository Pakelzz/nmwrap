use std::{collections::HashSet, process::Command};

#[derive(Debug, Default, Clone)]
pub struct Wifi {
    pub list: Vec<String>,
    pub security: Vec<String>,
    pub in_use: Option<String>,
}

impl Wifi {
    pub fn set_in_use(&mut self, wifi: String) {
        self.in_use = Some(wifi);
    }

    pub fn get_list(&self) -> &[String] {
        &self.list
    }

    pub fn get_security(&self) -> &[String] {
        &self.security
    }

    pub fn get_used(&self) -> Option<&String> {
        self.in_use.as_ref()
    }
}

pub fn get_wifi_list() -> Option<Wifi> {
    let output = Command::new("nmcli")
        .args(["-t", "-f", "active,ssid,security", "dev", "wifi"])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);

    let mut wifi = Wifi::default();

    let mut seen = HashSet::new();
    let mut wifi_list = Vec::new();
    let mut security_list = Vec::new();

    for line in stdout.lines() {
        let mut parts = line.splitn(3, ':');

        let active = parts.next().unwrap_or("");
        let ssid = parts.next().unwrap_or("").trim();
        let security = parts.next().unwrap_or("").trim();

        if ssid.is_empty() {
            continue;
        }

        let ssid = ssid.to_string();

        if active == "yes" {
            wifi.set_in_use(ssid.clone());
        }

        if seen.insert(ssid.clone()) {
            wifi_list.push(ssid);
            security_list.push(security.to_string());
        }
    }

    wifi.list = wifi_list;
    wifi.security = security_list;
    Some(wifi)
}

pub fn connect(wifi: &str, password: &str) -> Result<(), String> {
    let output = Command::new("nmcli")
        .args(["dev", "wifi", "connect", wifi, "password", password])
        .output()
        .map_err(|err| err.to_string())?;

    if output.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);

        Err(stderr.trim().to_string())
    }
}

pub fn connection_free(wifi: &str) -> Result<(), String> {
    let output = Command::new("nmcli")
        .args(["dev", "wifi", "connect", wifi])
        .output()
        .map_err(|err| err.to_string())?;

    if output.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(stderr.trim().to_string())
    }
}

pub fn connection_up(wifi: &str) -> Result<(), String> {
    let output = Command::new("nmcli")
        .args(["connection", "up", wifi])
        .output()
        .map_err(|err| err.to_string())?;

    if output.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(stderr.trim().to_string())
    }
}

pub fn disconnect(wifi: &str) -> Result<(), String> {
    let output = Command::new("nmcli")
        .args(["connection", "down", wifi])
        .output()
        .map_err(|err| err.to_string())?;

    if output.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(stderr.trim().to_string())
    }
}

#[test]
fn test_new_get_wifi_list() {
    let test = get_wifi_list().unwrap();
    let lawak = test.get_security();
    println!("{:?}", lawak);
}
