use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct DeviceConstants {
    #[serde(rename = "BM_REQUEST_TYPE_OUT")]
    pub bm_request_type_out: u8,
    #[serde(rename = "BM_REQUEST_TYPE_IN")]
    pub bm_request_type_in: u8,
    #[serde(rename = "B_REQUEST")]
    pub b_request: u8,
    #[serde(rename = "B_REQUEST_GET")]
    pub b_request_get: u8,
    #[serde(rename = "W_VALUE")]
    pub w_value: u16,
    #[serde(rename = "W_INDEX")]
    pub w_index: u16,
    #[serde(rename = "VOLUME_REFRESH_DATA")]
    pub volume_refresh_data: Vec<u8>,
    #[serde(rename = "DATA_LENGTH")]
    pub data_length: usize,
    #[serde(rename = "LED_STATUS_ENABLED")]
    pub led_status_enabled: u8,
    #[serde(rename = "LED_STATUS_TEMP_OFF")]
    pub led_status_temp_off: u8,
    #[serde(rename = "LED_STATUS_OFF")]
    pub led_status_off: u8,
}

impl Default for DeviceConstants {
    fn default() -> Self {
        Self {
            bm_request_type_out: 0x43,
            bm_request_type_in: 0xC3,
            b_request: 160,
            b_request_get: 161,
            w_value: 0x0000,
            w_index: 0x09A0,
            volume_refresh_data: vec![0xC0, 0xA5, 0xA2],
            data_length: 7,
            led_status_enabled: 0,
            led_status_temp_off: 1,
            led_status_off: 2,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct DeviceIdentifiers {
    #[serde(rename = "MOONDROP_VID")]
    pub moondrop_vid: u16,
    #[serde(rename = "DAWN_PRO_PID")]
    pub dawn_pro_pid: u16,
    #[serde(rename = "VOLUME_MAX")]
    pub volume_max: u8,
    #[serde(rename = "VOLUME_MIN")]
    pub volume_min: u8,
}

impl Default for DeviceIdentifiers {
    fn default() -> Self {
        Self {
            moondrop_vid: 0x2FC6,
            dawn_pro_pid: 0xF06A,
            volume_max: 0x00,
            volume_min: 0x70,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct DefaultSettings {
    #[serde(rename = "DEFAULT_VOLUME")]
    pub default_volume: u8,
    #[serde(rename = "DEFAULT_LED_STATUS")]
    pub default_led_status: String,
    #[serde(rename = "DEFAULT_GAIN")]
    pub default_gain: String,
    #[serde(rename = "DEFAULT_FILTER")]
    pub default_filter: String,
    #[serde(rename = "LANGUAGE")]
    pub language: String,
}

impl Default for DefaultSettings {
    fn default() -> Self {
        Self {
            default_volume: 50,
            default_led_status: "On".to_string(),
            default_gain: "Low".to_string(),
            default_filter: "Fast Roll-Off Low Latency".to_string(),
            language: "en".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct UIMetrics {
    #[serde(rename = "WINDOW_WIDTH")]
    pub window_width: i32,
    #[serde(rename = "WINDOW_HEIGHT")]
    pub window_height: i32,
    #[serde(rename = "MARGIN_TOP")]
    pub margin_top: i32,
    #[serde(rename = "MARGIN_BOTTOM")]
    pub margin_bottom: i32,
    #[serde(rename = "MARGIN_START")]
    pub margin_start: i32,
    #[serde(rename = "MARGIN_END")]
    pub margin_end: i32,
    #[serde(rename = "SPACING")]
    pub spacing: i32,
}

impl Default for UIMetrics {
    fn default() -> Self {
        Self {
            window_width: 400,
            window_height: 300,
            margin_top: 10,
            margin_bottom: 20,
            margin_start: 10,
            margin_end: 10,
            spacing: 10,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct LoggingConfig {
    #[serde(rename = "LOG_LEVEL")]
    pub log_level: String,
    #[serde(rename = "LOG_FORMAT")]
    pub log_format: String,
    #[serde(rename = "LOG_FILE")]
    pub log_file: Option<String>,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            log_level: "INFO".to_string(),
            log_format: "%(asctime)s - %(levelname)s - %(message)s".to_string(),
            log_file: None,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppConfig {
    pub device_constants: DeviceConstants,
    pub device_identifiers: DeviceIdentifiers,
    pub default_settings: DefaultSettings,
    pub ui_metrics: UIMetrics,
    pub logging: LoggingConfig,
}

impl AppConfig {
    /// Returns `~/.config/dawnpro/config.json`.
    pub fn user_config_path() -> PathBuf {
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        base.join("dawnpro").join("config.json")
    }

    /// Loads configuration from `~/.config/dawnpro/config.json`, falling back to defaults.
    pub fn load_default_location() -> Self {
        let user_path = Self::user_config_path();
        if user_path.exists() {
            match Self::load_from_file(&user_path) {
                Ok(cfg) => return cfg,
                Err(err) => log::warn!("Failed to parse {}: {err}; using defaults.", user_path.display()),
            }
        }
        Self::default()
    }

    pub fn load_from_file(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let contents = fs::read_to_string(path)?;
        let cfg: AppConfig = serde_json::from_str(&contents)?;
        Ok(cfg)
    }

    pub fn save_to_file(&self, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_json_matches_python_schema() {
        let cfg = AppConfig::default();
        let json = serde_json::to_string_pretty(&cfg).unwrap();
        assert!(json.contains("\"MOONDROP_VID\": 12230"));
        assert!(json.contains("\"DAWN_PRO_PID\": 61546"));
        assert!(json.contains("\"DEFAULT_FILTER\": \"Fast Roll-Off Low Latency\""));

        let parsed: AppConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(cfg, parsed);
    }

    #[test]
    fn partial_json_uses_defaults() {
        let raw = r#"{ "default_settings": { "DEFAULT_VOLUME": 35 } }"#;
        let parsed: AppConfig = serde_json::from_str(raw).unwrap();
        assert_eq!(parsed.default_settings.default_volume, 35);
        assert_eq!(parsed.default_settings.default_gain, "Low");
        assert_eq!(parsed.device_identifiers.moondrop_vid, 0x2FC6);
    }
}
