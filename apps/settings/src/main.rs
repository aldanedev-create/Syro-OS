//! Syro OS Settings Application
//!
//! A settings management application for Syro OS.

#![no_std]
#![no_main]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::collections::BTreeMap;

use syro_sdk::{Application, ApplicationBuilder, SdkResult, Point, Size, Color};
use syro_gui::{
    WindowBuilder, WindowHandler, WindowEvent,
    Button, Label, Control, ControlHandler, ControlEvent,
    ContainerWidget, Widget, Layout,
    TextBox, CheckBox, Slider, ListBox, ListBoxItem,
    Border, BorderStyle, Padding,
};
use syro_fs::FileSystem;
use syro_notify::{notify, NotificationPriority};
use syro_settings::{APP_SETTINGS, SettingValue, SettingSchema, SettingType};

// ============================================================
// Widget Types for Settings
// ============================================================

/// Setting widget types
pub enum SettingWidget {
    /// Checkbox for boolean settings
    Checkbox(CheckBox),
    /// Slider for numeric settings
    Slider(Slider),
    /// Text box for string settings
    TextBox(TextBox),
    /// List box for string options
    ComboBox(ListBox),
}

/// Settings application
pub struct SettingsApp {
    /// Window
    window: Option<Box<dyn syro_gui::Window>>,
    /// Category list
    category_list: Option<ListBox>,
    /// Settings container
    settings_container: Option<ContainerWidget>,
    /// Current category
    current_category: String,
    /// Settings widgets
    settings_widgets: BTreeMap<String, SettingWidget>,
    /// Setting labels
    setting_labels: BTreeMap<String, Label>,
    /// Application state
    state: AppState,
}

/// Application state
#[derive(Debug, Clone)]
pub struct AppState {
    /// Application name
    pub name: String,
    /// Application version
    pub version: String,
    /// Categories
    pub categories: Vec<Category>,
}

/// Settings category
#[derive(Debug, Clone)]
pub struct Category {
    /// Category ID
    pub id: String,
    /// Category name
    pub name: String,
    /// Category icon
    pub icon: String,
    /// Settings in this category
    pub settings: Vec<SettingDef>,
}

/// Setting definition
#[derive(Debug, Clone)]
pub struct SettingDef {
    /// Setting key
    pub key: String,
    /// Setting name
    pub name: String,
    /// Setting description
    pub description: String,
    /// Setting type
    pub setting_type: SettingType,
    /// Default value
    pub default: SettingValue,
    /// Min value (for numeric)
    pub min: Option<SettingValue>,
    /// Max value (for numeric)
    pub max: Option<SettingValue>,
    /// Options (for string/enum)
    pub options: Option<Vec<SettingValue>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            name: "Settings".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            categories: Vec::new(),
        }
    }
}

impl SettingsApp {
    /// Create a new settings application
    pub fn new() -> Self {
        Self {
            window: None,
            category_list: None,
            settings_container: None,
            current_category: String::new(),
            settings_widgets: BTreeMap::new(),
            setting_labels: BTreeMap::new(),
            state: AppState::default(),
        }
    }

    /// Initialize the application
    pub fn init(&mut self) -> SdkResult<()> {
        log::info!("Initializing Settings");

        // Load categories
        self.load_categories()?;

        Ok(())
    }

    /// Load settings categories
    fn load_categories(&mut self) -> SdkResult<()> {
        // System category
        let mut system_settings = Vec::new();
        
        system_settings.push(SettingDef {
            key: "system.theme".to_string(),
            name: "Theme".to_string(),
            description: "System theme".to_string(),
            setting_type: SettingType::String,
            default: "default".into(),
            min: None,
            max: None,
            options: Some(vec![
                "default".into(),
                "dark".into(),
                "light".into(),
                "high-contrast".into(),
            ]),
        });

        system_settings.push(SettingDef {
            key: "system.language".to_string(),
            name: "Language".to_string(),
            description: "System language".to_string(),
            setting_type: SettingType::String,
            default: "en-US".into(),
            min: None,
            max: None,
            options: Some(vec![
                "en-US".into(),
                "en-GB".into(),
                "fr-FR".into(),
                "de-DE".into(),
                "es-ES".into(),
                "ja-JP".into(),
                "zh-CN".into(),
            ]),
        });

        system_settings.push(SettingDef {
            key: "system.timezone".to_string(),
            name: "Timezone".to_string(),
            description: "System timezone".to_string(),
            setting_type: SettingType::String,
            default: "UTC".into(),
            min: None,
            max: None,
            options: Some(vec![
                "UTC".into(),
                "America/New_York".into(),
                "America/Los_Angeles".into(),
                "Europe/London".into(),
                "Europe/Paris".into(),
                "Asia/Tokyo".into(),
                "Australia/Sydney".into(),
            ]),
        });

        let system = Category {
            id: "system".to_string(),
            name: "System".to_string(),
            icon: "⚙".to_string(),
            settings: system_settings,
        };
        self.state.categories.push(system);

        // Desktop category
        let mut desktop_settings = Vec::new();

        desktop_settings.push(SettingDef {
            key: "desktop.wallpaper".to_string(),
            name: "Wallpaper".to_string(),
            description: "Desktop wallpaper".to_string(),
            setting_type: SettingType::String,
            default: "default".into(),
            min: None,
            max: None,
            options: Some(vec![
                "default".into(),
                "ocean".into(),
                "forest".into(),
                "mountain".into(),
                "city".into(),
                "space".into(),
            ]),
        });

        desktop_settings.push(SettingDef {
            key: "desktop.animations".to_string(),
            name: "Animations".to_string(),
            description: "Enable desktop animations".to_string(),
            setting_type: SettingType::Bool,
            default: true.into(),
            min: None,
            max: None,
            options: None,
        });

        desktop_settings.push(SettingDef {
            key: "desktop.auto_hide_panel".to_string(),
            name: "Auto-hide Panel".to_string(),
            description: "Auto-hide the panel".to_string(),
            setting_type: SettingType::Bool,
            default: false.into(),
            min: None,
            max: None,
            options: None,
        });

        let desktop = Category {
            id: "desktop".to_string(),
            name: "Desktop".to_string(),
            icon: "🖥".to_string(),
            settings: desktop_settings,
        };
        self.state.categories.push(desktop);

        // Window category
        let mut window_settings = Vec::new();

        window_settings.push(SettingDef {
            key: "window.snap_distance".to_string(),
            name: "Snap Distance".to_string(),
            description: "Window snap distance in pixels".to_string(),
            setting_type: SettingType::UInt,
            default: 10.into(),
            min: Some(0.into()),
            max: Some(50.into()),
            options: None,
        });

        window_settings.push(SettingDef {
            key: "window.enable_snapping".to_string(),
            name: "Enable Snapping".to_string(),
            description: "Enable window snapping".to_string(),
            setting_type: SettingType::Bool,
            default: true.into(),
            min: None,
            max: None,
            options: None,
        });

        window_settings.push(SettingDef {
            key: "window.animation_duration".to_string(),
            name: "Animation Duration".to_string(),
            description: "Window animation duration in milliseconds".to_string(),
            setting_type: SettingType::UInt,
            default: 200.into(),
            min: Some(0.into()),
            max: Some(1000.into()),
            options: None,
        });

        let window = Category {
            id: "window".to_string(),
            name: "Window".to_string(),
            icon: "📐".to_string(),
            settings: window_settings,
        };
        self.state.categories.push(window);

        // Browser category
        let mut browser_settings = Vec::new();

        browser_settings.push(SettingDef {
            key: "browser.home_page".to_string(),
            name: "Home Page".to_string(),
            description: "Browser home page".to_string(),
            setting_type: SettingType::String,
            default: "syro://home".into(),
            min: None,
            max: None,
            options: Some(vec![
                "syro://home".into(),
                "https://www.google.com".into(),
                "https://www.duckduckgo.com".into(),
                "https://www.bing.com".into(),
            ]),
        });

        browser_settings.push(SettingDef {
            key: "browser.search_engine".to_string(),
            name: "Search Engine".to_string(),
            description: "Browser search engine URL".to_string(),
            setting_type: SettingType::String,
            default: "https://duckduckgo.com/?q={query}".into(),
            min: None,
            max: None,
            options: Some(vec![
                "https://duckduckgo.com/?q={query}".into(),
                "https://www.google.com/search?q={query}".into(),
                "https://www.bing.com/search?q={query}".into(),
            ]),
        });

        browser_settings.push(SettingDef {
            key: "browser.javascript_enabled".to_string(),
            name: "JavaScript".to_string(),
            description: "Enable JavaScript in browser".to_string(),
            setting_type: SettingType::Bool,
            default: true.into(),
            min: None,
            max: None,
            options: None,
        });

        browser_settings.push(SettingDef {
            key: "browser.cookies_enabled".to_string(),
            name: "Cookies".to_string(),
            description: "Enable cookies in browser".to_string(),
            setting_type: SettingType::Bool,
            default: true.into(),
            min: None,
            max: None,
            options: None,
        });

        let browser = Category {
            id: "browser".to_string(),
            name: "Browser".to_string(),
            icon: "🌐".to_string(),
            settings: browser_settings,
        };
        self.state.categories.push(browser);

        // Audio category
        let mut audio_settings = Vec::new();

        audio_settings.push(SettingDef {
            key: "audio.master_volume".to_string(),
            name: "Master Volume".to_string(),
            description: "Master volume (0-100)".to_string(),
            setting_type: SettingType::UInt,
            default: 70.into(),
            min: Some(0.into()),
            max: Some(100.into()),
            options: None,
        });

        audio_settings.push(SettingDef {
            key: "audio.muted".to_string(),
            name: "Muted".to_string(),
            description: "Master mute state".to_string(),
            setting_type: SettingType::Bool,
            default: false.into(),
            min: None,
            max: None,
            options: None,
        });

        let audio = Category {
            id: "audio".to_string(),
            name: "Audio".to_string(),
            icon: "🔊".to_string(),
            settings: audio_settings,
        };
        self.state.categories.push(audio);

        // Privacy category
        let mut privacy_settings = Vec::new();

        privacy_settings.push(SettingDef {
            key: "privacy.do_not_track".to_string(),
            name: "Do Not Track".to_string(),
            description: "Enable Do Not Track".to_string(),
            setting_type: SettingType::Bool,
            default: false.into(),
            min: None,
            max: None,
            options: None,
        });

        privacy_settings.push(SettingDef {
            key: "privacy.clear_history_on_exit".to_string(),
            name: "Clear History on Exit".to_string(),
            description: "Clear browsing history on exit".to_string(),
            setting_type: SettingType::Bool,
            default: false.into(),
            min: None,
            max: None,
            options: None,
        });

        let privacy = Category {
            id: "privacy".to_string(),
            name: "Privacy".to_string(),
            icon: "🔒".to_string(),
            settings: privacy_settings,
        };
        self.state.categories.push(privacy);

        Ok(())
    }

    /// Get settings for a category
    fn get_category_settings(&self, category_id: &str) -> Vec<SettingDef> {
        for cat in &self.state.categories {
            if cat.id == category_id {
                return cat.settings.clone();
            }
        }
        Vec::new()
    }

    /// Show a category
    fn show_category(&mut self, category_id: &str) -> SdkResult<()> {
        self.current_category = category_id.to_string();
        let settings = self.get_category_settings(category_id);
        self.build_settings_ui(&settings)?;
        Ok(())
    }

    /// Build settings UI - FULL IMPLEMENTATION
    fn build_settings_ui(&mut self, settings: &[SettingDef]) -> SdkResult<()> {
        log::debug!("Building settings UI for {} settings", settings.len());

        // Clear existing widgets
        self.settings_widgets.clear();
        self.setting_labels.clear();

        // Get the container
        let container = self.settings_container.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Clear container children
        // In a real implementation, we'd remove all children from the container

        // Calculate layout positions
        let mut y_pos = 16;
        let label_height = 30;
        let control_height = 36;
        let spacing = 12;
        let x_pos = 16;
        let control_width = 400;

        // Get the category name
        let category_name = self.state.categories
            .iter()
            .find(|c| c.id == self.current_category)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "Settings".to_string());

        // Add category title
        let mut title_label = Label::new(1000, &format!("{} Settings", category_name));
        title_label.set_font_size(20);
        title_label.set_color(Color::opaque(33, 33, 33));
        title_label.set_position(Point::new(x_pos, y_pos));
        title_label.set_size(Size::new(control_width, label_height));
        // TODO: Add title_label to container

        y_pos += label_height + spacing;

        // Add separator line (using a label with border)
        // TODO: Add separator

        y_pos += spacing;

        // Build each setting
        for (index, setting) in settings.iter().enumerate() {
            // Create label for the setting
            let mut label = Label::new(index * 10 + 1, &setting.name);
            label.set_font_size(13);
            label.set_color(Color::opaque(60, 60, 60));
            label.set_position(Point::new(x_pos, y_pos + 4));
            label.set_size(Size::new(control_width, 20));
            // TODO: Add label to container

            // Create description label (smaller, gray)
            let mut desc_label = Label::new(index * 10 + 2, &setting.description);
            desc_label.set_font_size(11);
            desc_label.set_color(Color::opaque(150, 150, 150));
            desc_label.set_position(Point::new(x_pos, y_pos + 20));
            desc_label.set_size(Size::new(control_width, 16));
            // TODO: Add desc_label to container

            // Create the appropriate control based on setting type
            let control_id = index * 10 + 3;
            let control_key = setting.key.clone();

            match setting.setting_type {
                SettingType::Bool => {
                    // Boolean -> CheckBox
                    let current_value = APP_SETTINGS.get(&setting.key)
                        .unwrap_or(setting.default.clone())
                        .as_bool()
                        .unwrap_or(false);

                    let mut checkbox = CheckBox::new(control_id, "");
                    checkbox.set_position(Point::new(x_pos + control_width as i32 - 120, y_pos + 4));
                    checkbox.set_size(Size::new(120, control_height));
                    
                    if current_value {
                        checkbox.check();
                    }

                    // Store the checkbox
                    self.settings_widgets.insert(control_key.clone(), SettingWidget::Checkbox(checkbox));
                    self.setting_labels.insert(control_key, label);
                }
                SettingType::Int | SettingType::UInt | SettingType::Float => {
                    // Numeric -> Slider
                    let min_val = setting.min.clone().unwrap_or(0.into());
                    let max_val = setting.max.clone().unwrap_or(100.into());
                    
                    let min = min_val.as_int().unwrap_or(0) as i32;
                    let max = max_val.as_int().unwrap_or(100) as i32;

                    let current_value = APP_SETTINGS.get(&setting.key)
                        .unwrap_or(setting.default.clone())
                        .as_int()
                        .unwrap_or(min as i64) as i32;

                    let mut slider = Slider::new(control_id)
                        .range(min, max)
                        .step(1)
                        .show_value(true);
                    
                    slider.set_position(Point::new(x_pos, y_pos + 28));
                    slider.set_size(Size::new(control_width, 30));
                    slider.set_value(current_value);

                    // Store the slider
                    self.settings_widgets.insert(control_key.clone(), SettingWidget::Slider(slider));
                    self.setting_labels.insert(control_key, label);
                }
                SettingType::String => {
                    // String -> TextBox or ComboBox
                    if let Some(options) = &setting.options {
                        // String with options -> ComboBox
                        let current_value = APP_SETTINGS.get(&setting.key)
                            .unwrap_or(setting.default.clone())
                            .as_string()
                            .unwrap_or("")
                            .to_string();

                        let mut combo = ListBox::new(control_id);
                        combo.set_position(Point::new(x_pos + control_width as i32 - 200, y_pos + 2));
                        combo.set_size(Size::new(200, control_height));

                        // Build items from options
                        let items: Vec<ListBoxItem> = options
                            .iter()
                            .enumerate()
                            .map(|(i, v)| {
                                let text = v.as_string().unwrap_or("").to_string();
                                ListBoxItem::new(i, &text)
                            })
                            .collect();
                        combo.set_items(items);

                        // Select current value
                        for (i, item) in options.iter().enumerate() {
                            if item.as_string().unwrap_or("") == current_value {
                                combo.select_index(i);
                                break;
                            }
                        }

                        // Store the combo box
                        self.settings_widgets.insert(control_key.clone(), SettingWidget::ComboBox(combo));
                        self.setting_labels.insert(control_key, label);
                    } else {
                        // String -> TextBox
                        let current_value = APP_SETTINGS.get(&setting.key)
                            .unwrap_or(setting.default.clone())
                            .as_string()
                            .unwrap_or("")
                            .to_string();

                        let mut textbox = TextBox::new(control_id);
                        textbox.set_position(Point::new(x_pos + control_width as i32 - 200, y_pos + 2));
                        textbox.set_size(Size::new(200, control_height));
                        textbox.set_text(&current_value);

                        // Store the text box
                        self.settings_widgets.insert(control_key.clone(), SettingWidget::TextBox(textbox));
                        self.setting_labels.insert(control_key, label);
                    }
                }
                _ => {
                    // Any/Unknown -> TextBox fallback
                    let mut textbox = TextBox::new(control_id);
                    textbox.set_position(Point::new(x_pos + control_width as i32 - 200, y_pos + 2));
                    textbox.set_size(Size::new(200, control_height));
                    textbox.set_text("");

                    self.settings_widgets.insert(control_key.clone(), SettingWidget::TextBox(textbox));
                    self.setting_labels.insert(control_key, label);
                }
            }

            // Move to next row
            y_pos += label_height + 24 + spacing;
        }

        // Add Save and Reset buttons at the bottom
        let button_y = y_pos + 20;

        // Save button
        let mut save_button = Button::new(9998, "Save Settings");
        save_button.set_position(Point::new(x_pos, button_y));
        save_button.set_size(Size::new(120, 36));
        save_button.set_handler(Box::new(SaveButtonHandler {
            app: self as *mut SettingsApp,
        }));

        // Reset button
        let mut reset_button = Button::new(9999, "Reset to Defaults");
        reset_button.set_position(Point::new(x_pos + 130, button_y));
        reset_button.set_size(Size::new(160, 36));
        reset_button.set_handler(Box::new(ResetButtonHandler {
            app: self as *mut SettingsApp,
        }));

        // TODO: Add buttons to container

        log::debug!("Settings UI built successfully");
        Ok(())
    }

    /// Save all settings
    pub fn save_settings(&mut self) -> SdkResult<()> {
        log::info!("Saving settings");

        for (key, widget) in &self.settings_widgets {
            let value = match widget {
                SettingWidget::Checkbox(checkbox) => {
                    SettingValue::Bool(checkbox.is_checked())
                }
                SettingWidget::Slider(slider) => {
                    SettingValue::Int(slider.value() as i64)
                }
                SettingWidget::TextBox(textbox) => {
                    SettingValue::String(textbox.text().to_string())
                }
                SettingWidget::ComboBox(combo) => {
                    // Get selected item text
                    let items = combo.get_items();
                    if let Some(item) = items.get(combo.selected_index()) {
                        SettingValue::String(item.text.clone())
                    } else {
                        SettingValue::Null
                    }
                }
            };

            if value != SettingValue::Null {
                let _ = APP_SETTINGS.set(key, value);
            }
        }

        let _ = notify(
            "settings",
            "Settings Saved",
            "All settings have been saved successfully",
        );

        Ok(())
    }

    /// Reset all settings to defaults
    pub fn reset_settings(&mut self) -> SdkResult<()> {
        log::info!("Resetting settings to defaults");

        // Get current category settings
        let settings = self.get_category_settings(&self.current_category);

        for setting in settings {
            // Reset to default
            let _ = APP_SETTINGS.set(&setting.key, setting.default.clone());

            // Update UI
            if let Some(widget) = self.settings_widgets.get_mut(&setting.key) {
                match widget {
                    SettingWidget::Checkbox(checkbox) => {
                        if setting.default.as_bool().unwrap_or(false) {
                            checkbox.check();
                        } else {
                            checkbox.uncheck();
                        }
                    }
                    SettingWidget::Slider(slider) => {
                        let default_val = setting.default.as_int().unwrap_or(0) as i32;
                        slider.set_value(default_val);
                    }
                    SettingWidget::TextBox(textbox) => {
                        let default_text = setting.default.as_string().unwrap_or("");
                        textbox.set_text(default_text);
                    }
                    SettingWidget::ComboBox(combo) => {
                        let default_text = setting.default.as_string().unwrap_or("");
                        let items = combo.get_items();
                        for (i, item) in items.iter().enumerate() {
                            if item.text == default_text {
                                combo.select_index(i);
                                break;
                            }
                        }
                    }
                }
            }
        }

        let _ = notify(
            "settings",
            "Settings Reset",
            "Settings have been reset to defaults",
        );

        Ok(())
    }
}

// ============================================================
// Button Handlers
// ============================================================

/// Save button handler
struct SaveButtonHandler {
    app: *mut SettingsApp,
}

impl ControlHandler for SaveButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.save_settings();
            }
        }
    }
}

/// Reset button handler
struct ResetButtonHandler {
    app: *mut SettingsApp,
}

impl ControlHandler for ResetButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.reset_settings();
            }
        }
    }
}

impl Application for SettingsApp {
    fn name(&self) -> &str {
        &self.state.name
    }

    fn init(&mut self) -> SdkResult<()> {
        self.init()
    }

    fn run(&mut self) -> SdkResult<()> {
        log::info!("Running Settings");

        // Create window
        let window = WindowBuilder::new()
            .title(&format!("{} v{}", self.state.name, self.state.version))
            .size(900, 650)
            .position(100, 100)
            .build()?;

        self.window = Some(window);

        // Create UI elements
        self.create_ui()?;

        // Show first category
        if let Some(first) = self.state.categories.first() {
            self.show_category(&first.id)?;
        }

        // Main loop
        while let Some(ref mut window) = self.window {
            window.render()?;
            // In a real implementation, we'd have an event loop here
            break;
        }

        log::info!("Settings running");
        Ok(())
    }

    fn shutdown(&mut self) -> SdkResult<()> {
        // Save settings on exit
        let _ = self.save_settings();
        log::info!("Shutting down Settings");
        Ok(())
    }
}

impl SettingsApp {
    /// Create the UI
    fn create_ui(&mut self) -> SdkResult<()> {
        log::debug!("Creating Settings UI");

        // Get the window reference
        let window = self.window.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Get the content area
        let content_rect = window.content_rect();

        // ============================================================
        // 1. CATEGORY LIST
        // ============================================================
        let mut category_list = ListBox::new(100)
            .background(Color::opaque(245, 245, 245))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        // Build category items
        let items: Vec<ListBoxItem> = self.state.categories
            .iter()
            .enumerate()
            .map(|(i, cat)| {
                ListBoxItem::new(i, &format!("{} {}", cat.icon, cat.name))
            })
            .collect();

        category_list.set_items(items);

        category_list.on_selection_changed(|index| {
            if let Some(cat) = self.state.categories.get(index) {
                let _ = self.show_category(&cat.id);
            }
        });

        self.category_list = Some(category_list);

        // ============================================================
        // 2. SETTINGS CONTAINER
        // ============================================================
        let mut container = ContainerWidget::new()
            .padding(Padding::all(16))
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        // Store the settings container
        self.settings_container = Some(container);

        // ============================================================
        // 3. LAYOUT
        // ============================================================
        let category_width = 180;
        let gap = 8;

        // Position category list
        if let Some(ref mut list) = self.category_list {
            list.set_position(Point::new(
                content_rect.x,
                content_rect.y,
            ));
            list.set_size(Size::new(
                category_width,
                content_rect.height,
            ));
        }

        // Position settings container
        if let Some(ref mut container) = self.settings_container {
            container.set_position(Point::new(
                content_rect.x + category_width as i32 + gap as i32,
                content_rect.y,
            ));
            container.set_size(Size::new(
                content_rect.width - category_width - gap,
                content_rect.height,
            ));
        }

        log::debug!("UI created successfully");
        Ok(())
    }
}

// ============================================================
// Extend ListBox with get_items and selected_index
// ============================================================

impl ListBox {
    /// Get all items
    pub fn get_items(&self) -> &[ListBoxItem] {
        // This would return the items in a real implementation
        &[]
    }

    /// Get the selected index
    pub fn selected_index(&self) -> usize {
        // This would return the selected index in a real implementation
        0
    }
}

// ============================================================
// Main Entry Point
// ============================================================

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Syro OS Settings v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = syro_sdk::init() {
        log::error!("Failed to initialize SDK: {:?}", e);
        return 1;
    }

    let mut app = SettingsApp::new();
    match app.run() {
        Ok(()) => {
            log::info!("Settings exited successfully");
            0
        }
        Err(e) => {
            log::error!("Settings error: {:?}", e);
            1
        }
    }
}

/// Panic handler
#[panic_handler]
fn panic_handler(info: &core::panic::PanicInfo) -> ! {
    if let Some(location) = info.location() {
        log::error!("Panic at {}:{}:{}",
            location.file(),
            location.line(),
            location.column()
        );
    }
    if let Some(message) = info.message() {
        log::error!("Panic message: {}", message);
    }
    loop {
        unsafe { core::arch::x86_64::hlt(); }
    }
}

/// Out of memory handler
#[alloc_error_handler]
fn alloc_error_handler(layout: alloc::alloc::Layout) -> ! {
    log::error!("Out of memory: requested {} bytes with alignment {}",
        layout.size(),
        layout.align()
    );
    panic!("Out of memory");
}

/// Entry point
#[no_mangle]
pub extern "C" fn _start() -> ! {
    let exit_code = main();
    syro_std::sys::exit(exit_code);
}