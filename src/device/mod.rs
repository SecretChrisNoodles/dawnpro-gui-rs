pub mod protocol;

use std::thread;
use std::time::Duration;

use rusb::{DeviceHandle, GlobalContext};
use thiserror::Error;

use crate::config::AppConfig;
use protocol::{raw_volume_to_step, step_to_raw_volume, DigitalFilter, Gain, LedStatus};

const USB_TIMEOUT: Duration = Duration::from_secs(1);
const TRANSFER_DELAY: Duration = Duration::from_millis(50);

#[derive(Debug, Error)]
pub enum DeviceError {
    #[error("Dispositivo Moondrop Dawn Pro no conectado")]
    NotConnected,
    #[error("Error de transferencia USB: {0}")]
    Usb(#[from] rusb::Error),
    #[error("Respuesta USB inválida (se esperaban al menos {expected} bytes, recibidos {actual})")]
    ShortResponse { expected: usize, actual: usize },
}

#[derive(Debug, Clone)]
pub struct DeviceState {
    pub volume: u8,
    pub gain: Gain,
    pub led: LedStatus,
    pub filter: DigitalFilter,
}

pub struct MoondropDevice {
    config: AppConfig,
    handle: Option<DeviceHandle<GlobalContext>>,
}

impl MoondropDevice {
    pub fn new(config: AppConfig, auto_connect: bool) -> Self {
        let mut dev = Self {
            config,
            handle: None,
        };
        if auto_connect {
            let _ = dev.connect();
        }
        dev
    }

    pub fn connect(&mut self) -> bool {
        let vid = self.config.device_identifiers.moondrop_vid;
        let pid = self.config.device_identifiers.dawn_pro_pid;
        match rusb::open_device_with_vid_pid(vid, pid) {
            Some(handle) => {
                log::info!("Moondrop Dawn Pro connected (VID: {vid:#06x}, PID: {pid:#06x}).");
                self.handle = Some(handle);
                true
            }
            None => {
                log::warn!("Moondrop Dawn Pro not found (VID: {vid:#06x}, PID: {pid:#06x}).");
                self.handle = None;
                false
            }
        }
    }

    pub fn is_connected(&self) -> bool {
        self.handle.is_some()
    }

    pub fn disconnect(&mut self) {
        self.handle = None;
    }

    fn write_control(&mut self, data: &[u8]) -> Result<(), DeviceError> {
        let c = &self.config.device_constants;
        let handle = self.handle.as_ref().ok_or(DeviceError::NotConnected)?;
        thread::sleep(TRANSFER_DELAY);
        match handle.write_control(
            c.bm_request_type_out,
            c.b_request,
            c.w_value,
            c.w_index,
            data,
            USB_TIMEOUT,
        ) {
            Ok(_) => Ok(()),
            Err(err) => {
                log::error!("USB write_control failed: {err}");
                self.handle = None;
                Err(DeviceError::Usb(err))
            }
        }
    }

    fn read_control(&mut self) -> Result<Vec<u8>, DeviceError> {
        let c = &self.config.device_constants;
        let len = c.data_length.max(7);
        let handle = self.handle.as_ref().ok_or(DeviceError::NotConnected)?;
        thread::sleep(TRANSFER_DELAY);
        let mut buf = vec![0u8; len];
        match handle.read_control(
            c.bm_request_type_in,
            c.b_request_get,
            c.w_value,
            c.w_index,
            &mut buf,
            USB_TIMEOUT,
        ) {
            Ok(read) => {
                buf.truncate(read);
                Ok(buf)
            }
            Err(err) => {
                log::error!("USB read_control failed: {err}");
                self.handle = None;
                Err(DeviceError::Usb(err))
            }
        }
    }

    pub fn refresh_volume(&mut self) -> Result<(), DeviceError> {
        let cmd = self.config.device_constants.volume_refresh_data.clone();
        self.write_control(&cmd)
    }

    /// Reads volume, gain, LED status, and filter in minimal USB roundtrips.
    pub fn read_full_state(&mut self) -> Result<DeviceState, DeviceError> {
        // 1. Read volume
        self.refresh_volume()?;
        let vol_resp = self.read_control()?;
        if vol_resp.len() < 5 {
            return Err(DeviceError::ShortResponse {
                expected: 5,
                actual: vol_resp.len(),
            });
        }
        let volume = raw_volume_to_step(vol_resp[4]);

        // 2. Read filter, gain, and LED in a single 0xA3 query
        self.write_control(&[0xC0, 0xA5, 0xA3])?;
        let state_resp = self.read_control()?;
        if state_resp.len() < 6 {
            return Err(DeviceError::ShortResponse {
                expected: 6,
                actual: state_resp.len(),
            });
        }

        let filter = DigitalFilter::from_payload(state_resp[3])
            .unwrap_or(DigitalFilter::FastRollOffLowLatency);
        let gain = Gain::from_payload(state_resp[4]).unwrap_or(Gain::Low);
        let led = LedStatus::from_payload(state_resp[5]).unwrap_or(LedStatus::On);

        Ok(DeviceState {
            volume,
            gain,
            led,
            filter,
        })
    }

    pub fn set_volume(&mut self, step: u8) -> Result<(), DeviceError> {
        let payload = step_to_raw_volume(step);
        self.write_control(&[0xC0, 0xA5, 0x04, payload])?;
        self.refresh_volume()?;
        log::info!("Volume set to {step} (payload {payload:#04x}).");
        Ok(())
    }

    pub fn set_gain(&mut self, gain: Gain) -> Result<(), DeviceError> {
        let payload = gain.to_payload();
        self.write_control(&[0xC0, 0xA5, 0x02, payload])?;
        self.refresh_volume()?;
        log::info!("Gain set to {:?}.", gain);
        Ok(())
    }

    pub fn set_led_status(&mut self, status: LedStatus) -> Result<(), DeviceError> {
        let payload = status.to_payload();
        self.write_control(&[0xC0, 0xA5, 0x06, payload])?;
        log::info!("LED status set to {:?}.", status);
        Ok(())
    }

    pub fn set_filter(&mut self, filter: DigitalFilter) -> Result<(), DeviceError> {
        let payload = filter.to_payload();
        self.write_control(&[0xC0, 0xA5, 0x01, payload])?;
        log::info!("Filter set to {:?}.", filter);
        Ok(())
    }
}
