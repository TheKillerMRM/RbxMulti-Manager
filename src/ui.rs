use crate::i18n::AppLanguage;
use macroquad::prelude::*;

pub struct Theme;

impl Theme {
    pub const BG_APP: Color = Color::new(0.043, 0.063, 0.106, 1.0); // #0B101B
    pub const BG_SIDEBAR: Color = Color::new(0.059, 0.086, 0.145, 1.0); // #0F1625
    pub const BG_TOPBAR: Color = Color::new(0.067, 0.098, 0.169, 1.0); // #11192B
    pub const BG_CARD: Color = Color::new(0.086, 0.125, 0.200, 1.0); // #162033
    pub const BG_CARD_ALT: Color = Color::new(0.110, 0.157, 0.243, 1.0); // #1C283E
    pub const BG_INPUT: Color = Color::new(0.051, 0.078, 0.133, 1.0); // #0D1422
    pub const BORDER: Color = Color::new(0.153, 0.208, 0.310, 1.0); // #27354F
    pub const BORDER_HOVER: Color = Color::new(0.243, 0.333, 0.486, 1.0);
    pub const TEXT_PRIMARY: Color = Color::new(0.945, 0.961, 0.976, 1.0); // #F1F5F9
    pub const TEXT_SECONDARY: Color = Color::new(0.580, 0.639, 0.722, 1.0); // #94A3B8
    pub const TEXT_MUTED: Color = Color::new(0.392, 0.455, 0.545, 1.0); // #64748B
    pub const CYAN: Color = Color::new(0.220, 0.741, 0.973, 1.0); // #38BDF8
    pub const EMERALD: Color = Color::new(0.063, 0.725, 0.506, 1.0); // #10B981
    pub const AMBER: Color = Color::new(0.961, 0.620, 0.043, 1.0); // #F59E0B
    pub const ROSE: Color = Color::new(0.957, 0.247, 0.369, 1.0); // #F43F5E
    pub const INDIGO: Color = Color::new(0.388, 0.400, 0.945, 1.0); // #6366F1

    pub fn mix(base: Color, accent: Color, t: f32) -> Color {
        Color::new(
            base.r + (accent.r - base.r) * t,
            base.g + (accent.g - base.g) * t,
            base.b + (accent.b - base.b) * t,
            1.0,
        )
    }
}

fn extract_first_ttf_from_ttc(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.len() < 16 || &bytes[0..4] != b"ttcf" {
        return None;
    }
    let num_fonts = u32::from_be_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
    if num_fonts == 0 {
        return None;
    }
    let off = u32::from_be_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
    if off + 12 > bytes.len() {
        return None;
    }
    let num_tables = u16::from_be_bytes([bytes[off + 4], bytes[off + 5]]) as usize;
    let dir_end = off + 12 + num_tables * 16;
    if num_tables == 0 || dir_end > bytes.len() {
        return None;
    }

    let header_len = 12 + num_tables * 16;
    let mut out = Vec::with_capacity(header_len + 1024 * 1024);
    out.extend_from_slice(&bytes[off..off + 12]);
    out.resize(header_len, 0);

    for i in 0..num_tables {
        let rec = off + 12 + i * 16;
        let tbl_off =
            u32::from_be_bytes([bytes[rec + 8], bytes[rec + 9], bytes[rec + 10], bytes[rec + 11]])
                as usize;
        let tbl_len = u32::from_be_bytes([
            bytes[rec + 12],
            bytes[rec + 13],
            bytes[rec + 14],
            bytes[rec + 15],
        ]) as usize;
        if tbl_off + tbl_len > bytes.len() {
            return None;
        }
        while out.len() % 4 != 0 {
            out.push(0);
        }
        let new_off = out.len() as u32;
        out.extend_from_slice(&bytes[tbl_off..tbl_off + tbl_len]);

        let dst = 12 + i * 16;
        out[dst..dst + 8].copy_from_slice(&bytes[rec..rec + 8]);
        out[dst + 8..dst + 12].copy_from_slice(&new_off.to_be_bytes());
        out[dst + 12..dst + 16].copy_from_slice(&(tbl_len as u32).to_be_bytes());
    }
    Some(out)
}

fn contains_cjk(s: &str) -> bool {
    s.chars().any(|c| c as u32 >= 0x2E80)
}

pub struct UiFonts {
    pub lang: AppLanguage,
    pub regular: Option<Font>,
    pub bold: Option<Font>,
    pub cjk_zh: Option<Font>,
    pub cjk_ja: Option<Font>,
    cjk_zh_tried: bool,
    cjk_ja_tried: bool,
    cjk_zh_full_cached: bool,
    cjk_ja_full_cached: bool,
    cjk_zh_rx: Option<std::sync::mpsc::Receiver<Option<Vec<u8>>>>,
    cjk_ja_rx: Option<std::sync::mpsc::Receiver<Option<Vec<u8>>>>,
    tab_icons: [Texture2D; 7],
}

impl UiFonts {
    pub fn load() -> Self {
        let regular = Self::load_system_font(&[
            r"C:\Windows\Fonts\segoeui.ttf",
            r"C:\Windows\Fonts\arial.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ]);
        let bold = Self::load_system_font(&[
            r"C:\Windows\Fonts\segoeuib.ttf",
            r"C:\Windows\Fonts\arialbd.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        ]);
        let tab_icons = build_all_tab_icon_textures();
        Self {
            lang: AppLanguage::Auto.resolved(),
            regular,
            bold,
            cjk_zh: None,
            cjk_ja: None,
            cjk_zh_tried: false,
            cjk_ja_tried: false,
            cjk_zh_full_cached: false,
            cjk_ja_full_cached: false,
            cjk_zh_rx: None,
            cjk_ja_rx: None,
            tab_icons,
        }
    }

    pub fn set_language(&mut self, lang: AppLanguage) {
        let eff = lang.resolved();
        self.lang = eff;
        match eff {
            AppLanguage::Zh => {
                self.ensure_cjk_zh_async();
                self.populate_full_cjk_if_ready(AppLanguage::Zh);
            }
            AppLanguage::Ja => {
                self.ensure_cjk_ja_async();
                self.populate_full_cjk_if_ready(AppLanguage::Ja);
            }
            _ => {}
        }
    }

    pub fn draw_tab_icon(&self, tab: crate::models::Tab, r: Rect, col: Color) {
        let idx = match tab {
            crate::models::Tab::Accounts => 0,
            crate::models::Tab::MultiInstance => 1,
            crate::models::Tab::FpsLimiter => 2,
            crate::models::Tab::RobloxConfig => 3,
            crate::models::Tab::AntiAfk => 4,
            crate::models::Tab::PerfMonitor => 5,
            crate::models::Tab::AppSettings => 6,
        };
        draw_texture_ex(
            &self.tab_icons[idx],
            r.x.round(),
            r.y.round(),
            col,
            DrawTextureParams {
                dest_size: Some(vec2(r.w, r.h)),
                ..Default::default()
            },
        );
    }

    /// Triggers background loading of CJK fonts (for language button labels) without blocking the UI thread.
    pub fn ensure_cjk_labels_loaded(&mut self) {
        self.ensure_cjk_zh_async();
        self.ensure_cjk_ja_async();
    }

    /// Polls background CJK font reads non-blockingly and populates only the tiny button labels
    /// unless the user has actually selected Chinese or Japanese as the active language.
    pub fn poll_async_loads(&mut self) {
        if let Some(rx) = self.cjk_zh_rx.as_ref() {
            if let Ok(maybe_bytes) = rx.try_recv() {
                self.cjk_zh_rx = None;
                if let Some(font_bytes) = maybe_bytes {
                    if let Ok(font) = load_ttf_font_from_bytes(&font_bytes) {
                        let label_chars: Vec<char> = "中文 (简体)".chars().collect();
                        for sz in [11u16, 13] {
                            font.populate_font_cache(&label_chars, sz);
                        }
                        self.cjk_zh = Some(font);
                        if self.lang == AppLanguage::Zh {
                            self.populate_full_cjk_if_ready(AppLanguage::Zh);
                        }
                        macroquad::window::miniquad::window::schedule_update();
                    }
                }
            }
        }
        if let Some(rx) = self.cjk_ja_rx.as_ref() {
            if let Ok(maybe_bytes) = rx.try_recv() {
                self.cjk_ja_rx = None;
                if let Some(font_bytes) = maybe_bytes {
                    if let Ok(font) = load_ttf_font_from_bytes(&font_bytes) {
                        let label_chars: Vec<char> = "日本語".chars().collect();
                        for sz in [11u16, 13] {
                            font.populate_font_cache(&label_chars, sz);
                        }
                        self.cjk_ja = Some(font);
                        if self.lang == AppLanguage::Ja {
                            self.populate_full_cjk_if_ready(AppLanguage::Ja);
                        }
                        macroquad::window::miniquad::window::schedule_update();
                    }
                }
            }
        }
    }

    fn populate_full_cjk_if_ready(&mut self, lang: AppLanguage) {
        match lang {
            AppLanguage::Zh if !self.cjk_zh_full_cached => {
                if let Some(font) = self.cjk_zh.as_ref() {
                    let charset = crate::i18n::cjk_charset_for(AppLanguage::Zh);
                    for sz in [11u16, 12, 13, 14, 15, 16, 18, 20, 24] {
                        font.populate_font_cache(&charset, sz);
                    }
                    self.cjk_zh_full_cached = true;
                }
            }
            AppLanguage::Ja if !self.cjk_ja_full_cached => {
                if let Some(font) = self.cjk_ja.as_ref() {
                    let charset = crate::i18n::cjk_charset_for(AppLanguage::Ja);
                    for sz in [11u16, 12, 13, 14, 15, 16, 18, 20, 24] {
                        font.populate_font_cache(&charset, sz);
                    }
                    self.cjk_ja_full_cached = true;
                }
            }
            _ => {}
        }
    }

    fn read_cjk_bytes_from_candidates(paths: &'static [&'static str]) -> Option<Vec<u8>> {
        for p in paths {
            if let Ok(bytes) = std::fs::read(p) {
                let font_bytes = if bytes.len() >= 4 && &bytes[0..4] == b"ttcf" {
                    match extract_first_ttf_from_ttc(&bytes) {
                        Some(v) => v,
                        None => continue,
                    }
                } else {
                    bytes
                };
                return Some(font_bytes);
            }
        }
        None
    }

    fn ensure_cjk_zh_async(&mut self) {
        if self.cjk_zh_tried {
            return;
        }
        self.cjk_zh_tried = true;
        let (tx, rx) = std::sync::mpsc::channel();
        self.cjk_zh_rx = Some(rx);
        std::thread::spawn(move || {
            let bytes = Self::read_cjk_bytes_from_candidates(&[
                r"C:\Windows\Fonts\msyh.ttc",
                r"C:\Windows\Fonts\Noto Sans SC (TrueType).otf",
                r"C:\Windows\Fonts\simsun.ttc",
                r"C:\Windows\Fonts\malgun.ttf",
            ]);
            let _ = tx.send(bytes);
            macroquad::window::miniquad::window::schedule_update();
        });
    }

    fn ensure_cjk_ja_async(&mut self) {
        if self.cjk_ja_tried {
            return;
        }
        self.cjk_ja_tried = true;
        let (tx, rx) = std::sync::mpsc::channel();
        self.cjk_ja_rx = Some(rx);
        std::thread::spawn(move || {
            let bytes = Self::read_cjk_bytes_from_candidates(&[
                r"C:\Windows\Fonts\YuGothM.ttc",
                r"C:\Windows\Fonts\YuGothR.ttc",
                r"C:\Windows\Fonts\meiryo.ttc",
                r"C:\Windows\Fonts\msgothic.ttc",
                r"C:\Windows\Fonts\msyh.ttc",
                r"C:\Windows\Fonts\malgun.ttf",
            ]);
            let _ = tx.send(bytes);
            macroquad::window::miniquad::window::schedule_update();
        });
    }

    fn load_system_font(paths: &[&str]) -> Option<Font> {
        let charset: Vec<char> =
            " !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~áàâãéêíóôõúçüñ¿¡ÁÀÂÃÉÊÍÓÔÕÚÇÜÑ•—°…–↖↑↗←→↙↓↘▲▼"
                .chars()
                .collect();
        for p in paths {
            if let Ok(bytes) = std::fs::read(p) {
                if let Ok(font) = load_ttf_font_from_bytes(&bytes) {
                    for sz in [10u16, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 22, 24, 30] {
                        font.populate_font_cache(&charset, sz);
                    }
                    return Some(font);
                }
            }
        }
        None
    }

    fn pick_font(&self, rendered: &str, bold: bool) -> Option<&Font> {
        if rendered.contains('简') {
            if let Some(f) = self.cjk_zh.as_ref() {
                return Some(f);
            }
        }
        if self.lang == AppLanguage::Zh {
            if let Some(f) = self.cjk_zh.as_ref() {
                return Some(f);
            }
        } else if self.lang == AppLanguage::Ja {
            if let Some(f) = self.cjk_ja.as_ref() {
                return Some(f);
            }
        } else if contains_cjk(rendered) {
            if let Some(f) = self.cjk_zh.as_ref().or(self.cjk_ja.as_ref()) {
                return Some(f);
            }
        }
        if bold {
            self.bold.as_ref().or(self.regular.as_ref())
        } else {
            self.regular.as_ref()
        }
    }

    pub fn text(&self, text: &str, x: f32, y: f32, size: u16, color: Color, bold: bool) {
        let translated = crate::i18n::tr(self.lang, text);
        let rendered = translated.as_ref();
        let font = self.pick_font(rendered, bold);
        draw_text_ex(
            rendered,
            x.round(),
            y.round(),
            TextParams {
                font,
                font_size: size,
                color,
                ..Default::default()
            },
        );
    }

    pub fn measure(&self, text: &str, size: u16, bold: bool) -> TextDimensions {
        let translated = crate::i18n::tr(self.lang, text);
        let rendered = translated.as_ref();
        let font = self.pick_font(rendered, bold);
        measure_text(rendered, font, size, 1.0)
    }
}

pub struct UiState {
    pub mouse: Vec2,
    pub clicked: bool,
    pub mouse_down: bool,
    pub active_input: Option<String>,
    pub typed_chars: Vec<char>,
    pub backspace: bool,
    pub paste_requested: bool,
    pub clear_requested: bool,
    pub scroll_delta: f32,
    pub time: f64,
    pub scale: f32,
}

impl UiState {
    pub fn capture(active_input: Option<String>, time: f64, scale: f32) -> Self {
        let (mx, my) = mouse_position();
        let inv = if scale > 0.01 { 1.0 / scale } else { 1.0 };
        let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        let mut typed_chars = Vec::new();
        while let Some(c) = get_char_pressed() {
            if !c.is_control() {
                typed_chars.push(c);
            }
        }
        let (_, raw_wy) = mouse_wheel();
        // Windows WM_MOUSEWHEEL emits 120 units per standard detent; normalize to ~1.0 per notch
        // so scrolling is smooth and predictable instead of jumping thousands of pixels.
        let wy = if raw_wy.abs() >= 20.0 {
            raw_wy / 120.0
        } else {
            raw_wy
        };
        Self {
            mouse: vec2(mx * inv, my * inv),
            clicked: is_mouse_button_pressed(MouseButton::Left),
            mouse_down: is_mouse_button_down(MouseButton::Left),
            active_input,
            typed_chars,
            backspace: is_key_pressed(KeyCode::Backspace),
            paste_requested: ctrl && is_key_pressed(KeyCode::V),
            clear_requested: ctrl && is_key_pressed(KeyCode::A),
            scroll_delta: wy,
            time,
            scale,
        }
    }

    pub fn hovered(&self, r: Rect) -> bool {
        r.contains(self.mouse)
    }

    /// Returns a child UiState whose pointer is hidden when outside `viewport`,
    /// preventing clipped scrolled items from receiving stray hovers or clicks.
    pub fn clipped_to(&self, viewport: Rect) -> Self {
        let inside = viewport.contains(self.mouse);
        Self {
            mouse: if inside { self.mouse } else { vec2(-9999.0, -9999.0) },
            clicked: inside && self.clicked,
            mouse_down: inside && self.mouse_down,
            active_input: self.active_input.clone(),
            typed_chars: self.typed_chars.clone(),
            backspace: self.backspace,
            paste_requested: self.paste_requested,
            clear_requested: self.clear_requested,
            scroll_delta: if inside { self.scroll_delta } else { 0.0 },
            time: self.time,
            scale: self.scale,
        }
    }
}

std::thread_local! {
    static CLIP_STACK: std::cell::RefCell<Vec<(i32, i32, i32, i32)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Hardware OpenGL scissor clip in logical UI coordinates (supports nesting by intersecting with parent clip).
pub fn begin_clip(r: Rect, ui_scale: f32) {
    let dpi = screen_dpi_scale();
    let s = ui_scale * dpi;
    let mut x1 = (r.x * s).floor().max(0.0) as i32;
    let mut y1 = (r.y * s).floor().max(0.0) as i32;
    let mut x2 = ((r.x + r.w) * s).ceil().max(x1 as f32 + 1.0) as i32;
    let mut y2 = ((r.y + r.h) * s).ceil().max(y1 as f32 + 1.0) as i32;
    let rect = CLIP_STACK.with(|st| {
        let mut stack = st.borrow_mut();
        if let Some(&(px, py, pw, ph)) = stack.last() {
            x1 = x1.max(px);
            y1 = y1.max(py);
            x2 = x2.min(px + pw);
            y2 = y2.min(py + ph);
        }
        let w = (x2 - x1).max(0);
        let h = (y2 - y1).max(0);
        let cur = (x1, y1, w, h);
        stack.push(cur);
        cur
    });
    unsafe {
        get_internal_gl().quad_gl.scissor(Some(rect));
    }
}

pub fn end_clip() {
    let prev = CLIP_STACK.with(|st| {
        let mut stack = st.borrow_mut();
        stack.pop();
        stack.last().copied()
    });
    unsafe {
        get_internal_gl().quad_gl.scissor(prev);
    }
}

pub fn draw_rounded_rect(r: Rect, radius: f32, color: Color) {
    let rad = radius.min(r.w * 0.5).min(r.h * 0.5).max(0.0);
    if rad <= 0.5 {
        draw_rectangle(r.x, r.y, r.w, r.h, color);
        return;
    }
    draw_rectangle(r.x + rad, r.y, r.w - rad * 2.0, r.h, color);
    draw_rectangle(r.x, r.y + rad, r.w, r.h - rad * 2.0, color);
    let sides: u8 = if rad <= 12.0 { 12 } else { 16 };
    draw_poly(r.x + rad, r.y + rad, sides, rad, 22.5, color);
    draw_poly(r.x + r.w - rad, r.y + rad, sides, rad, 22.5, color);
    draw_poly(r.x + rad, r.y + r.h - rad, sides, rad, 22.5, color);
    draw_poly(r.x + r.w - rad, r.y + r.h - rad, sides, rad, 22.5, color);
}

pub fn draw_card(r: Rect, bg: Color, border: Color) {
    draw_rounded_rect(
        Rect::new(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0),
        11.0,
        border,
    );
    draw_rounded_rect(r, 10.0, bg);
}

pub fn draw_pill(
    fonts: &UiFonts,
    x: f32,
    y: f32,
    text: &str,
    bg: Color,
    fg: Color,
    size: u16,
) -> f32 {
    let m = fonts.measure(text, size, true);
    let w = m.width + 18.0;
    let h = (size as f32) + 10.0;
    draw_rounded_rect(Rect::new(x, y, w, h), h * 0.5, bg);
    fonts.text(text, x + 9.0, y + h * 0.5 + m.height * 0.36, size, fg, true);
    w
}

pub fn button(
    ui: &UiState,
    fonts: &UiFonts,
    r: Rect,
    label: &str,
    accent: Color,
    filled: bool,
) -> bool {
    let hov = ui.hovered(r);
    let (bg, border, fg) = if filled {
        let base = if hov {
            Color::new(
                (accent.r * 1.12).min(1.0),
                (accent.g * 1.12).min(1.0),
                (accent.b * 1.12).min(1.0),
                1.0,
            )
        } else {
            accent
        };
        (base, base, Color::new(0.04, 0.06, 0.10, 1.0))
    } else {
        let bg = if hov {
            Theme::mix(Theme::BG_CARD_ALT, accent, 0.18)
        } else {
            Theme::BG_CARD_ALT
        };
        let bd = if hov { accent } else { Theme::BORDER };
        (bg, bd, Theme::TEXT_PRIMARY)
    };

    draw_rounded_rect(
        Rect::new(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0),
        8.0,
        border,
    );
    draw_rounded_rect(r, 7.0, bg);

    let size = if r.w < 86.0 { 12u16 } else { 14u16 };
    let shown = truncate_for_width(fonts, label, (r.w - 10.0).max(16.0), size);
    let m = fonts.measure(&shown, size, true);
    let tx = r.x + (r.w - m.width) * 0.5;
    let ty = r.y + r.h * 0.5 + m.height * 0.36;
    fonts.text(&shown, tx.max(r.x + 5.0), ty, size, fg, true);

    hov && ui.clicked
}

/// Clean borderless/flat button for use inside segmented containers (eliminates visual box-noise).
pub fn soft_button(
    ui: &UiState,
    fonts: &UiFonts,
    r: Rect,
    label: &str,
    accent: Color,
    active: bool,
) -> bool {
    let hov = ui.hovered(r);
    let (bg, fg) = if active {
        (accent, Color::new(0.04, 0.06, 0.10, 1.0))
    } else if hov {
        (Theme::mix(Theme::BG_CARD_ALT, accent, 0.22), Theme::TEXT_PRIMARY)
    } else {
        (Color::new(0.095, 0.138, 0.215, 0.92), Theme::TEXT_SECONDARY)
    };
    draw_rounded_rect(r, 6.0, bg);
    let size = if r.w < 68.0 { 11u16 } else { 12u16 };
    let shown = truncate_for_width(fonts, label, (r.w - 8.0).max(14.0), size);
    let m = fonts.measure(&shown, size, true);
    let tx = r.x + (r.w - m.width) * 0.5;
    let ty = r.y + r.h * 0.5 + m.height * 0.36;
    fonts.text(&shown, tx.max(r.x + 4.0), ty, size, fg, active || hov);
    hov && ui.clicked
}

pub fn toggle_switch(
    ui: &UiState,
    fonts: &UiFonts,
    x: f32,
    y: f32,
    w: f32,
    label: &str,
    sublabel: Option<&str>,
    value: &mut bool,
    accent: Color,
) -> bool {
    let h = if sublabel.is_some() { 42.0 } else { 30.0 };
    let row = Rect::new(x, y, w, h);
    let hov = ui.hovered(row);

    let sw_w = 46.0;
    let sw_h = 24.0;
    let max_text_w = (w - sw_w - 12.0).max(40.0);

    let shown_lbl = truncate_for_width(fonts, label, max_text_w, 15);
    fonts.text(&shown_lbl, x, y + 17.0, 15, Theme::TEXT_PRIMARY, false);
    if let Some(sub) = sublabel {
        let shown_sub = truncate_for_width(fonts, sub, max_text_w, 12);
        fonts.text(&shown_sub, x, y + 34.0, 12, Theme::TEXT_MUTED, false);
    }

    let sw_r = Rect::new(x + w - sw_w, y + (h - sw_h) * 0.5, sw_w, sw_h);
    let track_col = if *value {
        accent
    } else if hov {
        Theme::BORDER_HOVER
    } else {
        Theme::BORDER
    };
    draw_rounded_rect(sw_r, sw_h * 0.5, track_col);

    let knob_x = if *value {
        sw_r.x + sw_w - sw_h * 0.5
    } else {
        sw_r.x + sw_h * 0.5
    };
    draw_circle(knob_x, sw_r.y + sw_h * 0.5, 9.0, Theme::TEXT_PRIMARY);

    if hov && ui.clicked {
        *value = !*value;
        return true;
    }
    false
}

pub fn slider_f32(
    ui: &UiState,
    fonts: &UiFonts,
    r: Rect,
    label: &str,
    val_text: &str,
    value: &mut f32,
    min_v: f32,
    max_v: f32,
    accent: Color,
) -> bool {
    let vm = fonts.measure(val_text, 14, true);
    let max_lbl_w = (r.w - vm.width - 12.0).max(32.0);
    let shown_lbl = truncate_for_width(fonts, label, max_lbl_w, 14);
    fonts.text(&shown_lbl, r.x, r.y + 15.0, 14, Theme::TEXT_SECONDARY, false);
    fonts.text(val_text, r.x + r.w - vm.width, r.y + 15.0, 14, accent, true);

    let track = Rect::new(r.x, r.y + 26.0, r.w, 8.0);
    let hit = Rect::new(r.x - 4.0, r.y + 18.0, r.w + 8.0, 24.0);
    draw_rounded_rect(track, 4.0, Theme::BG_INPUT);

    let mut changed = false;
    if ui.mouse_down && ui.hovered(hit) {
        let t = ((ui.mouse.x - track.x) / track.w).clamp(0.0, 1.0);
        let new_val = min_v + t * (max_v - min_v);
        if (new_val - *value).abs() > 0.0001 {
            *value = new_val;
            changed = true;
        }
    }

    let frac = ((*value - min_v) / (max_v - min_v)).clamp(0.0, 1.0);
    let fill_w = (track.w * frac).max(8.0);
    draw_rounded_rect(Rect::new(track.x, track.y, fill_w, track.h), 4.0, accent);
    let knob_x = track.x + track.w * frac;
    draw_circle(knob_x, track.y + 4.0, 8.0, Theme::TEXT_PRIMARY);
    draw_circle(knob_x, track.y + 4.0, 5.0, accent);

    changed
}

/// Roblox-style 10-bar discrete block control: `[-]` [■ ■ ■ ■ ■ □ □ □ □ □] `[+]`
/// - `min_bars`: `0` for Volume (allows Mudo), `1` for Sensitivity (never freezes camera).
/// - When `active_override` is false, blocks render dimmed to indicate "Manter do Jogo" until clicked.
pub fn step_bars_control(
    ui: &UiState,
    fonts: &UiFonts,
    r: Rect,
    label: &str,
    val_text: &str,
    bars: &mut u8,
    min_bars: u8,
    active_override: bool,
    accent: Color,
) -> bool {
    let min_b = min_bars.min(10);
    let vm = fonts.measure(val_text, 13, true);
    let max_lbl_w = (r.w - vm.width - 10.0).max(32.0);
    let shown_lbl = truncate_for_width(fonts, label, max_lbl_w, 13);
    fonts.text(&shown_lbl, r.x, r.y + 14.0, 13, Theme::TEXT_SECONDARY, false);
    fonts.text(
        val_text,
        r.x + r.w - vm.width,
        r.y + 14.0,
        13,
        if active_override {
            accent
        } else {
            Theme::TEXT_MUTED
        },
        true,
    );

    let row_y = r.y + 21.0;
    let row_h = 24.0;
    let btn_w = 26.0;
    let side_gap = 7.0;

    let minus_r = Rect::new(r.x, row_y, btn_w, row_h);
    let plus_r = Rect::new(r.x + r.w - btn_w, row_y, btn_w, row_h);
    let bars_x = minus_r.x + minus_r.w + side_gap;
    let bars_w = (plus_r.x - side_gap - bars_x).max(60.0);

    let mut changed = false;

    // Minus button
    let minus_hov = ui.hovered(minus_r);
    draw_rounded_rect(
        Rect::new(minus_r.x - 1.0, minus_r.y - 1.0, minus_r.w + 2.0, minus_r.h + 2.0),
        6.0,
        if minus_hov { accent } else { Theme::BORDER },
    );
    draw_rounded_rect(
        minus_r,
        5.0,
        if minus_hov {
            Theme::mix(Theme::BG_CARD_ALT, accent, 0.22)
        } else {
            Theme::BG_INPUT
        },
    );
    let mm = fonts.measure("-", 15, true);
    fonts.text(
        "-",
        minus_r.x + (minus_r.w - mm.width) * 0.5,
        minus_r.y + row_h * 0.5 + 5.0,
        15,
        if minus_hov { Theme::TEXT_PRIMARY } else { Theme::TEXT_SECONDARY },
        true,
    );
    if minus_hov && ui.clicked {
        *bars = bars.saturating_sub(1).max(min_b);
        changed = true;
    }

    // Plus button
    let plus_hov = ui.hovered(plus_r);
    draw_rounded_rect(
        Rect::new(plus_r.x - 1.0, plus_r.y - 1.0, plus_r.w + 2.0, plus_r.h + 2.0),
        6.0,
        if plus_hov { accent } else { Theme::BORDER },
    );
    draw_rounded_rect(
        plus_r,
        5.0,
        if plus_hov {
            Theme::mix(Theme::BG_CARD_ALT, accent, 0.22)
        } else {
            Theme::BG_INPUT
        },
    );
    let pm = fonts.measure("+", 15, true);
    fonts.text(
        "+",
        plus_r.x + (plus_r.w - pm.width) * 0.5,
        plus_r.y + row_h * 0.5 + 5.0,
        15,
        if plus_hov { Theme::TEXT_PRIMARY } else { Theme::TEXT_SECONDARY },
        true,
    );
    if plus_hov && ui.clicked {
        *bars = (*bars + 1).clamp(min_b, 10);
        changed = true;
    }

    // 10 discrete Roblox-style blocks
    let count = 10usize;
    let bar_gap = 4.0;
    let bar_w = ((bars_w - bar_gap * ((count - 1) as f32)) / (count as f32)).max(4.0);
    let bars_hit = Rect::new(bars_x - 2.0, row_y - 2.0, bars_w + 4.0, row_h + 4.0);

    let mut hovered_bar: Option<usize> = None;
    for i in 0..count {
        let bx = bars_x + (i as f32) * (bar_w + bar_gap);
        let hit_r = Rect::new(bx - bar_gap * 0.5, row_y - 2.0, bar_w + bar_gap, row_h + 4.0);
        if ui.hovered(hit_r) {
            hovered_bar = Some(i);
            break;
        }
    }

    if ui.hovered(bars_hit) && (ui.clicked || ui.mouse_down) {
        if let Some(idx) = hovered_bar {
            let target = ((idx + 1) as u8).max(min_b);
            if ui.clicked && min_b == 0 && idx == 0 && active_override && *bars == 1 {
                *bars = 0;
                changed = true;
            } else if *bars != target || !active_override {
                *bars = target;
                changed = true;
            }
        }
    }

    let cur = (*bars).min(10) as usize;
    for i in 0..count {
        let bx = bars_x + (i as f32) * (bar_w + bar_gap);
        let bh = row_h - 4.0;
        let by = row_y + 2.0;
        let br = Rect::new(bx, by, bar_w, bh);
        let filled = active_override && i < cur;
        let is_preview = hovered_bar.map(|h| i <= h).unwrap_or(false);

        let fill_col = if filled {
            if is_preview {
                Theme::mix(accent, Theme::TEXT_PRIMARY, 0.22)
            } else {
                accent
            }
        } else if is_preview {
            Theme::mix(Theme::BG_INPUT, accent, 0.35)
        } else {
            Theme::BG_INPUT
        };
        let border_col = if filled {
            Theme::mix(accent, Theme::TEXT_PRIMARY, 0.15)
        } else if is_preview {
            Theme::mix(Theme::BORDER, accent, 0.55)
        } else {
            Theme::BORDER
        };

        draw_rounded_rect(
            Rect::new(br.x - 0.8, br.y - 0.8, br.w + 1.6, br.h + 1.6),
            3.5,
            border_col,
        );
        draw_rounded_rect(br, 3.0, fill_col);
    }

    changed
}

pub fn volume_bars_control(
    ui: &UiState,
    fonts: &UiFonts,
    r: Rect,
    label: &str,
    val_text: &str,
    bars: &mut u8,
    active_override: bool,
    accent: Color,
) -> bool {
    step_bars_control(ui, fonts, r, label, val_text, bars, 0, active_override, accent)
}

pub const SENSITIVITY_STEPS: [f32; 10] = [0.20, 0.40, 0.60, 0.80, 1.00, 1.50, 2.00, 2.50, 3.20, 4.00];

pub fn sensitivity_to_bars(sens: f32) -> u8 {
    let mut best_idx = 4usize; // default 1.00x = 5/10
    let mut best_dist = f32::MAX;
    for (i, &step) in SENSITIVITY_STEPS.iter().enumerate() {
        let d = (sens - step).abs();
        if d < best_dist {
            best_dist = d;
            best_idx = i;
        }
    }
    (best_idx + 1) as u8
}

pub fn bars_to_sensitivity(bars: u8) -> f32 {
    let idx = bars.clamp(1, 10) as usize - 1;
    SENSITIVITY_STEPS[idx]
}

pub fn text_input(
    ui: &mut UiState,
    fonts: &UiFonts,
    id: &str,
    r: Rect,
    placeholder: &str,
    value: &mut String,
    masked: bool,
    clipboard_text: Option<&str>,
) -> bool {
    let hov = ui.hovered(r);
    if ui.clicked {
        if hov {
            ui.active_input = Some(id.to_string());
        } else if ui.active_input.as_deref() == Some(id) {
            ui.active_input = None;
        }
    }

    let focused = ui.active_input.as_deref() == Some(id);
    let mut changed = false;

    if focused {
        if ui.clear_requested {
            value.clear();
            changed = true;
        }
        if ui.paste_requested {
            if let Some(clip) = clipboard_text {
                value.push_str(clip.trim());
                changed = true;
            }
        }
        if ui.backspace && !value.is_empty() {
            value.pop();
            changed = true;
        }
        for c in &ui.typed_chars {
            value.push(*c);
            changed = true;
        }
    }

    let border = if focused {
        Theme::CYAN
    } else if hov {
        Theme::BORDER_HOVER
    } else {
        Theme::BORDER
    };
    draw_rounded_rect(
        Rect::new(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0),
        7.0,
        border,
    );
    draw_rounded_rect(r, 6.0, Theme::BG_INPUT);

    let shown = if value.is_empty() {
        placeholder.to_string()
    } else if masked {
        let len = value.chars().count().min(36);
        "•".repeat(len)
    } else {
        truncate_for_width(fonts, value, r.w - 20.0, 14)
    };

    let text_col = if value.is_empty() {
        Theme::TEXT_MUTED
    } else {
        Theme::TEXT_PRIMARY
    };
    let ty = r.y + r.h * 0.5 + 5.0;
    fonts.text(&shown, r.x + 10.0, ty, 14, text_col, false);

    if focused && ((ui.time * 2.0) as i64 % 2 == 0) {
        let cursor_w = if value.is_empty() {
            0.0
        } else {
            fonts.measure(&shown, 14, false).width
        };
        let cx = (r.x + 11.0 + cursor_w).min(r.x + r.w - 8.0);
        draw_rectangle(cx, r.y + 7.0, 2.0, r.h - 14.0, Theme::CYAN);
    }

    changed
}

pub fn truncate_for_width(fonts: &UiFonts, text: &str, max_w: f32, size: u16) -> String {
    let translated = crate::i18n::tr(fonts.lang, text);
    let text = translated.as_ref();
    if fonts.measure(text, size, false).width <= max_w {
        return text.to_string();
    }
    let char_offsets: Vec<usize> = text.char_indices().map(|(idx, _)| idx).collect();
    if char_offsets.is_empty() {
        return "...".to_string();
    }
    let mut lo = 0usize;
    let mut hi = char_offsets.len();
    let mut buf = String::with_capacity(text.len() + 3);
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        buf.clear();
        let byte_end = if mid < char_offsets.len() {
            char_offsets[mid]
        } else {
            text.len()
        };
        buf.push_str(&text[..byte_end]);
        buf.push_str("...");
        if fonts.measure(&buf, size, false).width <= max_w {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    if lo == 0 {
        "...".to_string()
    } else {
        let byte_end = if lo < char_offsets.len() {
            char_offsets[lo]
        } else {
            text.len()
        };
        format!("{}...", &text[..byte_end])
    }
}

pub fn draw_brand_icon(x: f32, y: f32, size: f32) {
    // Original geometric stacked-box icon representing multi-instance containers
    let s = size * 0.62;
    draw_rounded_rect(
        Rect::new(x + size * 0.34, y, s, s),
        5.0,
        Theme::mix(Theme::BG_SIDEBAR, Theme::INDIGO, 0.85),
    );
    draw_rounded_rect(
        Rect::new(x + size * 0.17, y + size * 0.17, s, s),
        5.0,
        Theme::mix(Theme::BG_SIDEBAR, Theme::CYAN, 0.92),
    );
    draw_rounded_rect(
        Rect::new(x, y + size * 0.34, s, s),
        5.0,
        Theme::EMERALD,
    );
    draw_circle(
        x + s * 0.5,
        y + size * 0.34 + s * 0.5,
        s * 0.19,
        Theme::BG_SIDEBAR,
    );
}

pub fn avatar_color_for(name: &str) -> Color {
    let mut hash: u32 = 5381;
    for b in name.bytes() {
        hash = hash.wrapping_mul(33).wrapping_add(b as u32);
    }
    let palette = [
        Theme::CYAN,
        Theme::EMERALD,
        Theme::INDIGO,
        Theme::AMBER,
        Color::new(0.659, 0.333, 0.969, 1.0),
        Color::new(0.925, 0.282, 0.600, 1.0),
    ];
    palette[(hash as usize) % palette.len()]
}

pub fn arrow_button(ui: &UiState, r: Rect, up: bool, enabled: bool) -> bool {
    let hov = enabled && ui.hovered(r);
    let bg = if !enabled {
        Theme::BG_INPUT
    } else if hov {
        Theme::mix(Theme::BG_CARD_ALT, Theme::CYAN, 0.24)
    } else {
        Theme::BG_CARD
    };
    let bd = if !enabled {
        Theme::BG_CARD
    } else if hov {
        Theme::CYAN
    } else {
        Theme::BORDER
    };
    let fg = if !enabled {
        Theme::TEXT_MUTED
    } else if hov {
        Theme::CYAN
    } else {
        Theme::TEXT_PRIMARY
    };

    draw_rounded_rect(
        Rect::new(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0),
        5.0,
        bd,
    );
    draw_rounded_rect(r, 4.0, bg);

    let cx = r.x + r.w * 0.5;
    let cy = r.y + r.h * 0.5;
    if up {
        draw_triangle(
            vec2(cx, cy - 3.8),
            vec2(cx - 4.8, cy + 3.2),
            vec2(cx + 4.8, cy + 3.2),
            fg,
        );
    } else {
        draw_triangle(
            vec2(cx, cy + 3.8),
            vec2(cx - 4.8, cy - 3.2),
            vec2(cx + 4.8, cy - 3.2),
            fg,
        );
    }

    hov && ui.clicked
}

pub fn decode_circular_avatar_texture(png_bytes: &[u8]) -> Option<Texture2D> {
    let mut img = Image::from_file_with_format(png_bytes, Some(ImageFormat::Png)).ok()?;
    let w = img.width as f32;
    let h = img.height as f32;
    let cx = (w - 1.0) * 0.5;
    let cy = (h - 1.0) * 0.5;
    let rad = w.min(h) * 0.5;

    for y in 0..img.height {
        for x in 0..img.width {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > rad {
                let idx = ((y as usize) * (img.width as usize) + (x as usize)) * 4;
                if idx + 3 < img.bytes.len() {
                    img.bytes[idx + 3] = 0;
                }
            } else if dist > rad - 1.2 {
                let alpha_scale = ((rad - dist) / 1.2).clamp(0.0, 1.0);
                let idx = ((y as usize) * (img.width as usize) + (x as usize)) * 4;
                if idx + 3 < img.bytes.len() {
                    img.bytes[idx + 3] = ((img.bytes[idx + 3] as f32) * alpha_scale) as u8;
                }
            }
        }
    }

    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Linear);
    Some(tex)
}

fn render_brand_icon_rgba(size: usize) -> Vec<u8> {
    fn blend(dst: &mut [u8], r: f32, g: f32, b: f32, a: f32) {
        let inv = 1.0 - a;
        dst[0] = ((r * a + (dst[0] as f32 / 255.0) * inv) * 255.0).clamp(0.0, 255.0) as u8;
        dst[1] = ((g * a + (dst[1] as f32 / 255.0) * inv) * 255.0).clamp(0.0, 255.0) as u8;
        dst[2] = ((b * a + (dst[2] as f32 / 255.0) * inv) * 255.0).clamp(0.0, 255.0) as u8;
        let out_a = (a + (dst[3] as f32 / 255.0) * inv).clamp(0.0, 1.0);
        dst[3] = (out_a * 255.0) as u8;
    }

    fn sdf_rbox(px: f32, py: f32, x: f32, y: f32, w: f32, h: f32, rad: f32) -> f32 {
        let cx = x + w * 0.5;
        let cy = y + h * 0.5;
        let hx = (w * 0.5 - rad).max(0.0);
        let hy = (h * 0.5 - rad).max(0.0);
        let dx = (px - cx).abs() - hx;
        let dy = (py - cy).abs() - hy;
        let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
        let inside = dx.max(dy).min(0.0);
        outside + inside - rad
    }

    let mut pixels = vec![0u8; size * size * 4];
    let s = size as f32;
    let aa = (1.15 / s).max(0.008);
    let layer_s = 0.44;
    let layer_r = 0.09;
    let ox = 0.14;
    let oy = 0.14;

    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / s;
            let v = (y as f32 + 0.5) / s;
            let idx = (y * size + x) * 4;
            let px = &mut pixels[idx..idx + 4];

            let d_bg = sdf_rbox(u, v, 0.04, 0.04, 0.92, 0.92, 0.22);
            if d_bg < aa {
                let cov = ((aa - d_bg) / (2.0 * aa)).clamp(0.0, 1.0);
                let r = 0.075 * (1.0 - v) + 0.043 * v;
                let g = 0.115 * (1.0 - v) + 0.063 * v;
                let b = 0.200 * (1.0 - v) + 0.106 * v;
                blend(px, r, g, b, cov);
            }
            let d1 = sdf_rbox(u, v, ox + 0.28, oy + 0.00, layer_s, layer_s, layer_r);
            if d1 < aa {
                blend(px, 0.388, 0.400, 0.945, ((aa - d1) / (2.0 * aa)).clamp(0.0, 1.0));
            }
            let d2 = sdf_rbox(u, v, ox + 0.14, oy + 0.14, layer_s, layer_s, layer_r);
            if d2 < aa {
                blend(px, 0.220, 0.741, 0.973, ((aa - d2) / (2.0 * aa)).clamp(0.0, 1.0));
            }
            let d3 = sdf_rbox(u, v, ox + 0.00, oy + 0.28, layer_s, layer_s, layer_r);
            if d3 < aa {
                blend(px, 0.063, 0.725, 0.506, ((aa - d3) / (2.0 * aa)).clamp(0.0, 1.0));
            }
            let cx = ox + layer_s * 0.5;
            let cy = oy + 0.28 + layer_s * 0.5;
            let dist = ((u - cx).powi(2) + (v - cy).powi(2)).sqrt() - (layer_s * 0.20);
            if dist < aa {
                blend(px, 0.059, 0.086, 0.145, ((aa - dist) / (2.0 * aa)).clamp(0.0, 1.0));
            }
        }
    }
    pixels
}

pub fn build_window_icon() -> macroquad::window::miniquad::conf::Icon {
    let mut small = [0u8; 16 * 16 * 4];
    let mut medium = [0u8; 32 * 32 * 4];
    let mut big = [0u8; 64 * 64 * 4];
    small.copy_from_slice(&render_brand_icon_rgba(16));
    medium.copy_from_slice(&render_brand_icon_rgba(32));
    big.copy_from_slice(&render_brand_icon_rgba(64));
    macroquad::window::miniquad::conf::Icon { small, medium, big }
}

fn sdf_circle(px: f32, py: f32, cx: f32, cy: f32, r: f32) -> f32 {
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt() - r
}

fn sdf_rbox(px: f32, py: f32, x: f32, y: f32, w: f32, h: f32, rad: f32) -> f32 {
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let hx = (w * 0.5 - rad).max(0.0);
    let hy = (h * 0.5 - rad).max(0.0);
    let dx = (px - cx).abs() - hx;
    let dy = (py - cy).abs() - hy;
    let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
    let inside = dx.max(dy).min(0.0);
    outside + inside - rad
}

fn sdf_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32, half_thick: f32) -> f32 {
    let pax = px - ax;
    let pay = py - ay;
    let bax = bx - ax;
    let bay = by - ay;
    let denom = (bax * bax + bay * bay).max(1e-6);
    let h = ((pax * bax + pay * bay) / denom).clamp(0.0, 1.0);
    ((pax - bax * h).powi(2) + (pay - bay * h).powi(2)).sqrt() - half_thick
}

fn render_tab_icon_texture(tab: crate::models::Tab) -> Texture2D {
    let size = 96usize;
    let mut rgba = vec![0u8; size * size * 4];
    let s = size as f32;
    let aa = 1.45 / s;

    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / s;
            let v = (y as f32 + 0.5) / s;

            let d = match tab {
                crate::models::Tab::Accounts => {
                    // Clean modern user avatar: head circle + smooth arch shoulders
                    let head = sdf_circle(u, v, 0.50, 0.34, 0.145);
                    let body_outer = sdf_rbox(u, v, 0.21, 0.55, 0.58, 0.26, 0.13);
                    let body_cut = -(v - 0.785); // crisp flat bottom edge
                    let body = body_outer.max(-body_cut);
                    head.min(body)
                }
                crate::models::Tab::MultiInstance => {
                    // Two overlapping rounded app windows (back outline + front solid-frame with titlebar)
                    let back_outer = sdf_rbox(u, v, 0.38, 0.19, 0.43, 0.43, 0.08);
                    let back_inner = sdf_rbox(u, v, 0.455, 0.265, 0.28, 0.28, 0.035);
                    let back_frame = back_outer.max(-back_inner);

                    let front_mask = sdf_rbox(u, v, 0.145, 0.345, 0.51, 0.51, 0.10);
                    let back_clipped = back_frame.max(-front_mask);

                    let front_outer = sdf_rbox(u, v, 0.19, 0.39, 0.43, 0.43, 0.08);
                    let front_inner = sdf_rbox(u, v, 0.265, 0.495, 0.28, 0.25, 0.03);
                    let front_frame = front_outer.max(-front_inner);

                    back_clipped.min(front_frame)
                }
                crate::models::Tab::FpsLimiter => {
                    // Precision speedometer gauge arc + tapered needle + hub
                    let cx = 0.50;
                    let cy = 0.57;
                    let rad = 0.31;
                    let dx = u - cx;
                    let dy = v - cy;
                    let ang = dy.atan2(dx); // -PI..PI
                    // Arc spans top 230 degrees: from 145 deg (2.53 rad) clockwise through -90 deg to 35 deg (0.61 rad)
                    let in_arc = !(ang > 0.62 && ang < 2.52);
                    let ring = if in_arc {
                        ((dx * dx + dy * dy).sqrt() - rad).abs() - 0.040
                    } else {
                        let cap1 = sdf_circle(u, v, cx + (0.62f32).cos() * rad, cy + (0.62f32).sin() * rad, 0.040);
                        let cap2 = sdf_circle(u, v, cx + (2.52f32).cos() * rad, cy + (2.52f32).sin() * rad, 0.040);
                        cap1.min(cap2)
                    };
                    let na = -0.68f32;
                    let needle = sdf_segment(
                        u,
                        v,
                        cx,
                        cy,
                        cx + na.cos() * 0.23,
                        cy + na.sin() * 0.23,
                        0.036,
                    );
                    let hub = sdf_circle(u, v, cx, cy, 0.072);
                    ring.min(needle).min(hub)
                }
                crate::models::Tab::RobloxConfig => {
                    // 3 crisp equalizer / configuration sliders with circular knobs
                    let rows: [(f32, f32); 3] = [(0.27, 0.36), (0.50, 0.65), (0.73, 0.44)];
                    let mut best = 1e9f32;
                    for (ry, kx) in rows {
                        let track = sdf_segment(u, v, 0.19, ry, 0.81, ry, 0.030);
                        let knob_outer = sdf_circle(u, v, kx, ry, 0.088);
                        let knob_hole = sdf_circle(u, v, kx, ry, 0.036);
                        let knob = knob_outer.max(-knob_hole);
                        let track_cut = track.max(-knob_outer);
                        best = best.min(track_cut).min(knob);
                    }
                    best
                }
                crate::models::Tab::AntiAfk => {
                    // Smooth clock ring + crisp hands + center dot
                    let cx = 0.50;
                    let cy = 0.50;
                    let ring = (sdf_circle(u, v, cx, cy, 0.31)).abs() - 0.038;
                    let h1 = sdf_segment(u, v, cx, cy, cx, cy - 0.175, 0.034);
                    let h2 = sdf_segment(u, v, cx, cy, cx + 0.145, cy + 0.065, 0.034);
                    let hub = sdf_circle(u, v, cx, cy, 0.052);
                    ring.min(h1).min(h2).min(hub)
                }
                crate::models::Tab::PerfMonitor => {
                    // Smooth anti-aliased ECG / telemetry pulse waveform
                    let pts: [(f32, f32); 6] = [
                        (0.15, 0.52),
                        (0.32, 0.52),
                        (0.43, 0.24),
                        (0.57, 0.76),
                        (0.68, 0.44),
                        (0.85, 0.44),
                    ];
                    let mut best = 1e9f32;
                    for w in pts.windows(2) {
                        best = best.min(sdf_segment(u, v, w[0].0, w[0].1, w[1].0, w[1].1, 0.042));
                    }
                    best
                }
                crate::models::Tab::AppSettings => {
                    // Precision 8-tooth cogwheel gear with smooth outer silhouette and inner bore
                    let cx = 0.50;
                    let cy = 0.50;
                    let body = sdf_circle(u, v, cx, cy, 0.255);
                    let mut gear = body;
                    for i in 0..8 {
                        let a = (i as f32) * (std::f32::consts::TAU / 8.0);
                        let tooth = sdf_segment(
                            u,
                            v,
                            cx + a.cos() * 0.18,
                            cy + a.sin() * 0.18,
                            cx + a.cos() * 0.315,
                            cy + a.sin() * 0.315,
                            0.056,
                        );
                        gear = gear.min(tooth);
                    }
                    let bore = sdf_circle(u, v, cx, cy, 0.125);
                    gear.max(-bore)
                }
            };

            let cov = ((aa - d) / (2.0 * aa)).clamp(0.0, 1.0);
            if cov > 0.001 {
                let idx = (y * size + x) * 4;
                rgba[idx] = 255;
                rgba[idx + 1] = 255;
                rgba[idx + 2] = 255;
                rgba[idx + 3] = (cov * 255.0).round() as u8;
            }
        }
    }

    let tex = Texture2D::from_rgba8(size as u16, size as u16, &rgba);
    tex.set_filter(FilterMode::Linear);
    tex
}

fn build_all_tab_icon_textures() -> [Texture2D; 7] {
    [
        render_tab_icon_texture(crate::models::Tab::Accounts),
        render_tab_icon_texture(crate::models::Tab::MultiInstance),
        render_tab_icon_texture(crate::models::Tab::FpsLimiter),
        render_tab_icon_texture(crate::models::Tab::RobloxConfig),
        render_tab_icon_texture(crate::models::Tab::AntiAfk),
        render_tab_icon_texture(crate::models::Tab::PerfMonitor),
        render_tab_icon_texture(crate::models::Tab::AppSettings),
    ]
}
