use crate::device::protocol::{DigitalFilter, Gain, LedStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    En,
    De,
    Es,
}

impl Language {
    pub const ALL: [Language; 3] = [Language::En, Language::De, Language::Es];

    pub fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_lowercase().as_str() {
            "de" | "deu" | "ger" | "deutsch" => Language::De,
            "es" | "spa" | "esp" | "español" => Language::Es,
            _ => Language::En,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::De => "de",
            Language::Es => "es",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Language::En => "EN",
            Language::De => "DE",
            Language::Es => "ES",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Language::En => "English",
            Language::De => "Deutsch",
            Language::Es => "Español",
        }
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Language::En => &EN_STRINGS,
            Language::De => &DE_STRINGS,
            Language::Es => &ES_STRINGS,
        }
    }

    pub fn filter_text(self, filter: DigitalFilter) -> (&'static str, &'static str) {
        let idx = filter.to_payload() as usize;
        match self {
            Language::En => EN_FILTERS[idx],
            Language::De => DE_FILTERS[idx],
            Language::Es => ES_FILTERS[idx],
        }
    }

    pub fn gain_label(self, gain: Gain) -> &'static str {
        let s = self.strings();
        match gain {
            Gain::Low => s.gain_low_name,
            Gain::High => s.gain_high_name,
        }
    }

    pub fn led_label(self, status: LedStatus) -> &'static str {
        let s = self.strings();
        match status {
            LedStatus::On => s.led_on,
            LedStatus::TemporarilyOff => s.led_temp,
            LedStatus::Off => s.led_off,
        }
    }
}

pub struct Strings {
    pub status_searching: &'static str,
    pub status_connected: &'static str,
    pub status_disconnected: &'static str,
    pub status_tooltip: &'static str,
    pub refresh_tooltip: &'static str,
    pub save_tooltip: &'static str,
    pub about_tooltip: &'static str,
    pub lang_tooltip: &'static str,

    pub hero_connected: &'static str,
    pub hero_disconnected: &'static str,

    pub volume_heading: &'static str,
    pub muted_db: &'static str,
    pub mute_btn: &'static str,
    pub unmute_btn: &'static str,

    pub gain_heading: &'static str,
    pub gain_low_btn: &'static str,
    pub gain_high_btn: &'static str,
    pub gain_low_name: &'static str,
    pub gain_high_name: &'static str,
    pub gain_desc: &'static str,

    pub led_heading: &'static str,
    pub led_on: &'static str,
    pub led_temp: &'static str,
    pub led_off: &'static str,
    pub led_desc: &'static str,

    pub filters_heading: &'static str,

    pub sync_btn: &'static str,
    pub save_btn: &'static str,

    pub toast_muted: &'static str,
    pub toast_resumed_prefix: &'static str,
    pub toast_gain_prefix: &'static str,
    pub toast_led_prefix: &'static str,
    pub toast_filter_prefix: &'static str,
    pub toast_not_found: &'static str,
    pub toast_synced: &'static str,
    pub toast_sync_error_prefix: &'static str,
    pub toast_saved: &'static str,
    pub toast_save_error_prefix: &'static str,

    pub about_comments: &'static str,
}

static EN_STRINGS: Strings = Strings {
    status_searching: "Searching...",
    status_connected: "Connected",
    status_disconnected: "Disconnected",
    status_tooltip: "USB connection status (Click to reconnect)",
    refresh_tooltip: "Sync with DAC (Ctrl+R)",
    save_tooltip: "Save current settings as default (Ctrl+S)",
    about_tooltip: "About",
    lang_tooltip: "Language",

    hero_connected: "Dual CS43131 · PCM 32-bit/768kHz · DSD256 · USB 2.0",
    hero_disconnected: "Connect your Moondrop Dawn Pro via USB to sync settings.",

    volume_heading: "Hardware Volume",
    muted_db: "-∞ dB (Muted)",
    mute_btn: "Mute",
    unmute_btn: "Unmute",

    gain_heading: "Output Gain",
    gain_low_btn: "Low · 1.2 Vrms",
    gain_high_btn: "High · 4.0 Vrms",
    gain_low_name: "Low",
    gain_high_name: "High",
    gain_desc: "Low: cleanest noise floor for sensitive IEMs. High: extra power for demanding headphones.",

    led_heading: "Front LED Indicator",
    led_on: "On",
    led_temp: "Temporary",
    led_off: "Off",
    led_desc: "Shows active sample rate: Red (<48 kHz), Blue (>48 kHz), White (DSD).",

    filters_heading: "CS43131 Digital Filters",

    sync_btn: "Sync",
    save_btn: "Save as Default",

    toast_muted: "Audio muted",
    toast_resumed_prefix: "Volume restored",
    toast_gain_prefix: "Gain set to",
    toast_led_prefix: "LED mode",
    toast_filter_prefix: "Filter",
    toast_not_found: "Moondrop Dawn Pro device not found",
    toast_synced: "Settings synced with DAC",
    toast_sync_error_prefix: "Sync error",
    toast_saved: "Settings saved to ~/.config/dawnpro/config.json",
    toast_save_error_prefix: "Failed to save",

    about_comments: "Hi-Fi control center for the Moondrop Dawn Pro portable DAC/AMP.\nBit-perfect hardware volume, selectable gain, Cirrus Logic CS43131 digital filters, and LED indicator control.",
};

static DE_STRINGS: Strings = Strings {
    status_searching: "Suche...",
    status_connected: "Verbunden",
    status_disconnected: "Getrennt",
    status_tooltip: "USB-Verbindungsstatus (Klicken zum Neuverbinden)",
    refresh_tooltip: "Mit DAC synchronisieren (Strg+R)",
    save_tooltip: "Aktuelle Einstellungen als Standard speichern (Strg+S)",
    about_tooltip: "Über",
    lang_tooltip: "Sprache",

    hero_connected: "Dual CS43131 · PCM 32-Bit/768kHz · DSD256 · USB 2.0",
    hero_disconnected: "Verbinde deinen Moondrop Dawn Pro per USB, um Einstellungen zu synchronisieren.",

    volume_heading: "Hardware-Lautstärke",
    muted_db: "-∞ dB (Stumm)",
    mute_btn: "Stumm",
    unmute_btn: "Ton an",

    gain_heading: "Ausgangsverstärkung",
    gain_low_btn: "Niedrig · 1,2 Vrms",
    gain_high_btn: "Hoch · 4,0 Vrms",
    gain_low_name: "Niedrig",
    gain_high_name: "Hoch",
    gain_desc: "Niedrig: maximales Rauschverhalten für empfindliche IEMs. Hoch: mehr Leistung für anspruchsvolle Kopfhörer.",

    led_heading: "Front-LED-Anzeige",
    led_on: "Ein",
    led_temp: "Temporär",
    led_off: "Aus",
    led_desc: "Zeigt die aktive Abtastrate an: Rot (<48 kHz), Blau (>48 kHz), Weiß (DSD).",

    filters_heading: "CS43131 Digitalfilter",

    sync_btn: "Synchronisieren",
    save_btn: "Als Standard speichern",

    toast_muted: "Audio stummgeschaltet",
    toast_resumed_prefix: "Lautstärke wiederhergestellt",
    toast_gain_prefix: "Verstärkung gesetzt auf",
    toast_led_prefix: "LED-Modus",
    toast_filter_prefix: "Filter",
    toast_not_found: "Moondrop Dawn Pro nicht gefunden",
    toast_synced: "Einstellungen mit DAC synchronisiert",
    toast_sync_error_prefix: "Synchronisationsfehler",
    toast_saved: "Einstellungen in ~/.config/dawnpro/config.json gespeichert",
    toast_save_error_prefix: "Fehler beim Speichern",

    about_comments: "Hi-Fi-Kontrollzentrum für den portablen Moondrop Dawn Pro DAC/AMP.\nBitgenaue Hardware-Lautstärke, wählbare Verstärkung, Cirrus Logic CS43131 Digitalfilter und LED-Steuerung.",
};

static ES_STRINGS: Strings = Strings {
    status_searching: "Buscando...",
    status_connected: "Conectado",
    status_disconnected: "Sin conexión",
    status_tooltip: "Estado de conexión USB (Haz clic para reconectar)",
    refresh_tooltip: "Sincronizar con DAC (Ctrl+R)",
    save_tooltip: "Guardar configuración actual como inicial (Ctrl+S)",
    about_tooltip: "Acerca de",
    lang_tooltip: "Idioma",

    hero_connected: "Dual CS43131 · PCM 32-bit/768kHz · DSD256 · USB 2.0",
    hero_disconnected: "Conecta tu Moondrop Dawn Pro por USB para sincronizar los ajustes.",

    volume_heading: "Volumen de hardware",
    muted_db: "-∞ dB (Silenciado)",
    mute_btn: "Silenciar",
    unmute_btn: "Reanudar",

    gain_heading: "Ganancia de salida",
    gain_low_btn: "Baja · 1.2 Vrms",
    gain_high_btn: "Alta · 4.0 Vrms",
    gain_low_name: "Baja",
    gain_high_name: "Alta",
    gain_desc: "Baja: máxima limpieza para IEMs sensibles. Alta: mayor potencia para auriculares exigentes.",

    led_heading: "Indicador LED frontal",
    led_on: "Encendido",
    led_temp: "Temporal",
    led_off: "Apagado",
    led_desc: "Indica la tasa de muestreo: Rojo (<48 kHz), Azul (>48 kHz), Blanco (DSD).",

    filters_heading: "Filtros digitales CS43131",

    sync_btn: "Sincronizar",
    save_btn: "Guardar por defecto",

    toast_muted: "Audio silenciado",
    toast_resumed_prefix: "Volumen reanudado",
    toast_gain_prefix: "Ganancia establecida en",
    toast_led_prefix: "LED configurado en",
    toast_filter_prefix: "Filtro",
    toast_not_found: "No se encontró el dispositivo Moondrop Dawn Pro",
    toast_synced: "Ajustes sincronizados con el DAC",
    toast_sync_error_prefix: "Error al sincronizar",
    toast_saved: "Configuración guardada en ~/.config/dawnpro/config.json",
    toast_save_error_prefix: "Error al guardar",

    about_comments: "Centro de control Hi-Fi para el DAC/AMP portable Moondrop Dawn Pro.\nControl de volumen hardware con preservación de bits, ganancia seleccionable, filtros digitales Cirrus Logic CS43131 e indicador LED.",
};

static EN_FILTERS: [(&str, &str); 5] = [
    ("Dynamic", "Fast attenuation with minimal group delay. Crisp punch and transient response."),
    ("Reference", "Symmetrical linear phase. Neutral, accurate reproduction true to the source."),
    ("Warm", "Gentle acoustic roll-off with minimal pre-ringing. Smooth, relaxed analog tone."),
    ("Spacious", "Phase-compensated gentle roll-off. Wide, natural and organic soundstage."),
    ("Pure NOS", "No digital oversampling. Direct analog texture and natural dynamics."),
];

static DE_FILTERS: [(&str, &str); 5] = [
    ("Dynamisch", "Schnelle Dämpfung mit minimaler Gruppenlaufzeit. Präziser Punch und Attack."),
    ("Referenz", "Symmetrische lineare Phase. Neutrale, originalgetreue Wiedergabe."),
    ("Warm", "Sanfter Abfall ohne Vor-Echo. Geschmeidiger, entspannter analoger Klang."),
    ("Räumlich", "Phasenkompensierter sanfter Abfall. Breite, natürliche und organische Bühne."),
    ("Reines NOS", "Ohne digitales Oversampling. Direkte analoge Textur und natürliche Dynamik."),
];

static ES_FILTERS: [(&str, &str); 5] = [
    ("Dinámico", "Atenuación rápida con mínimo retardo de grupo. Excelente impacto y respuesta."),
    ("Referencia", "Fase lineal simétrica. Respuesta neutral y fiel a la mezcla original."),
    ("Cálido", "Caída acústica suave sin pre-eco. Tono analógico relajado y musical."),
    ("Espacial", "Fase compensada con relajación acústica. Presentación amplia y orgánica."),
    ("NOS Puro", "Sin sobremuestreo digital. Textura y dinámica analógica directa sin filtrado."),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::device::protocol::ALL_FILTERS;

    #[test]
    fn language_parsing_defaults_to_english() {
        assert_eq!(Language::from_code("en"), Language::En);
        assert_eq!(Language::from_code("DE"), Language::De);
        assert_eq!(Language::from_code("es"), Language::Es);
        assert_eq!(Language::from_code("fr"), Language::En);
        assert_eq!(Language::from_code(""), Language::En);
    }

    #[test]
    fn all_languages_cover_all_filters() {
        for lang in Language::ALL {
            assert!(!lang.strings().volume_heading.is_empty());
            for meta in &ALL_FILTERS {
                let (tag, desc) = lang.filter_text(meta.filter);
                assert!(!tag.is_empty());
                assert!(!desc.is_empty());
            }
        }
    }
}
