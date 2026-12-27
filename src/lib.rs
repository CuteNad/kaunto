use eframe::egui;
use egui::{Align2, Color32, CornerRadius, Margin, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use egui_plot::{Line, Plot, PlotBounds, PlotPoint, PlotPoints};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::f64::consts::{E, PI};
use std::path::{Path, PathBuf};
use std::time::Instant;

// --- Palet Terang & Gelap untuk Animasi Lerp Halus ---
#[derive(Clone, Copy)]
struct Palette {
    bg: Color32,
    card: Color32,
    card_alt: Color32,
    border: Color32,
    text: Color32,
    muted: Color32,
    blue: Color32,
    orange: Color32,
    mint: Color32,
    pink: Color32,
    plot_bg: Color32,
}

impl Palette {
    fn from_t(t: f32) -> Self {
        let light = Self {
            bg: Color32::from_rgb(246, 248, 252),
            card: Color32::from_rgb(255, 255, 255),
            card_alt: Color32::from_rgb(235, 240, 249),
            border: Color32::from_rgb(218, 226, 240),
            text: Color32::from_rgb(28, 34, 48),
            muted: Color32::from_rgb(106, 117, 142),
            blue: Color32::from_rgb(56, 114, 236),
            orange: Color32::from_rgb(236, 124, 44),
            mint: Color32::from_rgb(24, 168, 132),
            pink: Color32::from_rgb(224, 86, 152),
            plot_bg: Color32::from_rgb(251, 252, 255),
        };
        let dark = Self {
            bg: Color32::from_rgb(17, 19, 26),
            card: Color32::from_rgb(26, 30, 41),
            card_alt: Color32::from_rgb(35, 41, 56),
            border: Color32::from_rgb(49, 57, 78),
            text: Color32::from_rgb(240, 244, 252),
            muted: Color32::from_rgb(144, 154, 180),
            blue: Color32::from_rgb(94, 148, 255),
            orange: Color32::from_rgb(255, 159, 89),
            mint: Color32::from_rgb(88, 214, 180),
            pink: Color32::from_rgb(244, 128, 182),
            plot_bg: Color32::from_rgb(21, 24, 33),
        };
        Self {
            bg: lerp_color(light.bg, dark.bg, t),
            card: lerp_color(light.card, dark.card, t),
            card_alt: lerp_color(light.card_alt, dark.card_alt, t),
            border: lerp_color(light.border, dark.border, t),
            text: lerp_color(light.text, dark.text, t),
            muted: lerp_color(light.muted, dark.muted, t),
            blue: lerp_color(light.blue, dark.blue, t),
            orange: lerp_color(light.orange, dark.orange, t),
            mint: lerp_color(light.mint, dark.mint, t),
            pink: lerp_color(light.pink, dark.pink, t),
            plot_bg: lerp_color(light.plot_bg, dark.plot_bg, t),
        }
    }

    fn curve_color(&self, idx: usize) -> Color32 {
        match idx % 4 {
            0 => self.blue,
            1 => self.orange,
            2 => self.mint,
            _ => self.pink,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Tab {
    Calc,
    Graph,
    Percent,
    Table,
}

impl Tab {
    const ALL: [Self; 4] = [Self::Calc, Self::Graph, Self::Percent, Self::Table];
    fn index(self) -> usize {
        match self {
            Self::Calc => 0,
            Self::Graph => 1,
            Self::Percent => 2,
            Self::Table => 3,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Calc => "Hitung",
            Self::Graph => "Grafik",
            Self::Percent => "Persen",
            Self::Table => "Tabel",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum AngleMode {
    Deg,
    Rad,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum PercentMode {
    PartOf,
    Change,
    Ratio,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct GraphFunc {
    expr: String,
    visible: bool,
    color_idx: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct HistoryItem {
    expr: String,
    result: String,
    frac: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SavedState {
    dark_mode: bool,
    angle_mode: AngleMode,
    funcs: Vec<GraphFunc>,
    history: Vec<HistoryItem>,
}

pub struct KauntoApp {
    tab: Tab,
    dark_mode: bool,
    #[cfg(target_os = "android")]
    last_android_dark: Option<bool>,
    angle_mode: AngleMode,

    // Tab Hitung
    calc_input: String,
    calc_ans: f64,
    calc_error: Option<String>,
    show_sci: bool,
    show_prog: bool,
    history: Vec<HistoryItem>,

    // Tab Grafik
    funcs: Vec<GraphFunc>,
    param_a: f64,
    param_b: f64,
    anim_playing: bool,
    anim_phase: f64,
    graph_reveal_gen: u64,
    show_keypoints: bool,
    reset_plot_bounds: bool,
    last_cursor_coord: Option<[f64; 2]>,

    // Tab Persen Visual
    pct_mode: PercentMode,
    pct_x_str: String,
    pct_y_str: String,
    pct_tax_str: String,

    // Tab Tabel
    table_start_str: String,
    table_step_str: String,

    // Runtime & Platform
    last_tick: Instant,
    last_back_ms: i64,
    data_dir: PathBuf,
    #[cfg(target_os = "android")]
    android_app: android_activity::AndroidApp,
}

#[cfg(not(target_os = "android"))]
pub fn desktop_main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Kaunto")
            .with_app_id("kaunto")
            .with_inner_size([440.0, 790.0])
            .with_min_inner_size([340.0, 540.0]),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Kaunto",
        options,
        Box::new(|cc| Ok(Box::new(KauntoApp::new(cc, None)))),
    )
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    let app_clone = app.clone();
    let options = eframe::NativeOptions {
        android_app: Some(app),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Kaunto",
        options,
        Box::new(move |cc| Ok(Box::new(KauntoApp::new(cc, Some(app_clone))))),
    );
}

impl KauntoApp {
    fn new(
        _cc: &eframe::CreationContext<'_>,
        #[cfg(target_os = "android")] android_app: Option<android_activity::AndroidApp>,
        #[cfg(not(target_os = "android"))] _unused: Option<()>,
    ) -> Self {
        #[cfg(target_os = "android")]
        let android_app = android_app.expect("AndroidApp harus tersedia");

        #[cfg(target_os = "android")]
        let data_dir = android_app
            .internal_data_path()
            .unwrap_or_else(|| PathBuf::from("/data/local/tmp/kaunto"));

        #[cfg(not(target_os = "android"))]
        let data_dir = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(|| PathBuf::from("."))
            .join("kaunto");

        let _ = std::fs::create_dir_all(&data_dir);
        let saved = load_state(&data_dir);

        Self {
            tab: Tab::Graph,
            dark_mode: saved.dark_mode,
            #[cfg(target_os = "android")]
            last_android_dark: None,
            angle_mode: saved.angle_mode,
            calc_input: "1/3 + 1/6".to_string(),
            calc_ans: 0.5,
            calc_error: None,
            show_sci: true,
            show_prog: false,
            history: saved.history,
            funcs: saved.funcs,
            param_a: 1.0,
            param_b: 0.0,
            anim_playing: false,
            anim_phase: 0.0,
            graph_reveal_gen: 1,
            show_keypoints: true,
            reset_plot_bounds: false,
            last_cursor_coord: None,
            pct_mode: PercentMode::PartOf,
            pct_x_str: "25".to_string(),
            pct_y_str: "200000".to_string(),
            pct_tax_str: "0".to_string(),
            table_start_str: "-3".to_string(),
            table_step_str: "0.5".to_string(),
            last_tick: Instant::now(),
            last_back_ms: 0,
            data_dir,
            #[cfg(target_os = "android")]
            android_app,
        }
    }

    fn save_state(&self) {
        let state = SavedState {
            dark_mode: self.dark_mode,
            angle_mode: self.angle_mode,
            funcs: self.funcs.clone(),
            history: self.history.clone(),
        };
        if let Ok(json) = serde_json::to_string_pretty(&state) {
            let _ = std::fs::write(self.data_dir.join("kaunto_state.json"), json);
        }
    }

    fn handle_back_navigation(&mut self, ctx: &egui::Context) {
        let mut want_back = ctx.input(|i| {
            i.key_pressed(egui::Key::BrowserBack) || i.key_pressed(egui::Key::Escape)
        });

        #[cfg(target_os = "android")]
        if android_consume_back_pressed(&self.android_app) {
            want_back = true;
        }

        if want_back {
            let now_ms = self.last_tick.elapsed().as_millis() as i64;
            // Debounce sederhana memakai selisih tick
            let approx_ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(now_ms);
            if approx_ms - self.last_back_ms > 250 {
                self.last_back_ms = approx_ms;
                if self.tab != Tab::Calc {
                    self.tab = Tab::Calc;
                } else {
                    #[cfg(target_os = "android")]
                    android_move_app_to_back(&self.android_app);
                }
            }
        }

        #[cfg(target_os = "android")]
        android_set_in_sub_view(&self.android_app, self.tab != Tab::Calc);
    }

    fn evaluate_calc_live(&self) -> Result<f64, String> {
        let vars = EvalVars {
            x: 0.0,
            y: 0.0,
            a: self.param_a,
            b: self.param_b,
            t: self.anim_phase,
            ans: self.calc_ans,
            angle: self.angle_mode,
        };
        eval_expression(&self.calc_input, &vars)
    }

    fn commit_calc(&mut self) {
        match self.evaluate_calc_live() {
            Ok(v) if v.is_finite() => {
                self.calc_ans = v;
                self.calc_error = None;
                let res_str = format_num(v);
                let frac = to_fraction(v);
                self.history.insert(
                    0,
                    HistoryItem {
                        expr: self.calc_input.trim().to_string(),
                        result: res_str,
                        frac,
                    },
                );
                self.history.truncate(20);
                self.save_state();
            }
            Ok(_) => self.calc_error = Some("Hasil tak terhingga / tidak terdefinisi".into()),
            Err(e) => self.calc_error = Some(e),
        }
    }
}

impl eframe::App for KauntoApp {
    fn save(&mut self, _storage: &mut dyn eframe::Storage) {
        self.save_state();
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = Instant::now();
        let dt = now.saturating_duration_since(self.last_tick).as_secs_f32().min(0.05);
        self.last_tick = now;

        if self.anim_playing {
            self.anim_phase += dt as f64 * 1.8;
            ctx.request_repaint();
        }

        #[cfg(target_os = "android")]
        if self.last_android_dark != Some(self.dark_mode) {
            self.last_android_dark = Some(self.dark_mode);
            android_set_system_theme(&self.android_app, self.dark_mode);
        }

        self.handle_back_navigation(&ctx);

        // Animasi perpindahan tema Terang <-> Gelap mulus
        let theme_t = ctx.animate_bool_with_time_and_easing(
            egui::Id::new("kaunto_theme_lerp"),
            self.dark_mode,
            0.32,
            ease_out_cubic,
        );
        let pal = Palette::from_t(theme_t);
        apply_animated_visuals(&ctx, &pal, self.dark_mode);

        #[cfg(target_os = "android")]
        let (insets_px, ppp) = (
            android_get_safe_insets_px(&self.android_app),
            ctx.pixels_per_point().max(1.0),
        );
        #[cfg(not(target_os = "android"))]
        let (insets_px, ppp) = ([0.0_f32; 4], 1.0_f32);

        let vp = ctx.viewport_rect();
        let cr = ctx.content_rect();
        let top_inset = (insets_px[0] / ppp).max((cr.top() - vp.top()).max(0.0));
        let bottom_inset = (insets_px[1] / ppp).max((vp.bottom() - cr.bottom()).max(0.0));
        let left_inset = (insets_px[2] / ppp).max((cr.left() - vp.left()).max(0.0));
        let right_inset = (insets_px[3] / ppp).max((vp.right() - cr.right()).max(0.0));

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(pal.bg))
            .show(ui, |ui| {
                let full = ui.max_rect();
                let safe = Rect::from_min_max(
                    Pos2::new(
                        full.left() + 12.0 + left_inset,
                        full.top() + 8.0 + top_inset,
                    ),
                    Pos2::new(
                        (full.right() - 12.0 - right_inset).max(full.left() + 120.0),
                        (full.bottom() - 8.0 - bottom_inset).max(full.top() + 120.0),
                    ),
                );

                ui.scope_builder(egui::UiBuilder::new().max_rect(safe), |ui| {
                    ui.set_clip_rect(safe.expand(2.0));

                    // --- Header ---
                    ui.horizontal(|ui| {
                        draw_kaunto_logo(ui, 26.0, &pal);
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new("Kaunto")
                                .size(21.0)
                                .strong()
                                .color(pal.text),
                        );

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let theme_lbl = if self.dark_mode { "Gelap" } else { "Terang" };
                            if pill_btn(ui, theme_lbl, pal.card_alt, pal.text, Some(pal.border))
                                .clicked()
                            {
                                self.dark_mode = !self.dark_mode;
                                self.save_state();
                            }

                            let ang_lbl = match self.angle_mode {
                                AngleMode::Deg => "DEG",
                                AngleMode::Rad => "RAD",
                            };
                            if pill_btn(ui, ang_lbl, pal.card_alt, pal.blue, Some(pal.border))
                                .clicked()
                            {
                                self.angle_mode = match self.angle_mode {
                                    AngleMode::Deg => AngleMode::Rad,
                                    AngleMode::Rad => AngleMode::Deg,
                                };
                                self.save_state();
                            }
                        });
                    });

                    ui.add_space(8.0);

                    // --- Tab Bar dengan Indikator Geser Mulus ---
                    self.render_animated_tabs(ui, &pal);
                    ui.add_space(10.0);

                    // --- Isi Tab ---
                    match self.tab {
                        Tab::Calc => self.render_calc_tab(ui, &pal),
                        Tab::Graph => self.render_graph_tab(ui, &pal),
                        Tab::Percent => self.render_percent_tab(ui, &pal),
                        Tab::Table => self.render_table_tab(ui, &pal),
                    }
                });
            });
    }
}

impl KauntoApp {
    fn render_animated_tabs(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let count = Tab::ALL.len() as f32;
        let active_anim = ui.ctx().animate_value_with_time(
            egui::Id::new("kaunto_tab_slide"),
            self.tab.index() as f32,
            0.22,
        );

        let bar_w = ui.available_width();
        let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(bar_w, 36.0), Sense::hover());
        let p = ui.painter();

        p.rect_filled(bar_rect, CornerRadius::same(14), pal.card);
        p.rect_stroke(
            bar_rect,
            CornerRadius::same(14),
            Stroke::new(1.0, pal.border),
            egui::StrokeKind::Inside,
        );

        let inner = bar_rect.shrink(3.0);
        let seg_w = inner.width() / count;
        let pill_rect = Rect::from_min_size(
            Pos2::new(inner.left() + active_anim * seg_w, inner.top()),
            Vec2::new(seg_w, inner.height()),
        );
        p.rect_filled(pill_rect, CornerRadius::same(11), pal.blue);

        for (i, &t) in Tab::ALL.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(inner.left() + i as f32 * seg_w, inner.top()),
                Vec2::new(seg_w, inner.height()),
            );
            let resp = ui.interact(r, ui.id().with(("tab_btn", i)), Sense::click());
            if resp.clicked() {
                self.tab = t;
                if t == Tab::Graph {
                    self.graph_reveal_gen += 1;
                }
            }
            let proximity = (1.0 - (active_anim - i as f32).abs()).clamp(0.0, 1.0);
            let txt_col = lerp_color(pal.muted, Color32::WHITE, proximity);
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                t.label(),
                egui::FontId::proportional(13.5),
                txt_col,
            );
        }
    }

    // ==================== TAB 1: HITUNG (ILMIAH + PECAHAN) ====================
    fn render_calc_tab(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        // Layar hasil
        egui::Frame::NONE
            .fill(pal.card)
            .stroke(Stroke::new(1.1, pal.border))
            .corner_radius(18)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                let input_res = ui.add(
                    egui::TextEdit::singleline(&mut self.calc_input)
                        .font(egui::FontId::monospace(20.0))
                        .text_color(pal.text)
                        .frame(egui::Frame::NONE)
                        .background_color(Color32::TRANSPARENT)
                        .hint_text("Ketik rumus, misal 1/3 + 1/6 atau 2sin(30)")
                        .desired_width(f32::INFINITY),
                );
                if input_res.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.commit_calc();
                }

                ui.add_space(6.0);
                match self.evaluate_calc_live() {
                    Ok(val) if val.is_finite() => {
                        let dec_str = format_num(val);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("= {dec_str}"))
                                    .size(26.0)
                                    .strong()
                                    .color(pal.blue),
                            );
                            if let Some(frac) = to_fraction(val) {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        egui::Frame::NONE
                                            .fill(pal.card_alt)
                                            .corner_radius(10)
                                            .inner_margin(Margin::symmetric(8, 4))
                                            .show(ui, |ui| {
                                                ui.label(
                                                    RichText::new(format!("Pecahan: {frac}"))
                                                        .size(13.0)
                                                        .strong()
                                                        .color(pal.orange),
                                                );
                                            });
                                    },
                                );
                            }
                        });

                        if self.show_prog
                            && val.fract().abs() < 1e-11
                            && val.abs() <= (i64::MAX as f64)
                        {
                            let iv = val.round() as i64;
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(format!("HEX: 0x{iv:X}   |   BIN: {iv:b}"))
                                    .monospace()
                                    .size(12.0)
                                    .color(pal.mint),
                            );
                        }
                    }
                    Ok(_) => {
                        ui.label(RichText::new("Tak terhingga").size(14.0).color(pal.orange));
                    }
                    Err(e) => {
                        let msg = self.calc_error.as_deref().unwrap_or(&e);
                        ui.label(RichText::new(msg).size(12.5).color(pal.muted));
                    }
                }
            });

        ui.add_space(8.0);

        // Toggle bar Sci / Programmer / Plot langsung
        ui.horizontal(|ui| {
            if pill_btn(
                ui,
                if self.show_sci { "Ilmiah: On" } else { "Ilmiah: Off" },
                if self.show_sci { pal.blue } else { pal.card_alt },
                if self.show_sci { Color32::WHITE } else { pal.text },
                None,
            )
            .clicked()
            {
                self.show_sci = !self.show_sci;
            }
            if pill_btn(
                ui,
                "BIN/HEX",
                if self.show_prog { pal.mint } else { pal.card_alt },
                if self.show_prog { Color32::WHITE } else { pal.text },
                None,
            )
            .clicked()
            {
                self.show_prog = !self.show_prog;
            }
            if !self.calc_input.trim().is_empty()
                && pill_btn(ui, "Plot ke Grafik", pal.orange, Color32::WHITE, None).clicked()
            {
                let expr = self.calc_input.clone();
                self.funcs.push(GraphFunc {
                    expr,
                    visible: true,
                    color_idx: self.funcs.len(),
                });
                self.tab = Tab::Graph;
                self.graph_reveal_gen += 1;
                self.save_state();
            }
        });

        ui.add_space(8.0);

        // Tombol Ilmiah ringkas (2 baris)
        if self.show_sci {
            let sci_rows = [
                [
                    ("sin(", "sin("),
                    ("cos(", "cos("),
                    ("tan(", "tan("),
                    ("√", "sqrt("),
                    ("^", "^"),
                    ("x²", "^2"),
                ],
                [
                    ("ln(", "ln("),
                    ("log(", "log("),
                    ("(", "("),
                    (")", ")"),
                    ("π", "pi"),
                    ("Ans", "ans"),
                ],
            ];
            for row in sci_rows {
                let w = ((ui.available_width() - 25.0) / 6.0).max(36.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    for (lbl, ins) in row {
                        if key_btn(ui, lbl, w, 32.0, pal.card_alt, pal.text).clicked() {
                            self.calc_input.push_str(ins);
                        }
                    }
                });
                ui.add_space(5.0);
            }
        }

        // Keypad utama 5 kolom (ramah sentuhan HP)
        let key_rows = [
            [
                ("7", KeyAct::Insert("7"), KeyKind::Num),
                ("8", KeyAct::Insert("8"), KeyKind::Num),
                ("9", KeyAct::Insert("9"), KeyKind::Num),
                ("÷", KeyAct::Insert("/"), KeyKind::Op),
                ("⌫", KeyAct::Back, KeyKind::Warn),
            ],
            [
                ("4", KeyAct::Insert("4"), KeyKind::Num),
                ("5", KeyAct::Insert("5"), KeyKind::Num),
                ("6", KeyAct::Insert("6"), KeyKind::Num),
                ("×", KeyAct::Insert("*"), KeyKind::Op),
                ("C", KeyAct::Clear, KeyKind::Warn),
            ],
            [
                ("1", KeyAct::Insert("1"), KeyKind::Num),
                ("2", KeyAct::Insert("2"), KeyKind::Num),
                ("3", KeyAct::Insert("3"), KeyKind::Num),
                ("−", KeyAct::Insert("-"), KeyKind::Op),
                ("%", KeyAct::Insert("%"), KeyKind::Op),
            ],
            [
                ("0", KeyAct::Insert("0"), KeyKind::Num),
                (".", KeyAct::Insert("."), KeyKind::Num),
                ("/", KeyAct::Insert("/"), KeyKind::Op),
                ("+", KeyAct::Insert("+"), KeyKind::Op),
                ("=", KeyAct::Eval, KeyKind::Accent),
            ],
        ];

        for row in key_rows {
            let w = ((ui.available_width() - 24.0) / 5.0).max(40.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for (lbl, act, kind) in row {
                    let (bg, fg) = match kind {
                        KeyKind::Num => (pal.card, pal.text),
                        KeyKind::Op => (pal.card_alt, pal.blue),
                        KeyKind::Warn => (pal.card_alt, pal.orange),
                        KeyKind::Accent => (pal.blue, Color32::WHITE),
                    };
                    if key_btn(ui, lbl, w, 46.0, bg, fg).clicked() {
                        match act {
                            KeyAct::Insert(s) => self.calc_input.push_str(s),
                            KeyAct::Back => {
                                self.calc_input.pop();
                            }
                            KeyAct::Clear => {
                                self.calc_input.clear();
                                self.calc_error = None;
                            }
                            KeyAct::Eval => self.commit_calc(),
                        }
                    }
                }
            });
            ui.add_space(6.0);
        }

        // Riwayat Perhitungan
        if !self.history.is_empty() {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Riwayat").size(13.0).strong().color(pal.muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if pill_btn(ui, "Bersihkan", pal.card_alt, pal.muted, None).clicked() {
                        self.history.clear();
                        self.save_state();
                    }
                });
            });
            ui.add_space(4.0);
            let mut pick_expr: Option<String> = None;
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for h in &self.history {
                        let row_resp = egui::Frame::NONE
                            .fill(pal.card)
                            .stroke(Stroke::new(1.0, pal.border))
                            .corner_radius(12)
                            .inner_margin(Margin::symmetric(12, 8))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(&h.expr).size(13.0).color(pal.muted));
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            let frac_note = h
                                                .frac
                                                .as_ref()
                                                .map(|f| format!(" ({f})"))
                                                .unwrap_or_default();
                                            ui.label(
                                                RichText::new(format!("= {}{}", h.result, frac_note))
                                                    .size(14.0)
                                                    .strong()
                                                    .color(pal.text),
                                            );
                                        },
                                    );
                                });
                            });
                        if ui
                            .interact(
                                row_resp.response.rect,
                                ui.id().with(("hist", &h.expr, &h.result)),
                                Sense::click(),
                            )
                            .clicked()
                        {
                            pick_expr = Some(h.expr.clone());
                        }
                        ui.add_space(5.0);
                    }
                });
            if let Some(e) = pick_expr {
                self.calc_input = e;
            }
        }
    }

    // ==================== TAB 2: GRAFIK INTERAKTIF ====================
    fn render_graph_tab(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        // Bar preset & kontrol cepat
        ui.horizontal_wrapped(|ui| {
            if pill_btn(ui, "Parabola+Sin", pal.card_alt, pal.text, Some(pal.border)).clicked() {
                self.funcs = vec![
                    GraphFunc {
                        expr: "y = x^2 - 4".into(),
                        visible: true,
                        color_idx: 0,
                    },
                    GraphFunc {
                        expr: "y = sin(x)".into(),
                        visible: true,
                        color_idx: 1,
                    },
                ];
                self.anim_playing = false;
                self.reset_plot_bounds = true;
                self.graph_reveal_gen += 1;
                self.save_state();
            }
            if pill_btn(ui, "Lingkaran", pal.card_alt, pal.text, Some(pal.border)).clicked() {
                self.funcs = vec![GraphFunc {
                    expr: "(x - 0)^2 + (y - 0)^2 = 9".into(),
                    visible: true,
                    color_idx: 0,
                }];
                self.reset_plot_bounds = true;
                self.graph_reveal_gen += 1;
                self.save_state();
            }
            if pill_btn(ui, "Gelombang", pal.card_alt, pal.text, Some(pal.border)).clicked() {
                self.funcs = vec![
                    GraphFunc {
                        expr: "y = a*sin(x + t)".into(),
                        visible: true,
                        color_idx: 0,
                    },
                    GraphFunc {
                        expr: "y = 0.5*cos(2*x - t)".into(),
                        visible: true,
                        color_idx: 1,
                    },
                ];
                self.param_a = 1.5;
                self.anim_playing = true;
                self.reset_plot_bounds = true;
                self.graph_reveal_gen += 1;
                self.save_state();
            }
            if pill_btn(ui, "Hati", pal.card_alt, pal.pink, Some(pal.border)).clicked() {
                self.funcs = vec![GraphFunc {
                    expr: "(x^2 + y^2 - 1)^3 - x^2*y^3 = 0".into(),
                    visible: true,
                    color_idx: 3,
                }];
                self.anim_playing = false;
                self.reset_plot_bounds = true;
                self.graph_reveal_gen += 1;
                self.save_state();
            }
            if pill_btn(
                ui,
                if self.anim_playing { "Pause" } else { "Play" },
                if self.anim_playing { pal.orange } else { pal.blue },
                Color32::WHITE,
                None,
            )
            .clicked()
            {
                self.anim_playing = !self.anim_playing;
            }
            if pill_btn(ui, "Reset", pal.card_alt, pal.muted, Some(pal.border)).clicked() {
                self.reset_plot_bounds = true;
            }
            if pill_btn(
                ui,
                if self.show_keypoints { "Titik: On" } else { "Titik: Off" },
                if self.show_keypoints { pal.mint } else { pal.card_alt },
                if self.show_keypoints { Color32::WHITE } else { pal.muted },
                None,
            )
            .clicked()
            {
                self.show_keypoints = !self.show_keypoints;
            }
        });

        ui.add_space(6.0);

        // Daftar rumus fungsi (bisa tambah/edit/toggle)
        let mut remove_idx: Option<usize> = None;
        let mut edited = false;
        let mut add_func = false;

        egui::Frame::NONE
            .fill(pal.card)
            .stroke(Stroke::new(1.0, pal.border))
            .corner_radius(14)
            .inner_margin(Margin::symmetric(10, 8))
            .show(ui, |ui| {
                for idx in 0..self.funcs.len() {
                    let c = pal.curve_color(self.funcs[idx].color_idx);
                    ui.horizontal(|ui| {
                        let vis_lbl = if self.funcs[idx].visible { "●" } else { "○" };
                        if ui
                            .add(
                                egui::Button::new(RichText::new(vis_lbl).size(16.0).color(c))
                                    .frame(false),
                            )
                            .clicked()
                        {
                            self.funcs[idx].visible = !self.funcs[idx].visible;
                            self.graph_reveal_gen += 1;
                            edited = true;
                        }

                        let te = ui.add(
                            egui::TextEdit::singleline(&mut self.funcs[idx].expr)
                                .font(egui::FontId::monospace(13.5))
                                .text_color(pal.text)
                                .frame(egui::Frame::NONE)
                                .background_color(Color32::TRANSPARENT)
                                .hint_text("Contoh: x^2 - 4 atau (x-1)^2 + y^2 = 4")
                                .desired_width((ui.available_width() - 34.0).max(80.0)),
                        );
                        if te.changed() {
                            edited = true;
                        }

                        if self.funcs.len() > 1
                            && ui
                                .add(
                                    egui::Button::new(RichText::new("x").color(pal.muted))
                                        .frame(false),
                                )
                                .clicked()
                        {
                            remove_idx = Some(idx);
                        }
                    });
                }

                ui.horizontal(|ui| {
                    if self.funcs.len() < 4
                        && pill_btn(ui, "+ Tambah Rumus", pal.card_alt, pal.blue, None).clicked()
                    {
                        add_func = true;
                    }
                    if let Some([cx, cy]) = self.last_cursor_coord {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("({cx:.2}, {cy:.2})"))
                                    .monospace()
                                    .size(11.5)
                                    .color(pal.muted),
                            );
                        });
                    }
                });
            });

        if let Some(ri) = remove_idx {
            self.funcs.remove(ri);
            edited = true;
        }
        if add_func {
            self.funcs.push(GraphFunc {
                expr: "y = x".into(),
                visible: true,
                color_idx: self.funcs.len(),
            });
            self.graph_reveal_gen += 1;
            edited = true;
        }
        if edited {
            self.save_state();
        }

        // Slider Parameter a & b jika dipakai di rumus
        let uses_a = self.funcs.iter().any(|f| f.visible && uses_var(&f.expr, 'a'));
        let uses_b = self.funcs.iter().any(|f| f.visible && uses_var(&f.expr, 'b'));
        if uses_a || uses_b {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if uses_a {
                    ui.add(egui::Slider::new(&mut self.param_a, -5.0..=5.0).text("a"));
                }
                if uses_b {
                    ui.add(egui::Slider::new(&mut self.param_b, -5.0..=5.0).text("b"));
                }
            });
        }

        ui.add_space(6.0);

        // Animasi sapuan kurva mulus saat ganti preset / tab
        let reveal_t = ui.ctx().animate_value_with_time(
            egui::Id::new(("kaunto_reveal", self.graph_reveal_gen)),
            1.0,
            0.45,
        );
        // Paksa target naik dari 0 -> 1 saat generasi baru:
        let reveal_progress = if reveal_t < 0.05 { 0.05 } else { reveal_t };

        // --- Kanvas Plot ---
        let mut keypoints_screen: Vec<(Pos2, Color32, String)> = Vec::new();
        let mut hovered_coord: Option<[f64; 2]> = None;

        let plot_h = (ui.available_height() - 6.0).max(240.0);
        let plot_frame = egui::Frame::NONE
            .fill(pal.plot_bg)
            .stroke(Stroke::new(1.1, pal.border))
            .corner_radius(16);

        let plot_resp = plot_frame.show(ui, |ui| {
            let plot = Plot::new("kaunto_plot")
                .height(plot_h)
                .show_background(false)
                .default_x_bounds(-5.0, 5.0)
                .default_y_bounds(-5.0, 5.0)
                .include_x(0.0)
                .include_y(0.0)
                .data_aspect(1.0);

            plot.show(ui, |plot_ui| {
                if self.reset_plot_bounds {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max([-5.0, -5.0], [5.0, 5.0]));
                    self.reset_plot_bounds = false;
                }

                let bounds = plot_ui.plot_bounds();
                let x_min = bounds.min()[0];
                let x_max = bounds.max()[0];
                let y_min = bounds.min()[1];
                let y_max = bounds.max()[1];
                let y_span = (y_max - y_min).abs().max(1e-6);

                if let Some(pt) = plot_ui.pointer_coordinate() {
                    hovered_coord = Some([pt.x, pt.y]);
                }

                // Evaluasi & gambar tiap fungsi
                let mut explicit_funcs: Vec<(usize, String, Color32)> = Vec::new();

                for (idx, f) in self.funcs.iter().enumerate() {
                    if !f.visible || f.expr.trim().is_empty() {
                        continue;
                    }
                    let color = pal.curve_color(f.color_idx);
                    let parsed = parse_graph_equation(&f.expr);

                    match parsed {
                        GraphEq::Explicit(rhs) => {
                            explicit_funcs.push((idx, rhs.clone(), color));
                            let samples = 360;
                            let draw_x_max = x_min + (x_max - x_min) * (reveal_progress as f64);
                            let mut segments: Vec<Vec<[f64; 2]>> = Vec::new();
                            let mut current: Vec<[f64; 2]> = Vec::new();
                            let mut prev_y: Option<f64> = None;

                            for i in 0..=samples {
                                let frac = i as f64 / samples as f64;
                                let x = x_min + (draw_x_max - x_min) * frac;
                                let vars = EvalVars {
                                    x,
                                    y: 0.0,
                                    a: self.param_a,
                                    b: self.param_b,
                                    t: self.anim_phase,
                                    ans: self.calc_ans,
                                    angle: self.angle_mode,
                                };
                                let val = eval_expression(&rhs, &vars).ok().filter(|v| v.is_finite());
                                match (val, prev_y) {
                                    (Some(y), Some(py)) if (y - py).abs() > 12.0 * y_span => {
                                        if current.len() >= 2 {
                                            segments.push(std::mem::take(&mut current));
                                        } else {
                                            current.clear();
                                        }
                                        current.push([x, y]);
                                        prev_y = Some(y);
                                    }
                                    (Some(y), _) => {
                                        current.push([x, y]);
                                        prev_y = Some(y);
                                    }
                                    (None, _) => {
                                        if current.len() >= 2 {
                                            segments.push(std::mem::take(&mut current));
                                        } else {
                                            current.clear();
                                        }
                                        prev_y = None;
                                    }
                                }
                            }
                            if current.len() >= 2 {
                                segments.push(current);
                            }

                            for (seg_i, pts) in segments.into_iter().enumerate() {
                                let line = Line::new(
                                    format!("f{}", idx + 1),
                                    PlotPoints::from(pts),
                                )
                                .id(("exp", idx, seg_i))
                                .color(color)
                                .width(2.5);
                                plot_ui.line(line);
                            }
                        }
                        GraphEq::Implicit(diff_expr) => {
                            let polylines = marching_squares(
                                &diff_expr,
                                x_min,
                                x_max,
                                y_min,
                                y_max,
                                self.param_a,
                                self.param_b,
                                self.anim_phase,
                                self.calc_ans,
                                self.angle_mode,
                            );
                            for (seg_i, pts) in polylines.into_iter().enumerate() {
                                let line = Line::new(
                                    format!("imp{}", idx + 1),
                                    PlotPoints::from(pts),
                                )
                                .id(("imp", idx, seg_i))
                                .color(color)
                                .width(2.5);
                                plot_ui.line(line);
                            }
                        }
                    }
                }

                // Deteksi otomatis Titik Potong X, Puncak/Lembah, dan Potong Kurva
                if self.show_keypoints && !explicit_funcs.is_empty() {
                    let mut raw_kps: Vec<(f64, f64, Color32, String)> = Vec::new();
                    for (_, rhs, color) in &explicit_funcs {
                        let kps = detect_explicit_keypoints(
                            rhs,
                            x_min,
                            x_max,
                            y_span,
                            self.param_a,
                            self.param_b,
                            self.anim_phase,
                            self.calc_ans,
                            self.angle_mode,
                        );
                        for (kx, ky, lbl) in kps {
                            if ky >= y_min && ky <= y_max {
                                raw_kps.push((kx, ky, *color, lbl));
                            }
                        }
                    }

                    // Titik potong antar 2 kurva pertama yang aktif
                    if explicit_funcs.len() >= 2 {
                        let (_, rhs1, _) = &explicit_funcs[0];
                        let (_, rhs2, _) = &explicit_funcs[1];
                        let inters = detect_intersections(
                            rhs1,
                            rhs2,
                            x_min,
                            x_max,
                            y_span,
                            self.param_a,
                            self.param_b,
                            self.anim_phase,
                            self.calc_ans,
                            self.angle_mode,
                        );
                        for (ix, iy) in inters {
                            if iy >= y_min && iy <= y_max {
                                raw_kps.push((
                                    ix,
                                    iy,
                                    pal.mint,
                                    format!("Potong ({}, {})", fmt_short(ix), fmt_short(iy)),
                                ));
                            }
                        }
                    }

                    // Filter jarak layar supaya label tidak saling bertumpukan
                    for (kx, ky, col, lbl) in raw_kps.into_iter().take(12) {
                        let sp = plot_ui.screen_from_plot(PlotPoint::new(kx, ky));
                        let too_close = keypoints_screen
                            .iter()
                            .any(|(prev_p, _, _)| prev_p.distance(sp) < 42.0);
                        if !too_close {
                            keypoints_screen.push((sp, col, lbl));
                        }
                    }
                }
            })
        });

        if hovered_coord.is_some() {
            self.last_cursor_coord = hovered_coord;
        }

        // Gambar titik menyala & label rapi di atas kanvas plot
        let plot_clip = plot_resp.inner.response.rect;
        let p = ui.painter().with_clip_rect(plot_clip);
        for (sp, col, lbl) in keypoints_screen.into_iter().take(6) {
            p.circle_filled(sp, 5.5, col);
            p.circle_stroke(sp, 5.5, Stroke::new(1.8, Color32::WHITE));

            let font = egui::FontId::proportional(11.0);
            let galley = p.layout_no_wrap(lbl, font, pal.text);
            let pad = Vec2::new(7.0, 3.0);
            let box_size = galley.size() + pad * 2.0;
            let mut box_pos = Pos2::new(sp.x - box_size.x * 0.5, sp.y - box_size.y - 9.0);
            if box_pos.y < plot_clip.top() + 4.0 {
                box_pos.y = sp.y + 9.0;
            }
            box_pos.x = box_pos
                .x
                .clamp(plot_clip.left() + 4.0, (plot_clip.right() - box_size.x - 4.0).max(plot_clip.left() + 4.0));

            let badge_rect = Rect::from_min_size(box_pos, box_size);
            p.rect_filled(
                badge_rect,
                CornerRadius::same(7),
                Color32::from_rgba_unmultiplied(pal.card.r(), pal.card.g(), pal.card.b(), 230),
            );
            p.rect_stroke(
                badge_rect,
                CornerRadius::same(7),
                Stroke::new(1.0, col),
                egui::StrokeKind::Inside,
            );
            p.galley(box_pos + pad, galley, pal.text);
        }
    }

    // ==================== TAB 3: PERSEN VISUAL ====================
    fn render_percent_tab(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        ui.horizontal_wrapped(|ui| {
            for (mode, lbl) in [
                (PercentMode::PartOf, "X% dari Y"),
                (PercentMode::Change, "Naik / Turun %"),
                (PercentMode::Ratio, "A berapa % dari B"),
            ] {
                let active = self.pct_mode == mode;
                if pill_btn(
                    ui,
                    lbl,
                    if active { pal.blue } else { pal.card_alt },
                    if active { Color32::WHITE } else { pal.text },
                    None,
                )
                .clicked()
                {
                    self.pct_mode = mode;
                }
            }
        });

        ui.add_space(10.0);

        // Input angka
        egui::Frame::NONE
            .fill(pal.card)
            .stroke(Stroke::new(1.0, pal.border))
            .corner_radius(16)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                let (lbl1, lbl2) = match self.pct_mode {
                    PercentMode::PartOf => ("Persentase (%)", "Nilai Total"),
                    PercentMode::Change => ("Nilai Awal (A)", "Nilai Akhir (B)"),
                    PercentMode::Ratio => ("Bagian (A)", "Keseluruhan (B)"),
                };
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(lbl1).size(12.0).color(pal.muted));
                        ui.add_sized(
                            [130.0, 32.0],
                            egui::TextEdit::singleline(&mut self.pct_x_str),
                        );
                    });
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(lbl2).size(12.0).color(pal.muted));
                        ui.add_sized(
                            [150.0, 32.0],
                            egui::TextEdit::singleline(&mut self.pct_y_str),
                        );
                    });
                });

                if self.pct_mode == PercentMode::PartOf {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Pajak tambahan (%):").size(12.0).color(pal.muted));
                        ui.add_sized(
                            [70.0, 28.0],
                            egui::TextEdit::singleline(&mut self.pct_tax_str),
                        );
                        for quick in [10, 25, 50, 75] {
                            if pill_btn(
                                ui,
                                &format!("{quick}%"),
                                pal.card_alt,
                                pal.blue,
                                None,
                            )
                            .clicked()
                            {
                                self.pct_x_str = quick.to_string();
                            }
                        }
                    });
                }
            });

        ui.add_space(10.0);

        let a = self.pct_x_str.trim().parse::<f64>().unwrap_or(0.0);
        let b = self.pct_y_str.trim().parse::<f64>().unwrap_or(0.0);
        let tax = self.pct_tax_str.trim().parse::<f64>().unwrap_or(0.0);

        let (ratio, title_res, detail_a, detail_b) = match self.pct_mode {
            PercentMode::PartOf => {
                let pot = b * (a / 100.0);
                let after_disc = b - pot;
                let tax_amt = after_disc * (tax / 100.0);
                let final_val = after_disc + tax_amt;
                (
                    (a / 100.0).clamp(0.0, 1.0) as f32,
                    format!("{}% dari {} = {}", format_num(a), format_num(b), format_num(pot)),
                    format!("Sisa setelah dikurangi: {}", format_num(after_disc)),
                    if tax.abs() > 1e-9 {
                        format!("Akhir (+{}% pajak): {}", format_num(tax), format_num(final_val))
                    } else {
                        format!("Ditambah {}%: {}", format_num(a), format_num(b + pot))
                    },
                )
            }
            PercentMode::Change => {
                let diff = b - a;
                let pct = if a.abs() > 1e-12 { (diff / a) * 100.0 } else { 0.0 };
                let dir = if diff >= 0.0 { "Naik" } else { "Turun" };
                (
                    (pct.abs() / 100.0).clamp(0.0, 1.0) as f32,
                    format!("{dir} {:.2}%", pct.abs()),
                    format!("Selisih nilai: {}{}", if diff >= 0.0 { "+" } else { "" }, format_num(diff)),
                    format!("Rasio akhir/awal: {:.3}x", if a.abs() > 1e-12 { b / a } else { 0.0 }),
                )
            }
            PercentMode::Ratio => {
                let pct = if b.abs() > 1e-12 { (a / b) * 100.0 } else { 0.0 };
                (
                    (pct / 100.0).clamp(0.0, 1.0) as f32,
                    format!("{} adalah {:.2}% dari {}", format_num(a), pct, format_num(b)),
                    format!("Sisa porsi: {:.2}% ({})", (100.0 - pct).max(0.0), format_num((b - a).max(0.0))),
                    format!("Pecahan mendekati: {}", to_fraction(pct / 100.0).unwrap_or_else(|| "-".into())),
                )
            }
        };

        // Animasi sweep Donat & Batang Proporsi
        let anim_ratio = ui.ctx().animate_value_with_time(
            egui::Id::new("kaunto_pct_donut"),
            ratio,
            0.45,
        );

        egui::Frame::NONE
            .fill(pal.card)
            .stroke(Stroke::new(1.0, pal.border))
            .corner_radius(18)
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    let (donut_rect, _) = ui.allocate_exact_size(Vec2::splat(168.0), Sense::hover());
                    let p = ui.painter();
                    let center = donut_rect.center();
                    let r = 64.0;
                    let stroke_w = 20.0;

                    // Cincin latar
                    draw_arc(p, center, r, 0.0, std::f32::consts::TAU, stroke_w, pal.card_alt);
                    // Cincin isi animasi
                    let sweep = anim_ratio.clamp(0.0, 1.0) * std::f32::consts::TAU;
                    let start = -std::f32::consts::FRAC_PI_2;
                    let active_col = match self.pct_mode {
                        PercentMode::PartOf => pal.blue,
                        PercentMode::Change => pal.orange,
                        PercentMode::Ratio => pal.mint,
                    };
                    if sweep > 0.01 {
                        draw_arc(p, center, r, start, start + sweep, stroke_w, active_col);
                    }
                    p.text(
                        center,
                        Align2::CENTER_CENTER,
                        format!("{:.1}%", anim_ratio * 100.0),
                        egui::FontId::proportional(24.0),
                        pal.text,
                    );

                    ui.add_space(10.0);
                    ui.label(RichText::new(title_res).size(17.0).strong().color(active_col));
                    ui.add_space(6.0);

                    // Batang proporsi animasi
                    let (bar_rect, _) = ui.allocate_exact_size(
                        Vec2::new((ui.available_width() - 16.0).max(120.0), 14.0),
                        Sense::hover(),
                    );
                    let p = ui.painter();
                    p.rect_filled(bar_rect, CornerRadius::same(7), pal.card_alt);
                    let fill_w = bar_rect.width() * anim_ratio.clamp(0.0, 1.0);
                    if fill_w > 2.0 {
                        p.rect_filled(
                            Rect::from_min_size(bar_rect.min, Vec2::new(fill_w, bar_rect.height())),
                            CornerRadius::same(7),
                            active_col,
                        );
                    }

                    ui.add_space(10.0);
                    ui.label(RichText::new(detail_a).size(13.5).color(pal.text));
                    ui.label(RichText::new(detail_b).size(13.0).color(pal.muted));
                });
            });
    }

    // ==================== TAB 4: TABEL NILAI (X, Y) ====================
    fn render_table_tab(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        egui::Frame::NONE
            .fill(pal.card)
            .stroke(Stroke::new(1.0, pal.border))
            .corner_radius(14)
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Mulai x:").size(13.0).color(pal.muted));
                    ui.add_sized([65.0, 28.0], egui::TextEdit::singleline(&mut self.table_start_str));
                    ui.add_space(8.0);
                    ui.label(RichText::new("Langkah:").size(13.0).color(pal.muted));
                    ui.add_sized([65.0, 28.0], egui::TextEdit::singleline(&mut self.table_step_str));
                });
            });

        ui.add_space(8.0);

        let start = self.table_start_str.trim().parse::<f64>().unwrap_or(-3.0);
        let step = self
            .table_step_str
            .trim()
            .parse::<f64>()
            .unwrap_or(0.5)
            .abs()
            .max(0.01);

        let active_exp: Vec<(usize, String, Color32)> = self
            .funcs
            .iter()
            .enumerate()
            .filter(|(_, f)| f.visible)
            .filter_map(|(i, f)| match parse_graph_equation(&f.expr) {
                GraphEq::Explicit(rhs) => Some((i, rhs, pal.curve_color(f.color_idx))),
                GraphEq::Implicit(_) => None,
            })
            .collect();

        if active_exp.is_empty() {
            ui.label(
                RichText::new("Aktifkan fungsi y = f(x) di tab Grafik untuk melihat tabel nilainya.")
                    .color(pal.muted),
            );
            return;
        }

        egui::Frame::NONE
            .fill(pal.card)
            .stroke(Stroke::new(1.0, pal.border))
            .corner_radius(14)
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Grid::new("kaunto_table_grid")
                            .striped(true)
                            .min_col_width(72.0)
                            .spacing([12.0, 8.0])
                            .show(ui, |ui| {
                                ui.label(RichText::new("x").strong().color(pal.text));
                                for (idx, rhs, col) in &active_exp {
                                    ui.label(
                                        RichText::new(format!("f{}: {}", idx + 1, rhs))
                                            .strong()
                                            .color(*col),
                                    );
                                }
                                ui.end_row();

                                for row in 0..=20 {
                                    let x = start + (row as f64) * step;
                                    ui.label(RichText::new(fmt_short(x)).monospace().color(pal.text));
                                    for (_, rhs, _) in &active_exp {
                                        let vars = EvalVars {
                                            x,
                                            y: 0.0,
                                            a: self.param_a,
                                            b: self.param_b,
                                            t: self.anim_phase,
                                            ans: self.calc_ans,
                                            angle: self.angle_mode,
                                        };
                                        let txt = match eval_expression(rhs, &vars) {
                                            Ok(v) if v.is_finite() => fmt_short(v),
                                            _ => "—".into(),
                                        };
                                        ui.label(RichText::new(txt).monospace().color(pal.muted));
                                    }
                                    ui.end_row();
                                }
                            });
                    });
            });
    }
}

#[derive(Clone, Copy)]
enum KeyAct {
    Insert(&'static str),
    Back,
    Clear,
    Eval,
}

#[derive(Clone, Copy)]
enum KeyKind {
    Num,
    Op,
    Warn,
    Accent,
}

// --- Helper UI ---
fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 { ((x as f32) + ((y as f32) - (x as f32)) * t).round() as u8 };
    Color32::from_rgba_unmultiplied(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()), 255)
}

fn apply_animated_visuals(ctx: &egui::Context, pal: &Palette, dark: bool) {
    let mut vis = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    vis.panel_fill = pal.bg;
    vis.window_fill = pal.card;
    vis.extreme_bg_color = pal.plot_bg;
    vis.faint_bg_color = pal.card_alt;
    vis.widgets.noninteractive.bg_fill = pal.card;
    vis.widgets.noninteractive.bg_stroke = Stroke::new(1.0, pal.border);
    vis.widgets.noninteractive.fg_stroke = Stroke::new(1.0, pal.muted);
    vis.widgets.inactive.bg_fill = pal.card_alt;
    vis.widgets.inactive.fg_stroke = Stroke::new(1.0, pal.text);
    vis.selection.bg_fill = Color32::from_rgba_unmultiplied(pal.blue.r(), pal.blue.g(), pal.blue.b(), 80);
    vis.selection.stroke = Stroke::new(1.0, pal.blue);
    ctx.set_visuals(vis);
}

fn pill_btn(
    ui: &mut egui::Ui,
    label: &str,
    fill: Color32,
    text_color: Color32,
    border: Option<Color32>,
) -> egui::Response {
    let stroke = border.map(|c| Stroke::new(1.0, c)).unwrap_or(Stroke::NONE);
    ui.add(
        egui::Button::new(RichText::new(label).size(12.5).strong().color(text_color))
            .fill(fill)
            .stroke(stroke)
            .corner_radius(12)
            .min_size(Vec2::new(0.0, 28.0)),
    )
}

fn key_btn(
    ui: &mut egui::Ui,
    label: &str,
    w: f32,
    h: f32,
    fill: Color32,
    text_color: Color32,
) -> egui::Response {
    ui.add_sized(
        [w, h],
        egui::Button::new(RichText::new(label).size(16.5).strong().color(text_color))
            .fill(fill)
            .stroke(Stroke::NONE)
            .corner_radius(13),
    )
}

fn draw_kaunto_logo(ui: &mut egui::Ui, size: f32, pal: &Palette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(8), pal.card_alt);
    let l = rect.left() + 4.0;
    let r = rect.right() - 4.0;
    let cy = rect.center().y + 1.0;
    let mut prev: Option<Pos2> = None;
    for i in 0..=14 {
        let t = i as f32 / 14.0;
        let x = l + (r - l) * t;
        let y = cy - (t * std::f32::consts::TAU).sin() * (size * 0.25);
        let cur = Pos2::new(x, y);
        if let Some(pr) = prev {
            p.line_segment([pr, cur], Stroke::new(2.2, pal.blue));
        }
        prev = Some(cur);
    }
    p.circle_filled(Pos2::new(rect.center().x, cy), 2.5, pal.orange);
}

fn draw_arc(
    p: &egui::Painter,
    center: Pos2,
    radius: f32,
    start_angle: f32,
    end_angle: f32,
    thickness: f32,
    color: Color32,
) {
    let steps = 64;
    let mut prev: Option<Pos2> = None;
    for i in 0..=steps {
        let ang = start_angle + (end_angle - start_angle) * (i as f32 / steps as f32);
        let pt = Pos2::new(center.x + radius * ang.cos(), center.y + radius * ang.sin());
        if let Some(pr) = prev {
            p.line_segment([pr, pt], Stroke::new(thickness, color));
        }
        prev = Some(pt);
    }
}

// --- Parser & Evaluator Matematika Murni Rust ---
#[derive(Clone)]
struct EvalVars {
    x: f64,
    y: f64,
    a: f64,
    b: f64,
    t: f64,
    ans: f64,
    angle: AngleMode,
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    Percent,
    Bang,
    LParen,
    RParen,
    Comma,
}

fn tokenize(input: &str) -> Result<Vec<Tok>, String> {
    let mut toks = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || c == '.' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            if i < chars.len() && (chars[i] == 'e' || chars[i] == 'E') {
                let save = i;
                i += 1;
                if i < chars.len() && (chars[i] == '+' || chars[i] == '-') {
                    i += 1;
                }
                if i < chars.len() && chars[i].is_ascii_digit() {
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                } else {
                    i = save;
                }
            }
            let s: String = chars[start..i].iter().collect();
            let v = s.parse::<f64>().map_err(|_| format!("Angka tidak valid: {s}"))?;
            toks.push(Tok::Num(v));
            continue;
        }
        if c == 'π' {
            toks.push(Tok::Ident("pi".into()));
            i += 1;
            continue;
        }
        if c.is_ascii_alphabetic() {
            let rest: String = chars[i..].iter().collect();
            let rest_low = rest.to_ascii_lowercase();
            let known = [
                "asin", "acos", "atan", "sinh", "cosh", "tanh", "sqrt", "cbrt", "floor", "ceil",
                "round", "sin", "cos", "tan", "abs", "log", "exp", "min", "max", "ans", "ln", "pi",
            ];
            if let Some(&kw) = known.iter().find(|&&k| rest_low.starts_with(k)) {
                toks.push(Tok::Ident(kw.to_string()));
                i += kw.len();
            } else {
                toks.push(Tok::Ident(c.to_ascii_lowercase().to_string()));
                i += 1;
            }
            continue;
        }
        match c {
            '+' => toks.push(Tok::Plus),
            '-' | '−' => toks.push(Tok::Minus),
            '*' | '×' => toks.push(Tok::Star),
            '/' | '÷' => toks.push(Tok::Slash),
            '^' => toks.push(Tok::Caret),
            '%' => toks.push(Tok::Percent),
            '!' => toks.push(Tok::Bang),
            '(' => toks.push(Tok::LParen),
            ')' => toks.push(Tok::RParen),
            ',' => toks.push(Tok::Comma),
            _ => return Err(format!("Karakter tidak dikenal: '{c}'")),
        }
        i += 1;
    }
    Ok(toks)
}

struct Parser<'a> {
    toks: Vec<Tok>,
    pos: usize,
    vars: &'a EvalVars,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn parse_expr(&mut self) -> Result<f64, String> {
        let mut left = self.parse_term()?;
        while let Some(tok) = self.peek() {
            match tok {
                Tok::Plus => {
                    self.next();
                    left += self.parse_term()?;
                }
                Tok::Minus => {
                    self.next();
                    left -= self.parse_term()?;
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<f64, String> {
        let mut left = self.parse_unary()?;
        while let Some(tok) = self.peek() {
            match tok {
                Tok::Star => {
                    self.next();
                    left *= self.parse_unary()?;
                }
                Tok::Slash => {
                    self.next();
                    let r = self.parse_unary()?;
                    left /= r;
                }
                Tok::Num(_) | Tok::Ident(_) | Tok::LParen => {
                    left *= self.parse_unary()?;
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<f64, String> {
        match self.peek() {
            Some(Tok::Plus) => {
                self.next();
                self.parse_unary()
            }
            Some(Tok::Minus) => {
                self.next();
                Ok(-self.parse_unary()?)
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<f64, String> {
        let base = self.parse_postfix()?;
        if matches!(self.peek(), Some(Tok::Caret)) {
            self.next();
            let exp = self.parse_unary()?;
            Ok(base.powf(exp))
        } else {
            Ok(base)
        }
    }

    fn parse_postfix(&mut self) -> Result<f64, String> {
        let mut v = self.parse_primary()?;
        while let Some(tok) = self.peek() {
            match tok {
                Tok::Percent => {
                    self.next();
                    v /= 100.0;
                }
                Tok::Bang => {
                    self.next();
                    if v < 0.0 || v > 170.0 || (v - v.round()).abs() > 1e-9 {
                        return Err("Faktorial butuh bilangan bulat 0..170".into());
                    }
                    let n = v.round() as u64;
                    let mut acc = 1.0_f64;
                    for k in 2..=n {
                        acc *= k as f64;
                    }
                    v = acc;
                }
                _ => break,
            }
        }
        Ok(v)
    }

    fn parse_primary(&mut self) -> Result<f64, String> {
        match self.next() {
            Some(Tok::Num(n)) => Ok(n),
            Some(Tok::LParen) => {
                let v = self.parse_expr()?;
                if !matches!(self.next(), Some(Tok::RParen)) {
                    return Err("Kurung tutup ')' kurang".into());
                }
                Ok(v)
            }
            Some(Tok::Ident(name)) => {
                if is_func(&name) {
                    let args = if matches!(self.peek(), Some(Tok::LParen)) {
                        self.next();
                        let mut list = vec![self.parse_expr()?];
                        while matches!(self.peek(), Some(Tok::Comma)) {
                            self.next();
                            list.push(self.parse_expr()?);
                        }
                        if !matches!(self.next(), Some(Tok::RParen)) {
                            return Err("Kurung tutup ')' fungsi kurang".into());
                        }
                        list
                    } else {
                        vec![self.parse_power()?]
                    };
                    eval_func(&name, &args, self.vars.angle)
                } else {
                    match name.as_str() {
                        "pi" => Ok(PI),
                        "e" => Ok(E),
                        "x" => Ok(self.vars.x),
                        "y" => Ok(self.vars.y),
                        "a" => Ok(self.vars.a),
                        "b" => Ok(self.vars.b),
                        "t" => Ok(self.vars.t),
                        "ans" => Ok(self.vars.ans),
                        _ => Err(format!("Simbol tidak dikenal: {name}")),
                    }
                }
            }
            _ => Err("Ekspresi belum lengkap".into()),
        }
    }
}

fn is_func(name: &str) -> bool {
    matches!(
        name,
        "sin"
            | "cos"
            | "tan"
            | "asin"
            | "acos"
            | "atan"
            | "sinh"
            | "cosh"
            | "tanh"
            | "sqrt"
            | "cbrt"
            | "abs"
            | "ln"
            | "log"
            | "exp"
            | "floor"
            | "ceil"
            | "round"
            | "min"
            | "max"
    )
}

fn eval_func(name: &str, args: &[f64], angle: AngleMode) -> Result<f64, String> {
    let x = args[0];
    let to_rad = |v: f64| match angle {
        AngleMode::Deg => v.to_radians(),
        AngleMode::Rad => v,
    };
    let from_rad = |v: f64| match angle {
        AngleMode::Deg => v.to_degrees(),
        AngleMode::Rad => v,
    };
    match name {
        "sin" => Ok(to_rad(x).sin()),
        "cos" => Ok(to_rad(x).cos()),
        "tan" => Ok(to_rad(x).tan()),
        "asin" => Ok(from_rad(x.asin())),
        "acos" => Ok(from_rad(x.acos())),
        "atan" => Ok(from_rad(x.atan())),
        "sinh" => Ok(x.sinh()),
        "cosh" => Ok(x.cosh()),
        "tanh" => Ok(x.tanh()),
        "sqrt" => Ok(x.sqrt()),
        "cbrt" => Ok(x.cbrt()),
        "abs" => Ok(x.abs()),
        "ln" => Ok(x.ln()),
        "log" => Ok(if args.len() >= 2 { x.log(args[1]) } else { x.log10() }),
        "exp" => Ok(x.exp()),
        "floor" => Ok(x.floor()),
        "ceil" => Ok(x.ceil()),
        "round" => Ok(x.round()),
        "min" if args.len() >= 2 => Ok(x.min(args[1])),
        "max" if args.len() >= 2 => Ok(x.max(args[1])),
        _ => Err(format!("Argumen fungsi {name} salah")),
    }
}

fn eval_expression(expr: &str, vars: &EvalVars) -> Result<f64, String> {
    if expr.trim().is_empty() {
        return Err("Ketik rumus matematika".into());
    }
    let toks = tokenize(expr)?;
    let mut parser = Parser { toks, pos: 0, vars };
    let val = parser.parse_expr()?;
    if parser.pos < parser.toks.len() {
        return Err("Sisa simbol di belakang rumus".into());
    }
    Ok(val)
}

fn uses_var(expr: &str, ch: char) -> bool {
    if let Ok(toks) = tokenize(expr) {
        toks.iter().any(|t| matches!(t, Tok::Ident(s) if s.len() == 1 && s.starts_with(ch)))
    } else {
        false
    }
}

// --- Logika Persamaan Grafik & Deteksi Titik Penting ---
enum GraphEq {
    Explicit(String),
    Implicit(String),
}

fn parse_graph_equation(raw: &str) -> GraphEq {
    let s = raw.trim();
    if let Some((lhs, rhs)) = s.split_once('=') {
        let l = lhs.trim().to_ascii_lowercase();
        let r = rhs.trim();
        if (l == "y" || l == "f(x)") && !uses_var(r, 'y') {
            GraphEq::Explicit(r.to_string())
        } else {
            GraphEq::Implicit(format!("({lhs}) - ({rhs})"))
        }
    } else if uses_var(s, 'y') {
        GraphEq::Implicit(s.to_string())
    } else {
        GraphEq::Explicit(s.to_string())
    }
}

fn eval_x(
    expr: &str,
    x: f64,
    a: f64,
    b: f64,
    t: f64,
    ans: f64,
    angle: AngleMode,
) -> Option<f64> {
    eval_expression(
        expr,
        &EvalVars {
            x,
            y: 0.0,
            a,
            b,
            t,
            ans,
            angle,
        },
    )
    .ok()
    .filter(|v| v.is_finite())
}

fn detect_explicit_keypoints(
    rhs: &str,
    x_min: f64,
    x_max: f64,
    y_span: f64,
    a: f64,
    b: f64,
    t: f64,
    ans: f64,
    angle: AngleMode,
) -> Vec<(f64, f64, String)> {
    let mut out = Vec::new();
    let n = 220;
    let dx = (x_max - x_min) / n as f64;
    let mut pts: Vec<(f64, Option<f64>)> = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let x = x_min + dx * i as f64;
        pts.push((x, eval_x(rhs, x, a, b, t, ans, angle)));
    }

    // Potong Sumbu Y (x = 0)
    if x_min <= 0.0 && x_max >= 0.0 {
        if let Some(y0) = eval_x(rhs, 0.0, a, b, t, ans, angle) {
            out.push((0.0, y0, format!("Potong Y (0, {})", fmt_short(y0))));
        }
    }

    // Potong Sumbu X (y = 0)
    for i in 0..n {
        if let (Some(y0), Some(y1)) = (pts[i].1, pts[i + 1].1) {
            if (y0 - y1).abs() > 10.0 * y_span {
                continue;
            }
            if y0 == 0.0 || (y0 < 0.0 && y1 > 0.0) || (y0 > 0.0 && y1 < 0.0) {
                let mut lo = pts[i].0;
                let mut hi = pts[i + 1].0;
                let mut flo = y0;
                for _ in 0..22 {
                    let mid = 0.5 * (lo + hi);
                    let Some(fm) = eval_x(rhs, mid, a, b, t, ans, angle) else {
                        break;
                    };
                    if (flo <= 0.0 && fm <= 0.0) || (flo >= 0.0 && fm >= 0.0) {
                        lo = mid;
                        flo = fm;
                    } else {
                        hi = mid;
                    }
                }
                let rx = 0.5 * (lo + hi);
                out.push((rx, 0.0, format!("Potong X ({}, 0)", fmt_short(rx))));
            }
        }
    }

    // Titik Puncak / Lembah lokal
    for i in 1..n {
        if let (Some(ym), Some(yc), Some(yp)) = (pts[i - 1].1, pts[i].1, pts[i + 1].1) {
            if (yc - ym).abs() > 5.0 * y_span || (yp - yc).abs() > 5.0 * y_span {
                continue;
            }
            let is_peak = yc > ym && yc > yp;
            let is_valley = yc < ym && yc < yp;
            if is_peak || is_valley {
                let mut l = pts[i - 1].0;
                let mut r = pts[i + 1].0;
                let phi = 0.6180339887498949;
                for _ in 0..18 {
                    let m1 = r - phi * (r - l);
                    let m2 = l + phi * (r - l);
                    let (Some(v1), Some(v2)) = (
                        eval_x(rhs, m1, a, b, t, ans, angle),
                        eval_x(rhs, m2, a, b, t, ans, angle),
                    ) else {
                        break;
                    };
                    if (is_peak && v1 > v2) || (is_valley && v1 < v2) {
                        r = m2;
                    } else {
                        l = m1;
                    }
                }
                let vx = 0.5 * (l + r);
                if let Some(vy) = eval_x(rhs, vx, a, b, t, ans, angle) {
                    out.push((
                        vx,
                        vy,
                        format!("Titik Puncak ({}, {})", fmt_short(vx), fmt_short(vy)),
                    ));
                }
            }
        }
    }

    out
}

fn detect_intersections(
    rhs1: &str,
    rhs2: &str,
    x_min: f64,
    x_max: f64,
    y_span: f64,
    a: f64,
    b: f64,
    t: f64,
    ans: f64,
    angle: AngleMode,
) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    let n = 180;
    let dx = (x_max - x_min) / n as f64;
    let diff = |x: f64| -> Option<f64> {
        let v1 = eval_x(rhs1, x, a, b, t, ans, angle)?;
        let v2 = eval_x(rhs2, x, a, b, t, ans, angle)?;
        Some(v1 - v2)
    };
    for i in 0..n {
        let x0 = x_min + dx * i as f64;
        let x1 = x0 + dx;
        if let (Some(d0), Some(d1)) = (diff(x0), diff(x1)) {
            if (d0 - d1).abs() > 10.0 * y_span {
                continue;
            }
            if d0 == 0.0 || (d0 < 0.0 && d1 > 0.0) || (d0 > 0.0 && d1 < 0.0) {
                let mut lo = x0;
                let mut hi = x1;
                let mut flo = d0;
                for _ in 0..20 {
                    let mid = 0.5 * (lo + hi);
                    let Some(fm) = diff(mid) else { break };
                    if (flo <= 0.0 && fm <= 0.0) || (flo >= 0.0 && fm >= 0.0) {
                        lo = mid;
                        flo = fm;
                    } else {
                        hi = mid;
                    }
                }
                let rx = 0.5 * (lo + hi);
                if let Some(ry) = eval_x(rhs1, rx, a, b, t, ans, angle) {
                    out.push((rx, ry));
                }
            }
        }
    }
    out
}

// Marching squares untuk menggambar lingkaran, oval, hati, dll.
fn marching_squares(
    diff_expr: &str,
    x_min: f64,
    x_max: f64,
    y_min: f64,
    y_max: f64,
    a: f64,
    b: f64,
    t: f64,
    ans: f64,
    angle: AngleMode,
) -> Vec<Vec<[f64; 2]>> {
    let cols = 72usize;
    let rows = 72usize;
    let dx = (x_max - x_min) / cols as f64;
    let dy = (y_max - y_min) / rows as f64;

    let mut grid = vec![f64::NAN; (cols + 1) * (rows + 1)];
    for r in 0..=rows {
        let y = y_min + dy * r as f64;
        for c in 0..=cols {
            let x = x_min + dx * c as f64;
            let v = eval_expression(
                diff_expr,
                &EvalVars {
                    x,
                    y,
                    a,
                    b,
                    t,
                    ans,
                    angle,
                },
            )
            .unwrap_or(f64::NAN);
            grid[r * (cols + 1) + c] = v;
        }
    }

    let mut raw_segs: Vec<([f64; 2], [f64; 2])> = Vec::new();
    let interp = |p1: [f64; 2], p2: [f64; 2], v1: f64, v2: f64| -> [f64; 2] {
        let denom = v1 - v2;
        let alpha = if denom.abs() < 1e-12 {
            0.5
        } else {
            (v1 / denom).clamp(0.0, 1.0)
        };
        [p1[0] + (p2[0] - p1[0]) * alpha, p1[1] + (p2[1] - p1[1]) * alpha]
    };

    for r in 0..rows {
        for c in 0..cols {
            let v0 = grid[r * (cols + 1) + c];
            let v1 = grid[r * (cols + 1) + c + 1];
            let v2 = grid[(r + 1) * (cols + 1) + c + 1];
            let v3 = grid[(r + 1) * (cols + 1) + c];
            if !v0.is_finite() || !v1.is_finite() || !v2.is_finite() || !v3.is_finite() {
                continue;
            }
            let mask = (if v0 > 0.0 { 1 } else { 0 })
                | (if v1 > 0.0 { 2 } else { 0 })
                | (if v2 > 0.0 { 4 } else { 0 })
                | (if v3 > 0.0 { 8 } else { 0 });
            if mask == 0 || mask == 15 {
                continue;
            }

            let x0 = x_min + dx * c as f64;
            let x1 = x0 + dx;
            let y0 = y_min + dy * r as f64;
            let y1 = y0 + dy;
            let p0 = [x0, y0];
            let p1 = [x1, y0];
            let p2 = [x1, y1];
            let p3 = [x0, y1];

            let e_bot = || interp(p0, p1, v0, v1);
            let e_right = || interp(p1, p2, v1, v2);
            let e_top = || interp(p3, p2, v3, v2);
            let e_left = || interp(p0, p3, v0, v3);

            match mask {
                1 | 14 => raw_segs.push((e_left(), e_bot())),
                2 | 13 => raw_segs.push((e_bot(), e_right())),
                3 | 12 => raw_segs.push((e_left(), e_right())),
                4 | 11 => raw_segs.push((e_right(), e_top())),
                5 => {
                    raw_segs.push((e_left(), e_top()));
                    raw_segs.push((e_bot(), e_right()));
                }
                6 | 9 => raw_segs.push((e_bot(), e_top())),
                7 | 8 => raw_segs.push((e_left(), e_top())),
                10 => {
                    raw_segs.push((e_left(), e_bot()));
                    raw_segs.push((e_right(), e_top()));
                }
                _ => {}
            }
        }
    }

    // Gabungkan segmen terhubung menjadi polyline biar rendering cepat
    let mut used = vec![false; raw_segs.len()];
    let mut polylines = Vec::new();
    let eps = ((dx + dy) * 0.05).powi(2);

    let dist2 = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2);
    let mut used_indices = HashSet::new();
    let _ = &used_indices;

    for i in 0..raw_segs.len() {
        if used[i] {
            continue;
        }
        used[i] = true;
        let mut chain = vec![raw_segs[i].0, raw_segs[i].1];
        loop {
            let tail = *chain.last().unwrap();
            let mut found = None;
            for j in 0..raw_segs.len() {
                if used[j] {
                    continue;
                }
                if dist2(tail, raw_segs[j].0) < eps {
                    found = Some((j, raw_segs[j].1));
                    break;
                }
                if dist2(tail, raw_segs[j].1) < eps {
                    found = Some((j, raw_segs[j].0));
                    break;
                }
            }
            if let Some((j, next_pt)) = found {
                used[j] = true;
                chain.push(next_pt);
            } else {
                break;
            }
        }
        polylines.push(chain);
    }

    polylines
}

// --- Format Angka & Pecahan Eksak ---
fn format_num(v: f64) -> String {
    if v.abs() < 1e-12 {
        return "0".into();
    }
    if (v.abs() >= 1e10 || v.abs() < 1e-6) && v != 0.0 {
        return format!("{v:.6e}");
    }
    let rounded = (v * 1e10).round() / 1e10;
    let s = format!("{rounded:.10}");
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" {
        "0".into()
    } else {
        trimmed.to_string()
    }
}

fn fmt_short(v: f64) -> String {
    if v.abs() < 1e-9 {
        return "0".into();
    }
    let s = format!("{v:.2}");
    let t = s.trim_end_matches('0').trim_end_matches('.');
    if t == "-0" { "0".into() } else { t.to_string() }
}

fn to_fraction(val: f64) -> Option<String> {
    if !val.is_finite() || val.abs() > 1e6 {
        return None;
    }
    let sign = if val < 0.0 { -1 } else { 1 };
    let x = val.abs();
    if (x - x.round()).abs() < 1e-9 {
        return None;
    }

    let mut h1 = 1i64;
    let mut h0 = 0i64;
    let mut k1 = 0i64;
    let mut k0 = 1i64;
    let mut b = x;
    for _ in 0..24 {
        let a = b.floor() as i64;
        let h2 = a.saturating_mul(h1).saturating_add(h0);
        let k2 = a.saturating_mul(k1).saturating_add(k0);
        if k2 > 10_000 {
            break;
        }
        h0 = h1;
        h1 = h2;
        k0 = k1;
        k1 = k2;
        let frac = b - (a as f64);
        if frac.abs() < 1e-12 {
            break;
        }
        b = 1.0 / frac;
    }

    if k1 <= 1 {
        return None;
    }
    let approx = (h1 as f64) / (k1 as f64);
    if (x - approx).abs() > 1e-7 {
        return None;
    }
    let num = sign * h1;
    if h1 > k1 {
        let whole = num / k1;
        let rem = (h1 % k1).abs();
        Some(format!("{num}/{k1} ({whole} {rem}/{k1})"))
    } else {
        Some(format!("{num}/{k1}"))
    }
}

fn load_state(data_dir: &Path) -> SavedState {
    let path = data_dir.join("kaunto_state.json");
    if let Ok(raw) = std::fs::read_to_string(path)
        && let Ok(parsed) = serde_json::from_str::<SavedState>(&raw)
    {
        return parsed;
    }
    SavedState {
        dark_mode: true,
        angle_mode: AngleMode::Deg,
        funcs: vec![
            GraphFunc {
                expr: "y = x^2 - 4".into(),
                visible: true,
                color_idx: 0,
            },
            GraphFunc {
                expr: "y = sin(x)".into(),
                visible: true,
                color_idx: 1,
            },
        ],
        history: Vec::new(),
    }
}

// --- Jembatan JNI untuk Android ---
#[cfg(target_os = "android")]
fn android_set_system_theme(app: &android_activity::AndroidApp, dark: bool) {
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let act_ptr = app.activity_as_ptr();
    let _ = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
        let activity = std::mem::ManuallyDrop::new(unsafe {
            jni::objects::JObject::from_raw(env, act_ptr.cast())
        });
        env.call_method(
            &*activity,
            jni::jni_str!("setSystemTheme"),
            jni::jni_sig!("(I)V"),
            &[jni::objects::JValue::Int(if dark { 1 } else { 0 })],
        )?;
        Ok(())
    });
}

#[cfg(target_os = "android")]
fn android_get_safe_insets_px(app: &android_activity::AndroidApp) -> [f32; 4] {
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let act_ptr = app.activity_as_ptr();
    vm.attach_current_thread(|env| -> jni::errors::Result<[f32; 4]> {
        let activity = std::mem::ManuallyDrop::new(unsafe {
            jni::objects::JObject::from_raw(env, act_ptr.cast())
        });
        let val = env.call_method(
            &*activity,
            jni::jni_str!("getSafeInsetsPacked"),
            jni::jni_sig!("()J"),
            &[],
        )?;
        let packed = match val {
            jni::objects::JValueOwned::Long(v) => v as u64,
            _ => 0,
        };
        let top = ((packed >> 48) & 0xFFFF) as f32;
        let bottom = ((packed >> 32) & 0xFFFF) as f32;
        let left = ((packed >> 16) & 0xFFFF) as f32;
        let right = (packed & 0xFFFF) as f32;
        Ok([top, bottom, left, right])
    })
    .unwrap_or([0.0; 4])
}

#[cfg(target_os = "android")]
fn android_set_in_sub_view(app: &android_activity::AndroidApp, active: bool) {
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let act_ptr = app.activity_as_ptr();
    let _ = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
        let activity = std::mem::ManuallyDrop::new(unsafe {
            jni::objects::JObject::from_raw(env, act_ptr.cast())
        });
        env.call_method(
            &*activity,
            jni::jni_str!("setInSubView"),
            jni::jni_sig!("(I)V"),
            &[jni::objects::JValue::Int(if active { 1 } else { 0 })],
        )?;
        Ok(())
    });
}

#[cfg(target_os = "android")]
fn android_consume_back_pressed(app: &android_activity::AndroidApp) -> bool {
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let act_ptr = app.activity_as_ptr();
    vm.attach_current_thread(|env| -> jni::errors::Result<bool> {
        let activity = std::mem::ManuallyDrop::new(unsafe {
            jni::objects::JObject::from_raw(env, act_ptr.cast())
        });
        let val = env.call_method(
            &*activity,
            jni::jni_str!("consumeBackPressed"),
            jni::jni_sig!("()I"),
            &[],
        )?;
        Ok(matches!(val, jni::objects::JValueOwned::Int(v) if v != 0))
    })
    .unwrap_or(false)
}

#[cfg(target_os = "android")]
fn android_move_app_to_back(app: &android_activity::AndroidApp) {
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let act_ptr = app.activity_as_ptr();
    let _ = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
        let activity = std::mem::ManuallyDrop::new(unsafe {
            jni::objects::JObject::from_raw(env, act_ptr.cast())
        });
        env.call_method(
            &*activity,
            jni::jni_str!("moveAppToBack"),
            jni::jni_sig!("()V"),
            &[],
        )?;
        Ok(())
    });
}
