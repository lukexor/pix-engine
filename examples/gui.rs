use pix_engine::prelude::*;

const FONTS: [&str; 3] = ["Emulogic", "Noto", "Inconsolata"];
const ITEMS: [&str; 8] = [
    "Bulbasaur",
    "Charmander",
    "Squirtle",
    "Caterpie",
    "Weedle",
    "Pidgey",
    "Pikachu",
    "Rattata",
];

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum Category {
    Basic,
    FieldsSliders,
    SelectsCollapsables,
    Settings,
}

impl Category {
    const ALL: [Self; 4] = [
        Self::Basic,
        Self::FieldsSliders,
        Self::SelectsCollapsables,
        Self::Settings,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::Basic => "Basic",
            Self::FieldsSliders => "Fields/Sliders",
            Self::SelectsCollapsables => "Selects/Collapsables",
            Self::Settings => "Settings",
        }
    }
}

struct Gui {
    disabled: bool,
    selected_category: Category,
    button_clicked: bool,
    checkbox: bool,
    radio: usize,
    text_field: String,
    numeric_text_field: String,
    text_area: String,
    filtered_text_area: String,
    drag: i32,
    advanced_drag: f64,
    slider: i32,
    advanced_slider: f32,
    select_box: usize,
    select_list: usize,
    collapsing_header_list: usize,
    font_size: u32,
    font_family: usize,
    dark_theme: bool,
    item_spacing: f32,
    button_padding: f32,
}

impl Gui {
    fn new() -> Self {
        Self {
            disabled: false,
            selected_category: Category::Basic,
            button_clicked: false,
            checkbox: true,
            radio: 0,
            text_field: "Hello, world!".into(),
            numeric_text_field: String::new(),
            text_area: "Hello, world!".into(),
            filtered_text_area: String::new(),
            drag: 50,
            advanced_drag: 1.0,
            slider: 0,
            advanced_slider: 0.5,
            select_box: 0,
            select_list: 0,
            collapsing_header_list: 0,
            font_size: 12,
            font_family: 0,
            dark_theme: true,
            item_spacing: 8.0,
            button_padding: 4.0,
        }
    }

    fn basic_widgets(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Button").clicked() {
                self.button_clicked = !self.button_clicked;
            }
            if self.button_clicked {
                ui.label("Clicked!");
            }
        });

        ui.horizontal(|ui| {
            ui.label("A");
            ui.hyperlink_to("URL Link", "https://github.com/lukexor/pix-engine");
            ui.label("in a sentence.");
        });

        ui.checkbox(&mut self.checkbox, "Checkbox");

        ui.horizontal(|ui| {
            ui.radio_value(&mut self.radio, 0, "Radio 1");
            ui.radio_value(&mut self.radio, 1, "Radio 2");
            ui.radio_value(&mut self.radio, 2, "Radio 3");
        });

        ui.horizontal(|ui| {
            ui.label("Hover me").on_hover_text("A hot tooltip");
            let response = ui.label("- and me!");
            let mut tooltip = egui::Tooltip::for_enabled(&response);
            let visuals = ui.visuals();
            let (fill, text) = (visuals.selection.bg_fill, visuals.selection.stroke.color);
            tooltip.popup = tooltip
                .popup
                .frame(egui::Frame::popup(ui.style()).fill(fill));
            tooltip.show(|ui| {
                ui.visuals_mut().override_text_color = Some(text);
                ui.heading("Advanced Tooltip");
                ui.separator();
                ui.label("Draw all the things!");
            });
        });

        ui.separator();
        ui.heading("Heading");
        ui.monospace("Monospace");
        ui.indent("indented", |ui| {
            ui.label("Indented");
            ui.label("• Bullet");
        });
    }

    fn text_field_widgets(&mut self, ui: &mut egui::Ui) {
        const CLIPBOARD_HELP: &str = "CTRL-X, CTRL-C, CTRL-V to use the clipboard.\n\
            CTRL-A to select all.\n\
            CTRL-Backspace or ALT-Backspace to delete a word.\n\
            (CTRL is mapped to CMD on macOS)";

        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.text_field).desired_width(200.0));
            ui.label("Text Field");
            help_marker(ui, CLIPBOARD_HELP);
        });

        ui.horizontal(|ui| {
            let response = ui.add(
                egui::TextEdit::singleline(&mut self.numeric_text_field)
                    .hint_text("type here")
                    .desired_width(200.0),
            );
            if response.changed() {
                self.numeric_text_field.retain(char::is_numeric);
            }
            ui.label("Filtered Text Field w/ hint");
            help_marker(ui, "Filters any non-numeric characters");
        });

        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::multiline(&mut self.text_area)
                    .desired_width(200.0)
                    .desired_rows(4),
            );
            ui.label("Text Area");
            help_marker(ui, &format!("{CLIPBOARD_HELP}\nRETURN to enter newline."));
        });

        ui.horizontal(|ui| {
            let response = ui.add(
                egui::TextEdit::multiline(&mut self.filtered_text_area)
                    .hint_text("type here")
                    .desired_width(200.0)
                    .desired_rows(4),
            );
            if response.changed() {
                self.filtered_text_area
                    .retain(|c| c.is_alphabetic() || c.is_whitespace());
            }
            ui.label("Filtered Text Area w/ hint");
            help_marker(ui, "Filters any non-alphabetic characters");
        });
    }

    fn drag_and_slider_widgets(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut self.drag).speed(1));
            ui.label("Drag");
            help_marker(
                ui,
                "Click and drag to edit value.\n\
                Hold SHIFT for a slower edit.\n\
                Click to input a value.",
            );
            ui.add(
                egui::DragValue::new(&mut self.advanced_drag)
                    .speed(0.005)
                    .range(0.0..=1.0)
                    .fixed_decimals(3),
            );
            ui.label("Advanced Drag");
        });

        ui.horizontal(|ui| {
            ui.add(egui::Slider::new(&mut self.slider, -5..=5).text("Slider"));
            help_marker(ui, "Click the value to input one.");
        });
        ui.add(
            egui::Slider::new(&mut self.advanced_slider, 0.0..=3.0)
                .fixed_decimals(3)
                .text("Advanced Slider"),
        );
    }

    fn select_and_tree_widgets(&mut self, ui: &mut egui::Ui) {
        ui.label("Scroll Area");
        egui::ScrollArea::vertical()
            .id_salt("scroll area")
            .max_height(100.0)
            .show(ui, |ui| {
                for i in 0..10 {
                    ui.label(format!("{i}: Lorem ipsum dolor sit amet, consetetur sadipscing elitr, sed diam nonumy eirmod tempor invidunt ut labore et dolore magna aliquyam"));
                }
            });
        ui.separator();

        ui.label("Select List");
        egui::ScrollArea::vertical()
            .id_salt("select list")
            .max_height(80.0)
            .show(ui, |ui| {
                for (i, item) in ITEMS.iter().enumerate() {
                    ui.selectable_value(&mut self.select_list, i, *item);
                }
            });
        ui.separator();

        egui::ComboBox::from_label("Select Box")
            .selected_text(ITEMS[self.select_box])
            .show_ui(ui, |ui| {
                for (i, item) in ITEMS.iter().enumerate() {
                    ui.selectable_value(&mut self.select_box, i, *item);
                }
            });

        egui::CollapsingHeader::new("Basic tree").show(ui, |ui| {
            for i in 0..3 {
                egui::CollapsingHeader::new(format!("Child {i}")).show(ui, |ui| {
                    ui.label("Some text");
                });
            }
        });
        egui::CollapsingHeader::new("Collapsing Header").show(ui, |ui| {
            for (i, item) in ["Item 1", "Item 2", "Item 3", "Item 4"].iter().enumerate() {
                ui.selectable_value(&mut self.collapsing_header_list, i, *item);
            }
        });
    }

    /// Returns `true` when the canvas theme or font should change.
    fn settings(&mut self, ui: &mut egui::Ui) -> bool {
        let mut canvas_changed = false;
        if ui.checkbox(&mut self.dark_theme, "Dark theme").changed() {
            ui.ctx().set_theme(if self.dark_theme {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            });
            canvas_changed = true;
        }

        ui.label("Canvas text");
        let mut font_changed = false;
        egui::ComboBox::from_label("Font Family")
            .selected_text(FONTS[self.font_family])
            .show_ui(ui, |ui| {
                for (i, font) in FONTS.iter().enumerate() {
                    font_changed |= ui
                        .selectable_value(&mut self.font_family, i, *font)
                        .changed();
                }
            });
        font_changed |= ui
            .add(egui::Slider::new(&mut self.font_size, 8..=25).text("Font Size"))
            .changed();

        ui.label("UI spacing");
        let spacing = ui.add(egui::Slider::new(&mut self.item_spacing, 0.0..=20.0).text("Item"));
        let padding =
            ui.add(egui::Slider::new(&mut self.button_padding, 0.0..=20.0).text("Button"));
        if spacing.changed() || padding.changed() {
            let (item, button) = (self.item_spacing, self.button_padding);
            ui.ctx().global_style_mut(|style| {
                style.spacing.item_spacing = egui::vec2(item, item / 2.0);
                style.spacing.button_padding = egui::vec2(button, button / 2.0);
            });
        }

        canvas_changed || font_changed
    }

    /// Applies the theme and font chosen in the settings to the canvas.
    fn apply_canvas_settings(&self, s: &mut PixState) -> PixResult<()> {
        // `set_theme` also resets the font, so the font is applied after it.
        s.set_theme(if self.dark_theme {
            Theme::dark()
        } else {
            Theme::light()
        });
        let font = match FONTS[self.font_family] {
            "Emulogic" => Font::EMULOGIC,
            "Noto" => Font::NOTO,
            "Inconsolata" => Font::INCONSOLATA,
            _ => unreachable!("unavailable font family"),
        };
        s.font_family(font)?;
        s.font_size(self.font_size)
    }

    /// Draws text on the canvas, which `PixState::ui` draws over.
    fn canvas_text(s: &mut PixState) -> PixResult<()> {
        let text = s.theme().colors.on_background();
        s.fill(text);
        s.text("Canvas text")?;

        s.text_transformed("Flipped", None, None, Flipped::Both)?;
        s.angle_mode(AngleMode::Degrees);
        s.fill(Color::GOLDENROD);
        s.text_transformed("Rotated\nLines", 30.0, None, None)?;

        s.fill(Color::MEDIUM_SEA_GREEN);
        s.text("Multiple\nLines")?;

        s.fill(Color::DODGER_BLUE);
        s.wrap(100);
        s.text("Wrapped to 100 pixels")?;
        s.wrap(None);

        s.fill(text);
        s.font_style(FontStyle::BOLD);
        s.text("Bolded")?;
        s.font_style(FontStyle::ITALIC);
        s.same_line(None);
        s.text("Italicized")?;
        s.font_style(FontStyle::UNDERLINE);
        s.same_line(None);
        s.text("Underlined")?;
        s.font_style(FontStyle::STRIKETHROUGH);
        s.same_line(None);
        s.text("Strikethrough")?;
        s.font_style(FontStyle::NORMAL);

        s.push();
        s.stroke(s.theme().colors.secondary_variant);
        s.stroke_weight(3);
        s.text("Outlined")?;
        s.pop();

        s.text(format!("Mouse: {}", s.mouse_pos()))?;
        Ok(())
    }
}

/// Adds a question mark icon that shows `text` when hovered.
fn help_marker(ui: &mut egui::Ui, text: &str) {
    ui.label("❓").on_hover_text(text);
}

impl PixEngine for Gui {
    fn on_update(&mut self, s: &mut PixState) -> PixResult<()> {
        s.clear()?;
        Self::canvas_text(s)?;

        let canvas_changed = s.ui(|ctx| {
            let mut canvas_changed = false;
            egui::Window::new("Widgets")
                .default_pos([520.0, 10.0])
                .default_width(480.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        for category in Category::ALL {
                            ui.selectable_value(
                                &mut self.selected_category,
                                category,
                                category.label(),
                            );
                        }
                    });
                    ui.separator();

                    ui.add_enabled_ui(!self.disabled, |ui| match self.selected_category {
                        Category::Basic => self.basic_widgets(ui),
                        Category::FieldsSliders => {
                            self.text_field_widgets(ui);
                            self.drag_and_slider_widgets(ui);
                        }
                        Category::SelectsCollapsables => self.select_and_tree_widgets(ui),
                        Category::Settings => canvas_changed = self.settings(ui),
                    });

                    ui.separator();
                    ui.checkbox(&mut self.disabled, "Disable Elements");
                });
            canvas_changed
        })?;

        if canvas_changed {
            self.apply_canvas_settings(s)?;
        }

        Ok(())
    }
}

fn main() -> PixResult<()> {
    let mut engine = Engine::builder()
        .dimensions(1024, 768)
        .title("GUI Demo")
        .show_frame_rate()
        .target_frame_rate(60)
        .build()?;
    let mut app = Gui::new();
    engine.run(&mut app)
}
