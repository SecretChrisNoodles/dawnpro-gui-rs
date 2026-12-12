use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use gtk::gdk;
use gtk::glib;

use crate::config::AppConfig;
use crate::device::protocol::{DigitalFilter, Gain, LedStatus, ALL_FILTERS, MAX_VOLUME_STEP};
use crate::device::MoondropDevice;
use crate::i18n::Language;
use crate::ui::about::show_about_window;

const ICON_BYTES: &[u8] = include_bytes!("../../assets/moondrop.png");

struct AppState {
    config: AppConfig,
    device: MoondropDevice,
    lang: Language,
    connected: bool,
    is_updating: bool,
    last_unmuted_volume: u8,
    volume_timer: Option<glib::SourceId>,
}

#[derive(Clone)]
struct UiRefs {
    toast_overlay: adw::ToastOverlay,
    status_btn: gtk::Button,
    status_badge_box: gtk::Box,
    status_dot: gtk::Box,
    status_text: gtk::Label,
    refresh_btn: gtk::Button,
    save_header_btn: gtk::Button,
    about_btn: gtk::Button,
    lang_btn: gtk::MenuButton,
    lang_popover: gtk::Popover,
    lang_item_buttons: Vec<(Language, gtk::Button)>,
    hero_status_lbl: gtk::Label,
    vol_title: gtk::Label,
    vol_db_label: gtk::Label,
    vol_num_label: gtk::Label,
    slider: gtk::Scale,
    mute_btn: gtk::Button,
    mute_btn_icon: gtk::Image,
    mute_btn_lbl: gtk::Label,
    gain_title: gtk::Label,
    gain_low_btn: gtk::ToggleButton,
    gain_high_btn: gtk::ToggleButton,
    gain_desc: gtk::Label,
    led_title: gtk::Label,
    led_visual_dot: gtk::Box,
    led_on_btn: gtk::ToggleButton,
    led_temp_btn: gtk::ToggleButton,
    led_off_btn: gtk::ToggleButton,
    led_desc: gtk::Label,
    filters_title: gtk::Label,
    filter_buttons: HashMap<DigitalFilter, gtk::ToggleButton>,
    filter_text_labels: HashMap<DigitalFilter, (gtk::Label, gtk::Label)>,
    sync_btn_lbl: gtk::Label,
    save_btn_lbl: gtk::Label,
}

fn embedded_icon_image(pixel_size: i32) -> gtk::Image {
    let bytes = glib::Bytes::from_static(ICON_BYTES);
    match gdk::Texture::from_bytes(&bytes) {
        Ok(texture) => {
            let img = gtk::Image::from_paintable(Some(&texture));
            img.set_pixel_size(pixel_size);
            img
        }
        Err(_) => {
            let img = gtk::Image::from_icon_name("moondrop");
            img.set_pixel_size(pixel_size);
            img
        }
    }
}

impl UiRefs {
    fn show_toast(&self, message: &str) {
        let toast = adw::Toast::new(message);
        toast.set_timeout(2);
        self.toast_overlay.add_toast(toast);
    }

    fn apply_language(&self, lang: Language, connected: bool) {
        let s = lang.strings();

        self.status_btn.set_tooltip_text(Some(s.status_tooltip));
        self.refresh_btn.set_tooltip_text(Some(s.refresh_tooltip));
        self.save_header_btn.set_tooltip_text(Some(s.save_tooltip));
        self.about_btn.set_tooltip_text(Some(s.about_tooltip));
        self.lang_btn.set_tooltip_text(Some(s.lang_tooltip));
        self.lang_btn.set_label(lang.short_label());

        for (item_lang, btn) in &self.lang_item_buttons {
            if *item_lang == lang {
                btn.add_css_class("lang-menu-item-active");
            } else {
                btn.remove_css_class("lang-menu-item-active");
            }
        }

        self.vol_title.set_text(s.volume_heading);
        let current_vol = self.slider.value().round() as u8;
        self.update_volume_labels(current_vol, lang);

        self.gain_title.set_text(s.gain_heading);
        self.gain_low_btn.set_label(s.gain_low_btn);
        self.gain_high_btn.set_label(s.gain_high_btn);
        self.gain_desc.set_text(s.gain_desc);

        self.led_title.set_text(s.led_heading);
        self.led_on_btn.set_label(s.led_on);
        self.led_temp_btn.set_label(s.led_temp);
        self.led_off_btn.set_label(s.led_off);
        self.led_desc.set_text(s.led_desc);

        self.filters_title.set_text(s.filters_heading);
        for (&filter, (tag_lbl, desc_lbl)) in &self.filter_text_labels {
            let (tag, desc) = lang.filter_text(filter);
            tag_lbl.set_text(tag);
            desc_lbl.set_text(desc);
        }

        self.sync_btn_lbl.set_text(s.sync_btn);
        self.save_btn_lbl.set_text(s.save_btn);

        self.update_connection_ui(connected, lang);
    }

    fn update_connection_ui(&self, connected: bool, lang: Language) {
        let s = lang.strings();
        self.status_badge_box.remove_css_class("status-badge-connected");
        self.status_badge_box.remove_css_class("status-badge-disconnected");
        self.status_dot.remove_css_class("dot-connected");
        self.status_dot.remove_css_class("dot-disconnected");

        if connected {
            self.status_badge_box.add_css_class("status-badge-connected");
            self.status_dot.add_css_class("dot-connected");
            self.status_text.set_text(s.status_connected);
            self.hero_status_lbl.set_text(s.hero_connected);
        } else {
            self.status_badge_box.add_css_class("status-badge-disconnected");
            self.status_dot.add_css_class("dot-disconnected");
            self.status_text.set_text(s.status_disconnected);
            self.hero_status_lbl.set_text(s.hero_disconnected);
        }
    }

    fn update_volume_labels(&self, vol: u8, lang: Language) {
        let s = lang.strings();
        self.vol_num_label.set_text(&vol.to_string());
        let percent = ((vol as f64 / MAX_VOLUME_STEP as f64) * 100.0) as u32;
        let db_val = (vol as f64 - MAX_VOLUME_STEP as f64) * 0.5;
        let db_text = if vol > 0 {
            format!("{db_val:.1} dB")
        } else {
            s.muted_db.to_string()
        };
        self.vol_db_label.set_text(&format!("{db_text} · {percent}%"));

        if vol == 0 {
            self.mute_btn.add_css_class("mute-btn-active");
            self.mute_btn_icon.set_icon_name(Some("audio-volume-muted-symbolic"));
            self.mute_btn_lbl.set_text(s.unmute_btn);
        } else {
            self.mute_btn.remove_css_class("mute-btn-active");
            self.mute_btn_icon.set_icon_name(Some("audio-volume-high-symbolic"));
            self.mute_btn_lbl.set_text(s.mute_btn);
        }
    }

    fn update_led_visual(&self, status: LedStatus) {
        self.led_visual_dot.remove_css_class("led-visual-glow-on");
        self.led_visual_dot.remove_css_class("led-visual-glow-temp");
        self.led_visual_dot.remove_css_class("led-visual-glow-off");

        match status {
            LedStatus::On => self.led_visual_dot.add_css_class("led-visual-glow-on"),
            LedStatus::TemporarilyOff => self.led_visual_dot.add_css_class("led-visual-glow-temp"),
            LedStatus::Off => self.led_visual_dot.add_css_class("led-visual-glow-off"),
        }
    }

    fn adjust_volume(&self, delta: i32) {
        let current = self.slider.value().round() as i32;
        let next = (current + delta).clamp(0, MAX_VOLUME_STEP as i32);
        self.slider.set_value(next as f64);
    }

    fn set_volume_target(&self, target: u8) {
        self.slider.set_value(target.min(MAX_VOLUME_STEP) as f64);
    }

    fn toggle_mute(&self, state: &Rc<RefCell<AppState>>) {
        let lang = state.borrow().lang;
        let s = lang.strings();
        let current = self.slider.value().round() as u8;
        if current > 0 {
            state.borrow_mut().last_unmuted_volume = current;
            self.slider.set_value(0.0);
            self.show_toast(s.toast_muted);
        } else {
            let last = state.borrow().last_unmuted_volume;
            let restore = if last > 0 { last } else { 30 };
            self.slider.set_value(restore as f64);
            self.show_toast(&format!("{}: {restore}", s.toast_resumed_prefix));
        }
    }

    fn sync_from_device(&self, state: &Rc<RefCell<AppState>>, manual: bool) {
        let lang = state.borrow().lang;
        let s = lang.strings();

        let read_result = {
            let mut st = state.borrow_mut();
            if !st.device.is_connected() && !st.device.connect() {
                None
            } else {
                Some(st.device.read_full_state())
            }
        };

        let Some(result) = read_result else {
            state.borrow_mut().connected = false;
            self.update_connection_ui(false, lang);
            if manual {
                self.show_toast(s.toast_not_found);
            }
            return;
        };

        state.borrow_mut().is_updating = true;
        match result {
            Ok(dev_state) => {
                state.borrow_mut().connected = true;
                self.update_connection_ui(true, lang);

                self.slider.set_value(dev_state.volume as f64);
                self.update_volume_labels(dev_state.volume, lang);

                match dev_state.gain {
                    Gain::High => self.gain_high_btn.set_active(true),
                    Gain::Low => self.gain_low_btn.set_active(true),
                }

                self.update_led_visual(dev_state.led);
                match dev_state.led {
                    LedStatus::On => self.led_on_btn.set_active(true),
                    LedStatus::TemporarilyOff => self.led_temp_btn.set_active(true),
                    LedStatus::Off => self.led_off_btn.set_active(true),
                }

                if let Some(btn) = self.filter_buttons.get(&dev_state.filter) {
                    btn.set_active(true);
                }

                if manual {
                    self.show_toast(s.toast_synced);
                }
            }
            Err(err) => {
                log::error!("Error syncing with device: {err}");
                {
                    let mut st = state.borrow_mut();
                    st.device.disconnect();
                    st.connected = false;
                }
                self.update_connection_ui(false, lang);
                if manual {
                    self.show_toast(&format!("{}: {err}", s.toast_sync_error_prefix));
                }
            }
        }
        state.borrow_mut().is_updating = false;
    }

    fn save_settings(&self, state: &Rc<RefCell<AppState>>) {
        let lang = state.borrow().lang;
        let s = lang.strings();

        let vol = self.slider.value().round() as u8;
        let gain = if self.gain_high_btn.is_active() {
            Gain::High
        } else {
            Gain::Low
        };
        let led = if self.led_on_btn.is_active() {
            LedStatus::On
        } else if self.led_temp_btn.is_active() {
            LedStatus::TemporarilyOff
        } else {
            LedStatus::Off
        };
        let filter_name = self
            .filter_buttons
            .iter()
            .find(|(_, btn)| btn.is_active())
            .map(|(f, _)| f.metadata().name.to_string())
            .unwrap_or_else(|| "Fast Roll-Off Low Latency".to_string());

        let path = AppConfig::user_config_path();
        let save_res = {
            let mut st = state.borrow_mut();
            st.config.default_settings.default_volume = vol;
            st.config.default_settings.default_gain = gain.as_str().to_string();
            st.config.default_settings.default_led_status = led.as_str().to_string();
            st.config.default_settings.default_filter = filter_name;
            st.config.default_settings.language = lang.code().to_string();
            st.config.save_to_file(&path)
        };

        match save_res {
            Ok(()) => {
                log::info!("Saved configuration to {}", path.display());
                self.show_toast(s.toast_saved);
            }
            Err(err) => {
                log::error!("Failed to save settings: {err}");
                self.show_toast(&format!("{}: {err}", s.toast_save_error_prefix));
            }
        }
    }
}

pub fn build_window(app: &adw::Application, config: AppConfig) -> adw::ApplicationWindow {
    let initial_lang = Language::from_code(&config.default_settings.language);
    let default_volume = config.default_settings.default_volume.min(MAX_VOLUME_STEP);
    let device = MoondropDevice::new(config.clone(), true);
    let initial_connected = device.is_connected();

    let state = Rc::new(RefCell::new(AppState {
        config,
        device,
        lang: initial_lang,
        connected: initial_connected,
        is_updating: false,
        last_unmuted_volume: 30,
        volume_timer: None,
    }));

    let s = initial_lang.strings();

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Moondrop Dawn Pro Control")
        .default_width(520)
        .default_height(780)
        .icon_name("moondrop")
        .build();
    window.set_size_request(400, 500);

    let toast_overlay = adw::ToastOverlay::new();
    window.set_content(Some(&toast_overlay));

    let root_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
    toast_overlay.set_child(Some(&root_box));

    // -------------------------------------------------------------------------
    // Header Bar
    // -------------------------------------------------------------------------
    let header = adw::HeaderBar::new();

    let title_box = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    title_box.set_halign(gtk::Align::Center);
    title_box.append(&embedded_icon_image(20));

    let title_lbl = gtk::Label::new(Some("Dawn Pro"));
    title_lbl.add_css_class("window-title");
    title_box.append(&title_lbl);
    header.set_title_widget(Some(&title_box));

    let status_btn = gtk::Button::new();
    status_btn.add_css_class("flat");
    status_btn.set_tooltip_text(Some(s.status_tooltip));
    let status_badge_box = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let status_dot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    let status_text = gtk::Label::new(Some(s.status_searching));
    status_badge_box.append(&status_dot);
    status_badge_box.append(&status_text);
    status_btn.set_child(Some(&status_badge_box));
    header.pack_start(&status_btn);

    // Language selector popover button
    let lang_popover = gtk::Popover::new();
    let lang_menu_box = gtk::Box::new(gtk::Orientation::Vertical, 4);
    lang_menu_box.set_margin_top(6);
    lang_menu_box.set_margin_bottom(6);
    lang_menu_box.set_margin_start(6);
    lang_menu_box.set_margin_end(6);

    let mut lang_item_buttons = Vec::with_capacity(Language::ALL.len());
    for lang_opt in Language::ALL {
        let item_btn = gtk::Button::with_label(lang_opt.display_name());
        item_btn.add_css_class("lang-menu-item");
        lang_menu_box.append(&item_btn);
        lang_item_buttons.push((lang_opt, item_btn));
    }
    lang_popover.set_child(Some(&lang_menu_box));

    let lang_btn = gtk::MenuButton::builder()
        .label(initial_lang.short_label())
        .popover(&lang_popover)
        .tooltip_text(s.lang_tooltip)
        .build();
    lang_btn.add_css_class("lang-btn");
    header.pack_end(&lang_btn);

    let about_btn = gtk::Button::from_icon_name("help-about-symbolic");
    about_btn.set_tooltip_text(Some(s.about_tooltip));
    header.pack_end(&about_btn);

    let save_header_btn = gtk::Button::from_icon_name("document-save-symbolic");
    save_header_btn.set_tooltip_text(Some(s.save_tooltip));
    header.pack_end(&save_header_btn);

    let refresh_btn = gtk::Button::from_icon_name("view-refresh-symbolic");
    refresh_btn.set_tooltip_text(Some(s.refresh_tooltip));
    header.pack_end(&refresh_btn);

    root_box.append(&header);

    // -------------------------------------------------------------------------
    // Scrolled Content
    // -------------------------------------------------------------------------
    let scrolled = gtk::ScrolledWindow::builder()
        .vexpand(true)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .build();
    root_box.append(&scrolled);

    let content_box = gtk::Box::new(gtk::Orientation::Vertical, 14);
    content_box.set_margin_top(16);
    content_box.set_margin_bottom(22);
    content_box.set_margin_start(18);
    content_box.set_margin_end(18);
    scrolled.set_child(Some(&content_box));

    // -------------------------------------------------------------------------
    // Hero Device Card
    // -------------------------------------------------------------------------
    let hero_card = gtk::Box::new(gtk::Orientation::Horizontal, 14);
    hero_card.add_css_class("hero-card");

    let hero_icon = embedded_icon_image(40);
    hero_icon.set_valign(gtk::Align::Center);
    hero_card.append(&hero_icon);

    let hero_info = gtk::Box::new(gtk::Orientation::Vertical, 3);
    hero_info.set_hexpand(true);
    hero_info.set_valign(gtk::Align::Center);

    let hero_top = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let brand = gtk::Label::new(Some("Moondrop Dawn Pro"));
    brand.add_css_class("brand-title");
    brand.set_xalign(0.0);
    hero_top.append(&brand);

    let hero_spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    hero_spacer.set_hexpand(true);
    hero_top.append(&hero_spacer);

    let specs_chip = gtk::Label::new(Some("CS43131 ×2"));
    specs_chip.add_css_class("chip-specs");
    hero_top.append(&specs_chip);
    hero_info.append(&hero_top);

    let hero_status_lbl = gtk::Label::new(Some(s.hero_connected));
    hero_status_lbl.set_xalign(0.0);
    hero_status_lbl.add_css_class("hero-specs");
    hero_status_lbl.set_wrap(true);
    hero_info.append(&hero_status_lbl);
    hero_card.append(&hero_info);
    content_box.append(&hero_card);

    // -------------------------------------------------------------------------
    // Card 1: Hardware Volume Control
    // -------------------------------------------------------------------------
    let vol_card = gtk::Box::new(gtk::Orientation::Vertical, 14);
    vol_card.add_css_class("apple-card");

    let vol_head = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let vol_title = gtk::Label::new(Some(s.volume_heading));
    vol_title.add_css_class("section-header");
    vol_head.append(&vol_title);

    let vol_spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    vol_spacer.set_hexpand(true);
    vol_head.append(&vol_spacer);

    let vol_db_label = gtk::Label::new(Some("0.0 dB"));
    vol_db_label.add_css_class("vol-db");
    vol_head.append(&vol_db_label);
    vol_card.append(&vol_head);

    let display_box = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    display_box.set_halign(gtk::Align::Center);
    let vol_num_label = gtk::Label::new(Some(&default_volume.to_string()));
    vol_num_label.add_css_class("vol-number");
    display_box.append(&vol_num_label);
    let max_label = gtk::Label::new(Some("/ 60"));
    max_label.add_css_class("vol-max");
    max_label.set_valign(gtk::Align::End);
    display_box.append(&max_label);
    vol_card.append(&display_box);

    let slider = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, MAX_VOLUME_STEP as f64, 1.0);
    slider.add_css_class("vol-slider");
    slider.set_draw_value(false);
    slider.set_value(default_volume as f64);
    vol_card.append(&slider);

    let ctrl_box = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    ctrl_box.set_halign(gtk::Align::Center);

    let btn_m5 = gtk::Button::with_label("-5");
    btn_m5.add_css_class("step-btn");
    ctrl_box.append(&btn_m5);

    let btn_m1 = gtk::Button::with_label("-1");
    btn_m1.add_css_class("step-btn");
    ctrl_box.append(&btn_m1);

    let mute_btn = gtk::Button::new();
    mute_btn.add_css_class("step-btn");
    let mute_btn_box = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let mute_btn_icon = gtk::Image::from_icon_name("audio-volume-high-symbolic");
    let mute_btn_lbl = gtk::Label::new(Some(s.mute_btn));
    mute_btn_box.append(&mute_btn_icon);
    mute_btn_box.append(&mute_btn_lbl);
    mute_btn.set_child(Some(&mute_btn_box));
    ctrl_box.append(&mute_btn);

    let btn_p1 = gtk::Button::with_label("+1");
    btn_p1.add_css_class("step-btn");
    ctrl_box.append(&btn_p1);

    let btn_p5 = gtk::Button::with_label("+5");
    btn_p5.add_css_class("step-btn");
    ctrl_box.append(&btn_p5);
    vol_card.append(&ctrl_box);

    let presets_box = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    presets_box.set_halign(gtk::Align::Center);
    let preset_specs = [("25%", 15u8), ("50%", 30u8), ("75%", 45u8), ("100%", 60u8)];
    let mut preset_buttons = Vec::with_capacity(preset_specs.len());
    for (label_text, target_vol) in preset_specs {
        let p_btn = gtk::Button::with_label(label_text);
        p_btn.add_css_class("preset-btn");
        presets_box.append(&p_btn);
        preset_buttons.push((p_btn, target_vol));
    }
    vol_card.append(&presets_box);
    content_box.append(&vol_card);

    // -------------------------------------------------------------------------
    // Card 2: Output Gain Selector
    // -------------------------------------------------------------------------
    let gain_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
    gain_card.add_css_class("apple-card");

    let gain_head = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let gain_title = gtk::Label::new(Some(s.gain_heading));
    gain_title.add_css_class("section-header");
    gain_head.append(&gain_title);
    gain_card.append(&gain_head);

    let gain_seg = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    gain_seg.add_css_class("segmented-box");
    gain_seg.set_homogeneous(true);

    let gain_low_btn = gtk::ToggleButton::with_label(s.gain_low_btn);
    gain_low_btn.add_css_class("segment-btn");
    gain_seg.append(&gain_low_btn);

    let gain_high_btn = gtk::ToggleButton::with_label(s.gain_high_btn);
    gain_high_btn.add_css_class("segment-btn");
    gain_high_btn.set_group(Some(&gain_low_btn));
    gain_seg.append(&gain_high_btn);
    gain_card.append(&gain_seg);

    let gain_desc = gtk::Label::new(Some(s.gain_desc));
    gain_desc.set_wrap(true);
    gain_desc.set_xalign(0.0);
    gain_desc.add_css_class("apple-caption");
    gain_card.append(&gain_desc);
    content_box.append(&gain_card);

    // -------------------------------------------------------------------------
    // Card 3: LED Status Selector
    // -------------------------------------------------------------------------
    let led_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
    led_card.add_css_class("apple-card");

    let led_head = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let led_visual_dot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    led_visual_dot.add_css_class("led-visual-glow-on");
    led_visual_dot.set_valign(gtk::Align::Center);
    led_head.append(&led_visual_dot);
    let led_title = gtk::Label::new(Some(s.led_heading));
    led_title.add_css_class("section-header");
    led_head.append(&led_title);
    led_card.append(&led_head);

    let led_seg = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    led_seg.add_css_class("segmented-box");
    led_seg.set_homogeneous(true);

    let led_on_btn = gtk::ToggleButton::with_label(s.led_on);
    led_on_btn.add_css_class("segment-btn");
    led_seg.append(&led_on_btn);

    let led_temp_btn = gtk::ToggleButton::with_label(s.led_temp);
    led_temp_btn.add_css_class("segment-btn");
    led_temp_btn.set_group(Some(&led_on_btn));
    led_seg.append(&led_temp_btn);

    let led_off_btn = gtk::ToggleButton::with_label(s.led_off);
    led_off_btn.add_css_class("segment-btn");
    led_off_btn.set_group(Some(&led_on_btn));
    led_seg.append(&led_off_btn);
    led_card.append(&led_seg);

    let led_desc = gtk::Label::new(Some(s.led_desc));
    led_desc.set_wrap(true);
    led_desc.set_xalign(0.0);
    led_desc.add_css_class("apple-caption");
    led_card.append(&led_desc);
    content_box.append(&led_card);

    // -------------------------------------------------------------------------
    // Card 4: Digital Filters Selector (macOS Inset Grouped List)
    // -------------------------------------------------------------------------
    let filters_section = gtk::Box::new(gtk::Orientation::Vertical, 6);
    let filters_title = gtk::Label::new(Some(s.filters_heading));
    filters_title.add_css_class("section-header");
    filters_title.set_xalign(0.0);
    filters_section.append(&filters_title);

    let filters_card = gtk::Box::new(gtk::Orientation::Vertical, 2);
    filters_card.add_css_class("filter-list");

    let mut filter_buttons: HashMap<DigitalFilter, gtk::ToggleButton> = HashMap::new();
    let mut filter_text_labels: HashMap<DigitalFilter, (gtk::Label, gtk::Label)> = HashMap::new();
    let mut first_filter_btn: Option<gtk::ToggleButton> = None;

    for meta in &ALL_FILTERS {
        let btn = gtk::ToggleButton::new();
        btn.add_css_class("filter-card");
        if let Some(ref first) = first_filter_btn {
            btn.set_group(Some(first));
        } else {
            first_filter_btn = Some(btn.clone());
        }

        let (tag_str, desc_str) = initial_lang.filter_text(meta.filter);

        let row_box = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let icon_badge = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        icon_badge.add_css_class("filter-icon-badge");
        icon_badge.set_halign(gtk::Align::Center);
        icon_badge.set_valign(gtk::Align::Center);
        let sym_icon = gtk::Image::from_icon_name(meta.icon);
        sym_icon.set_pixel_size(16);
        sym_icon.set_hexpand(true);
        sym_icon.set_halign(gtk::Align::Center);
        sym_icon.set_valign(gtk::Align::Center);
        icon_badge.append(&sym_icon);
        row_box.append(&icon_badge);

        let info_box = gtk::Box::new(gtk::Orientation::Vertical, 2);
        info_box.set_hexpand(true);

        let top_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let name_lbl = gtk::Label::new(Some(meta.name));
        name_lbl.add_css_class("filter-name");
        name_lbl.set_xalign(0.0);
        top_row.append(&name_lbl);

        let tag_spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        tag_spacer.set_hexpand(true);
        top_row.append(&tag_spacer);

        let tag_lbl = gtk::Label::new(Some(tag_str));
        tag_lbl.add_css_class("filter-tag");
        top_row.append(&tag_lbl);
        info_box.append(&top_row);

        let desc_lbl = gtk::Label::new(Some(desc_str));
        desc_lbl.add_css_class("filter-desc");
        desc_lbl.set_xalign(0.0);
        desc_lbl.set_wrap(true);
        info_box.append(&desc_lbl);

        row_box.append(&info_box);
        btn.set_child(Some(&row_box));
        filters_card.append(&btn);
        filter_buttons.insert(meta.filter, btn);
        filter_text_labels.insert(meta.filter, (tag_lbl, desc_lbl));
    }
    filters_section.append(&filters_card);
    content_box.append(&filters_section);

    // -------------------------------------------------------------------------
    // Card 5: Action Buttons
    // -------------------------------------------------------------------------
    let action_box = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    action_box.set_homogeneous(true);

    let sync_btn = gtk::Button::new();
    sync_btn.add_css_class("action-secondary");
    let sbox = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    sbox.set_halign(gtk::Align::Center);
    sbox.append(&gtk::Image::from_icon_name("view-refresh-symbolic"));
    let sync_btn_lbl = gtk::Label::new(Some(s.sync_btn));
    sbox.append(&sync_btn_lbl);
    sync_btn.set_child(Some(&sbox));
    action_box.append(&sync_btn);

    let save_btn = gtk::Button::new();
    save_btn.add_css_class("action-primary");
    let pbox = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    pbox.set_halign(gtk::Align::Center);
    pbox.append(&gtk::Image::from_icon_name("document-save-symbolic"));
    let save_btn_lbl = gtk::Label::new(Some(s.save_btn));
    pbox.append(&save_btn_lbl);
    save_btn.set_child(Some(&pbox));
    action_box.append(&save_btn);
    content_box.append(&action_box);

    // -------------------------------------------------------------------------
    // Collect UI Refs & Wire Signals
    // -------------------------------------------------------------------------
    let ui = UiRefs {
        toast_overlay,
        status_btn: status_btn.clone(),
        status_badge_box,
        status_dot,
        status_text,
        refresh_btn: refresh_btn.clone(),
        save_header_btn: save_header_btn.clone(),
        about_btn: about_btn.clone(),
        lang_btn,
        lang_popover,
        lang_item_buttons: lang_item_buttons.clone(),
        hero_status_lbl,
        vol_title,
        vol_db_label,
        vol_num_label,
        slider,
        mute_btn,
        mute_btn_icon,
        mute_btn_lbl,
        gain_title,
        gain_low_btn,
        gain_high_btn,
        gain_desc,
        led_title,
        led_visual_dot,
        led_on_btn,
        led_temp_btn,
        led_off_btn,
        led_desc,
        filters_title,
        filter_buttons,
        filter_text_labels,
        sync_btn_lbl,
        save_btn_lbl,
    };

    ui.apply_language(initial_lang, initial_connected);

    // Language switcher items
    for (lang_opt, item_btn) in lang_item_buttons {
        let ui = ui.clone();
        let state = state.clone();
        item_btn.connect_clicked(move |_| {
            let connected = {
                let mut st = state.borrow_mut();
                st.lang = lang_opt;
                st.config.default_settings.language = lang_opt.code().to_string();
                let path = AppConfig::user_config_path();
                if let Err(err) = st.config.save_to_file(&path) {
                    log::warn!("Failed to persist language preference: {err}");
                }
                st.connected
            };
            ui.apply_language(lang_opt, connected);
            ui.lang_popover.popdown();
        });
    }

    // Header & Action buttons
    {
        let ui = ui.clone();
        let state = state.clone();
        status_btn.connect_clicked(move |_| ui.sync_from_device(&state, true));
    }
    {
        let ui = ui.clone();
        let state = state.clone();
        refresh_btn.connect_clicked(move |_| ui.sync_from_device(&state, true));
    }
    {
        let ui = ui.clone();
        let state = state.clone();
        sync_btn.connect_clicked(move |_| ui.sync_from_device(&state, true));
    }
    {
        let ui = ui.clone();
        let state = state.clone();
        save_header_btn.connect_clicked(move |_| ui.save_settings(&state));
    }
    {
        let ui = ui.clone();
        let state = state.clone();
        save_btn.connect_clicked(move |_| ui.save_settings(&state));
    }
    {
        let win = window.clone();
        let state = state.clone();
        about_btn.connect_clicked(move |_| {
            let lang = state.borrow().lang;
            show_about_window(&win, lang);
        });
    }

    // Volume slider with 40ms debounce
    {
        let ui_outer = ui.clone();
        let state_outer = state.clone();
        ui.slider.connect_value_changed(move |scale| {
            let vol = scale.value().round() as u8;
            let lang = state_outer.borrow().lang;
            ui_outer.update_volume_labels(vol, lang);
            if vol > 0 {
                state_outer.borrow_mut().last_unmuted_volume = vol;
            }
            if state_outer.borrow().is_updating {
                return;
            }

            if let Some(prev_id) = state_outer.borrow_mut().volume_timer.take() {
                prev_id.remove();
            }

            let ui_inner = ui_outer.clone();
            let state_inner = state_outer.clone();
            let timer_id = glib::timeout_add_local_once(Duration::from_millis(40), move || {
                state_inner.borrow_mut().volume_timer = None;
                let (res, lang) = {
                    let mut st = state_inner.borrow_mut();
                    let lang = st.lang;
                    let r = if st.device.is_connected() {
                        Some(st.device.set_volume(vol))
                    } else {
                        None
                    };
                    if matches!(r, Some(Err(_))) {
                        st.connected = false;
                    }
                    (r, lang)
                };
                if let Some(Err(_)) = res {
                    ui_inner.update_connection_ui(false, lang);
                }
            });
            state_outer.borrow_mut().volume_timer = Some(timer_id);
        });
    }

    // Volume step & preset buttons
    for (btn, delta) in [(btn_m5, -5), (btn_m1, -1), (btn_p1, 1), (btn_p5, 5)] {
        let ui = ui.clone();
        btn.connect_clicked(move |_| ui.adjust_volume(delta));
    }
    {
        let ui = ui.clone();
        let state = state.clone();
        ui.mute_btn.clone().connect_clicked(move |_| ui.toggle_mute(&state));
    }
    for (p_btn, target) in preset_buttons {
        let ui = ui.clone();
        p_btn.connect_clicked(move |_| ui.set_volume_target(target));
    }

    // Gain toggles
    for (btn, gain) in [
        (ui.gain_low_btn.clone(), Gain::Low),
        (ui.gain_high_btn.clone(), Gain::High),
    ] {
        let ui = ui.clone();
        let state = state.clone();
        btn.connect_toggled(move |b| {
            if !b.is_active() || state.borrow().is_updating {
                return;
            }
            let (res, lang) = {
                let mut st = state.borrow_mut();
                let lang = st.lang;
                let r = if st.device.is_connected() {
                    Some(st.device.set_gain(gain))
                } else {
                    None
                };
                if matches!(r, Some(Err(_))) {
                    st.connected = false;
                }
                (r, lang)
            };
            match res {
                Some(Ok(())) => ui.show_toast(&format!(
                    "{} {}",
                    lang.strings().toast_gain_prefix,
                    lang.gain_label(gain)
                )),
                Some(Err(_)) => ui.update_connection_ui(false, lang),
                None => {}
            }
        });
    }

    // LED toggles
    for (btn, status) in [
        (ui.led_on_btn.clone(), LedStatus::On),
        (ui.led_temp_btn.clone(), LedStatus::TemporarilyOff),
        (ui.led_off_btn.clone(), LedStatus::Off),
    ] {
        let ui = ui.clone();
        let state = state.clone();
        btn.connect_toggled(move |b| {
            if !b.is_active() {
                return;
            }
            ui.update_led_visual(status);
            if state.borrow().is_updating {
                return;
            }
            let (res, lang) = {
                let mut st = state.borrow_mut();
                let lang = st.lang;
                let r = if st.device.is_connected() {
                    Some(st.device.set_led_status(status))
                } else {
                    None
                };
                if matches!(r, Some(Err(_))) {
                    st.connected = false;
                }
                (r, lang)
            };
            match res {
                Some(Ok(())) => ui.show_toast(&format!(
                    "{}: {}",
                    lang.strings().toast_led_prefix,
                    lang.led_label(status)
                )),
                Some(Err(_)) => ui.update_connection_ui(false, lang),
                None => {}
            }
        });
    }

    // Digital Filter toggles
    for (&filter, btn) in &ui.filter_buttons {
        let ui = ui.clone();
        let state = state.clone();
        btn.connect_toggled(move |b| {
            if !b.is_active() || state.borrow().is_updating {
                return;
            }
            let (res, lang) = {
                let mut st = state.borrow_mut();
                let lang = st.lang;
                let r = if st.device.is_connected() {
                    Some(st.device.set_filter(filter))
                } else {
                    None
                };
                if matches!(r, Some(Err(_))) {
                    st.connected = false;
                }
                (r, lang)
            };
            match res {
                Some(Ok(())) => {
                    let meta = filter.metadata();
                    let (tag, _) = lang.filter_text(filter);
                    ui.show_toast(&format!(
                        "{}: {} ({tag})",
                        lang.strings().toast_filter_prefix,
                        meta.name
                    ));
                }
                Some(Err(_)) => ui.update_connection_ui(false, lang),
                None => {}
            }
        });
    }

    // Keyboard shortcuts
    let key_controller = gtk::EventControllerKey::new();
    {
        let ui = ui.clone();
        let state = state.clone();
        key_controller.connect_key_pressed(move |_, keyval, _, mods| {
            let ctrl = mods.contains(gdk::ModifierType::CONTROL_MASK);
            if ctrl && matches!(keyval, gdk::Key::s | gdk::Key::S) {
                ui.save_settings(&state);
                return glib::Propagation::Stop;
            }
            if ctrl && matches!(keyval, gdk::Key::r | gdk::Key::R) {
                ui.sync_from_device(&state, true);
                return glib::Propagation::Stop;
            }
            if matches!(keyval, gdk::Key::m | gdk::Key::M | gdk::Key::space) {
                ui.toggle_mute(&state);
                return glib::Propagation::Stop;
            }
            if matches!(
                keyval,
                gdk::Key::plus | gdk::Key::equal | gdk::Key::Right | gdk::Key::Up
            ) {
                ui.adjust_volume(1);
                return glib::Propagation::Stop;
            }
            if matches!(keyval, gdk::Key::minus | gdk::Key::Left | gdk::Key::Down) {
                ui.adjust_volume(-1);
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
    }
    window.add_controller(key_controller);

    // Initial hardware sync on idle
    {
        let ui = ui.clone();
        let state = state.clone();
        glib::idle_add_local_once(move || {
            ui.sync_from_device(&state, false);
        });
    }

    window
}
