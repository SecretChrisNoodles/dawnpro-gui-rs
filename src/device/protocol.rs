/// Raw hardware volume lookup table for steps 0..=60 (0xFF = muted, 0x00 = 0.0 dB full scale).
pub const VOLUME_TABLE: [u8; 61] = [
    0xFF, 0xC8, 0xB4, 0xAA, 0xA0, 0x96, 0x8C, 0x82, 0x7A, 0x74,
    0x6E, 0x6A, 0x66, 0x62, 0x5E, 0x5A, 0x58, 0x56, 0x54, 0x52,
    0x50, 0x4E, 0x4C, 0x4A, 0x48, 0x46, 0x44, 0x42, 0x40, 0x3E,
    0x3C, 0x3A, 0x38, 0x36, 0x34, 0x32, 0x30, 0x2E, 0x2C, 0x2A,
    0x28, 0x26, 0x24, 0x22, 0x20, 0x1E, 0x1C, 0x1A, 0x18, 0x16,
    0x14, 0x12, 0x10, 0x0E, 0x0C, 0x0A, 0x08, 0x06, 0x04, 0x02,
    0x00,
];

pub const MAX_VOLUME_STEP: u8 = 60;

/// Converts a raw USB volume byte into a UI step (0..=60).
pub fn raw_volume_to_step(raw: u8) -> u8 {
    VOLUME_TABLE
        .iter()
        .position(|&v| v == raw)
        .map(|idx| idx as u8)
        .unwrap_or(0)
}

/// Converts a UI volume step (0..=60) into a raw USB payload byte.
pub fn step_to_raw_volume(step: u8) -> u8 {
    VOLUME_TABLE[step.min(MAX_VOLUME_STEP) as usize]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gain {
    Low,
    High,
}

impl Gain {
    pub fn to_payload(self) -> u8 {
        match self {
            Gain::Low => 0,
            Gain::High => 1,
        }
    }

    pub fn from_payload(value: u8) -> Option<Self> {
        match value {
            0 => Some(Gain::Low),
            1 => Some(Gain::High),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Gain::Low => "Low",
            Gain::High => "High",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LedStatus {
    On,
    TemporarilyOff,
    Off,
}

impl LedStatus {
    pub fn to_payload(self) -> u8 {
        match self {
            LedStatus::On => 0,
            LedStatus::TemporarilyOff => 1,
            LedStatus::Off => 2,
        }
    }

    pub fn from_payload(value: u8) -> Option<Self> {
        match value {
            0 => Some(LedStatus::On),
            1 => Some(LedStatus::TemporarilyOff),
            2 => Some(LedStatus::Off),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            LedStatus::On => "On",
            LedStatus::TemporarilyOff => "Temporarily Off",
            LedStatus::Off => "Off",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DigitalFilter {
    FastRollOffLowLatency,
    FastRollOffPhaseCompensated,
    SlowRollOffLowLatency,
    SlowRollOffPhaseCompensated,
    NonOversampling,
}

pub struct FilterMetadata {
    pub filter: DigitalFilter,
    pub name: &'static str,
    pub icon: &'static str,
}

pub const ALL_FILTERS: [FilterMetadata; 5] = [
    FilterMetadata {
        filter: DigitalFilter::FastRollOffLowLatency,
        name: "Fast Roll-Off Low Latency",
        icon: "media-seek-forward-symbolic",
    },
    FilterMetadata {
        filter: DigitalFilter::FastRollOffPhaseCompensated,
        name: "Fast Roll-Off Phase Compensated",
        icon: "audio-headphones-symbolic",
    },
    FilterMetadata {
        filter: DigitalFilter::SlowRollOffLowLatency,
        name: "Slow Roll-Off Low Latency",
        icon: "audio-speakers-symbolic",
    },
    FilterMetadata {
        filter: DigitalFilter::SlowRollOffPhaseCompensated,
        name: "Slow Roll-Off Phase Compensated",
        icon: "audio-x-generic-symbolic",
    },
    FilterMetadata {
        filter: DigitalFilter::NonOversampling,
        name: "Non-Oversampling",
        icon: "media-optical-symbolic",
    },
];

impl DigitalFilter {
    pub fn to_payload(self) -> u8 {
        match self {
            DigitalFilter::FastRollOffLowLatency => 0,
            DigitalFilter::FastRollOffPhaseCompensated => 1,
            DigitalFilter::SlowRollOffLowLatency => 2,
            DigitalFilter::SlowRollOffPhaseCompensated => 3,
            DigitalFilter::NonOversampling => 4,
        }
    }

    pub fn from_payload(value: u8) -> Option<Self> {
        match value {
            0 => Some(DigitalFilter::FastRollOffLowLatency),
            1 => Some(DigitalFilter::FastRollOffPhaseCompensated),
            2 => Some(DigitalFilter::SlowRollOffLowLatency),
            3 => Some(DigitalFilter::SlowRollOffPhaseCompensated),
            4 => Some(DigitalFilter::NonOversampling),
            _ => None,
        }
    }

    pub fn metadata(self) -> &'static FilterMetadata {
        &ALL_FILTERS[self.to_payload() as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_conversion_roundtrip() {
        for step in 0..=MAX_VOLUME_STEP {
            let raw = step_to_raw_volume(step);
            assert_eq!(raw_volume_to_step(raw), step);
        }
        assert_eq!(step_to_raw_volume(0), 0xFF);
        assert_eq!(step_to_raw_volume(60), 0x00);
        assert_eq!(step_to_raw_volume(99), 0x00);
        assert_eq!(raw_volume_to_step(0x99), 0);
    }

    #[test]
    fn gain_led_filter_roundtrips() {
        assert_eq!(Gain::from_payload(Gain::Low.to_payload()), Some(Gain::Low));
        assert_eq!(Gain::from_payload(Gain::High.to_payload()), Some(Gain::High));
        assert_eq!(Gain::from_payload(9), None);

        for led in [LedStatus::On, LedStatus::TemporarilyOff, LedStatus::Off] {
            assert_eq!(LedStatus::from_payload(led.to_payload()), Some(led));
        }
        assert_eq!(LedStatus::from_payload(9), None);

        for meta in &ALL_FILTERS {
            let f = meta.filter;
            assert_eq!(DigitalFilter::from_payload(f.to_payload()), Some(f));
            assert_eq!(f.metadata().name, meta.name);
        }
        assert_eq!(DigitalFilter::from_payload(9), None);
    }
}
