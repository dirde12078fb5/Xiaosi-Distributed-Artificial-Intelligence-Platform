use egui::Color32;

/// 解析 #RRGGBB 颜色，与 Python 原版主题字典一致。
pub fn c(hex: &str) -> Color32 {
    let hex = hex.trim_start_matches('#');
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
    Color32::from_rgb(r, g, b)
}

/// 线性插值颜色，供开关、悬停与导航指示条动画使用。
pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

#[derive(Clone)]
pub struct Theme {
    pub id: String,
    pub dark: bool,
    pub bg: Color32,
    pub text: Color32,
    pub secondary: Color32,
    pub accent: Color32,
    pub accent_fg: Color32,
    pub accent_soft: Color32,
    pub accent_light: Color32,
    pub button_hover: Color32,
    pub hover_bg: Color32,
    pub active_bg: Color32,
    pub card_bg: Color32,
    pub card_border: Color32,
    #[allow(dead_code)]
    pub panel_bg: Color32,
    pub input_bg: Color32,
    pub border: Color32,
    #[allow(dead_code)]
    pub separator: Color32,
    pub sidebar_bg: Color32,
    pub sidebar_active_bg: Color32,
    pub sidebar_separator: Color32,
    pub nav_indicator: Color32,
    pub table_header_bg: Color32,
    pub table_header_fg: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub error: Color32,
    pub chart_cpu: Color32,
    pub chart_mem: Color32,
    pub chart_disk: Color32,
    pub chart_net: Color32,
    pub chart_gpu: Color32,
    pub chart_bg: Color32,
}

/// 主题变体清单：(id, 中文名, 英文名)，顺序与 Python 原版 THEME_ORDER 对齐。
pub const VARIANTS: &[(&str, &str, &str)] = &[
    ("auto", "跟随系统", "Auto"),
    ("light", "浅色", "Light"),
    ("white", "纯白", "White"),
    ("white-amber", "纯白 · 琥珀", "White Amber"),
    ("white-green", "纯白 · 森林", "White Green"),
    ("white-purple", "纯白 · 紫罗兰", "White Purple"),
    ("white-neutral", "纯白 · 中性", "White Neutral"),
    ("white-rose", "纯白 · 玫瑰", "White Rose"),
    ("dark", "深色", "Dark"),
    ("dark-amber", "深色 · 琥珀", "Dark Amber"),
    ("dark-holiday", "节日 · 橙金", "Holiday Amber"),
    ("dark-anime", "二次元 · 星云", "Anime Nebula"),
    ("dark-green", "深色 · 翡翠", "Dark Green"),
    ("dark-purple", "深色 · 紫罗兰", "Dark Purple"),
    ("dark-neutral", "深色 · 中性", "Dark Neutral"),
    ("dark-rose", "深色 · 玫瑰", "Dark Rose"),
];

pub fn variant_label(id: &str, zh: bool) -> String {
    VARIANTS
        .iter()
        .find(|(vid, _, _)| *vid == id)
        .map(|(_, cn, en)| if zh { (*cn).to_owned() } else { (*en).to_owned() })
        .unwrap_or_else(|| id.to_owned())
}

/// 依据变体 id 构建主题；auto 跟随系统浅色/深色判断。
pub fn build(id: &str, system_light: bool) -> Theme {
    let id = if id.is_empty() || id == "auto" {
        if system_light {
            "light"
        } else {
            "dark"
        }
    } else {
        id
    };
    let mut theme = match id {
        "light" | "light-blue" | "light-orange" => light_base(),
        "white" | "white-amber" | "white-green" | "white-purple" | "white-neutral"
        | "white-rose" | "white-blue" | "white-yellow" => white_base(),
        "dark-anime" => anime_base(),
        _ => dark_base(),
    };

    theme = match id {
        "light-blue" | "light-orange" => with_accent(
            theme, "#005fb8", "#ffffff", "#196cc4", "#3183cc", "#e5f1fb", "#e5f1fb",
        ),
        "white-amber" | "white-yellow" => with_accent(
            theme, "#b45309", "#ffffff", "#92400e", "#d97706", "#fef3c7", "#fef3c7",
        ),
        "white-green" => with_accent(
            theme, "#047857", "#ffffff", "#065f46", "#10b981", "#d1fae5", "#d1fae5",
        ),
        "white-purple" => with_accent(
            theme, "#6d28d9", "#ffffff", "#5b21b6", "#8b5cf6", "#ede9fe", "#ede9fe",
        ),
        "white-neutral" => with_accent(
            theme, "#4b5563", "#ffffff", "#374151", "#6b7280", "#e5e7eb", "#e5e7eb",
        ),
        "white-rose" => with_accent(
            theme, "#be123c", "#ffffff", "#9f1239", "#f43f5e", "#ffe4e6", "#ffe4e6",
        ),
        "dark-blue" | "dark-orange" => with_accent(
            theme, "#4cc2ff", "#00344d", "#6fd0ff", "#6fd0ff", "#1f3b4d", "#1f3b4d",
        ),
        "dark-amber" => with_accent(
            theme, "#fbbf24", "#1c1917", "#fcd34d", "#f59e0b", "#78350f", "#78350f",
        ),
        "dark-holiday" => with_accent(
            theme, "#ff963f", "#211f1d", "#ffb35e", "#f2ad4b", "#4c2e1b", "#4c2e1b",
        ),
        "dark-anime" => with_accent(
            theme, "#ff79c6", "#25172c", "#ff9bd4", "#8be9fd", "#3b2a50", "#3b2a50",
        ),
        "dark-green" => with_accent(
            theme, "#34d399", "#052e16", "#6ee7b7", "#10b981", "#064e3b", "#064e3b",
        ),
        "dark-purple" => with_accent(
            theme, "#a78bfa", "#1c1917", "#c4b5fd", "#8b5cf6", "#4c1d95", "#4c1d95",
        ),
        "dark-neutral" => with_accent(
            theme, "#e5e7eb", "#1c1917", "#f3f4f6", "#d1d5db", "#374151", "#374151",
        ),
        "dark-rose" => with_accent(
            theme, "#fb7185", "#1c1917", "#fda4af", "#f43f5e", "#881337", "#881337",
        ),
        _ => theme,
    };

    theme.id = id.to_owned();
    theme.nav_indicator = theme.accent;
    theme
}

fn with_accent(
    mut theme: Theme,
    accent: &str,
    accent_fg: &str,
    button_hover: &str,
    accent_soft: &str,
    accent_light: &str,
    sidebar_active: &str,
) -> Theme {
    theme.accent = c(accent);
    theme.accent_fg = c(accent_fg);
    theme.button_hover = c(button_hover);
    theme.accent_soft = c(accent_soft);
    theme.accent_light = c(accent_light);
    theme.sidebar_active_bg = c(sidebar_active);
    theme.nav_indicator = c(accent);
    theme
}

fn light_base() -> Theme {
    let mut t = Theme {
        id: "light".into(),
        dark: false,
        bg: c("#f3f3f3"),
        text: c("#1b1b1b"),
        secondary: c("#5d5d5d"),
        accent: c("#005fb8"),
        accent_fg: c("#ffffff"),
        accent_soft: c("#3183cc"),
        accent_light: c("#e5f1fb"),
        button_hover: c("#196cc4"),
        hover_bg: c("#f5f5f5"),
        active_bg: c("#ebebeb"),
        card_bg: c("#ffffff"),
        card_border: c("#e8e8e8"),
        panel_bg: c("#ffffff"),
        input_bg: c("#fbfbfb"),
        border: c("#e5e5e5"),
        separator: c("#e5e5e5"),
        sidebar_bg: c("#f3f3f3"),
        sidebar_active_bg: c("#ebebeb"),
        sidebar_separator: c("#e5e5e5"),
        nav_indicator: c("#005fb8"),
        table_header_bg: c("#fafafa"),
        table_header_fg: c("#5d5d5d"),
        success: c("#0f7b0f"),
        warning: c("#9d5d00"),
        error: c("#c42b1c"),
        chart_cpu: c("#0891b2"),
        chart_mem: c("#7c3aed"),
        chart_disk: c("#b45309"),
        chart_net: c("#15803d"),
        chart_gpu: c("#be185d"),
        chart_bg: c("#f7f8fa"),
    };
    t.nav_indicator = t.accent;
    t
}

fn white_base() -> Theme {
    let mut t = Theme {
        id: "white".into(),
        dark: false,
        bg: c("#ffffff"),
        text: c("#1b1b1b"),
        secondary: c("#5d5d5d"),
        accent: c("#005fb8"),
        accent_fg: c("#ffffff"),
        accent_soft: c("#3183cc"),
        accent_light: c("#e5f1fb"),
        button_hover: c("#196cc4"),
        hover_bg: c("#f7f7f7"),
        active_bg: c("#ededed"),
        card_bg: c("#ffffff"),
        card_border: c("#e5e5e5"),
        panel_bg: c("#ffffff"),
        input_bg: c("#fbfbfb"),
        border: c("#e5e5e5"),
        separator: c("#e5e5e5"),
        sidebar_bg: c("#ffffff"),
        sidebar_active_bg: c("#f0f0f0"),
        sidebar_separator: c("#e5e5e5"),
        nav_indicator: c("#005fb8"),
        table_header_bg: c("#fafafa"),
        table_header_fg: c("#5d5d5d"),
        success: c("#0f7b0f"),
        warning: c("#9d5d00"),
        error: c("#c42b1c"),
        chart_cpu: c("#0891b2"),
        chart_mem: c("#7c3aed"),
        chart_disk: c("#b45309"),
        chart_net: c("#15803d"),
        chart_gpu: c("#be185d"),
        chart_bg: c("#f7f8fa"),
    };
    t.nav_indicator = t.accent;
    t
}

/// 深色主题对齐原版 12 Ultra 的 Windows 11 Fluent 取值：
/// #202020 底、#2b2b2b 卡片、#3d3d3d 描边、#4cc2ff 强调色。
fn dark_base() -> Theme {
    let mut t = Theme {
        id: "dark".into(),
        dark: true,
        bg: c("#202020"),
        text: c("#ffffff"),
        secondary: c("#c5c5c5"),
        accent: c("#4cc2ff"),
        accent_fg: c("#00344d"),
        accent_soft: c("#6fd0ff"),
        accent_light: c("#1f3b4d"),
        button_hover: c("#6fd0ff"),
        hover_bg: c("#333333"),
        active_bg: c("#3d3d3d"),
        card_bg: c("#2b2b2b"),
        card_border: c("#3d3d3d"),
        panel_bg: c("#2b2b2b"),
        input_bg: c("#2d2d2d"),
        border: c("#3d3d3d"),
        separator: c("#3d3d3d"),
        sidebar_bg: c("#202020"),
        sidebar_active_bg: c("#2d2d2d"),
        sidebar_separator: c("#3d3d3d"),
        nav_indicator: c("#4cc2ff"),
        table_header_bg: c("#272727"),
        table_header_fg: c("#c5c5c5"),
        success: c("#6ccb5f"),
        warning: c("#fce100"),
        error: c("#ff99a4"),
        chart_cpu: c("#22d3ee"),
        chart_mem: c("#c4b5fd"),
        chart_disk: c("#fbbf24"),
        chart_net: c("#4ade80"),
        chart_gpu: c("#f472b6"),
        chart_bg: c("#272727"),
    };
    t.nav_indicator = t.accent;
    t
}

/// 暗紫底色与粉 / 青强调色，供二次元星云主题使用。
fn anime_base() -> Theme {
    let mut t = dark_base();
    t.id = "dark-anime".into();
    t.bg = c("#1e1928");
    t.text = c("#fff3fb");
    t.secondary = c("#cbbbd7");
    t.hover_bg = c("#30283d");
    t.active_bg = c("#3a2f49");
    t.card_bg = c("#292238");
    t.card_border = c("#453753");
    t.panel_bg = c("#242033");
    t.input_bg = c("#211c31");
    t.border = c("#453753");
    t.separator = c("#453753");
    t.sidebar_bg = c("#1b1725");
    t.sidebar_active_bg = c("#392844");
    t.sidebar_separator = c("#40344f");
    t.table_header_bg = c("#302840");
    t.table_header_fg = c("#dcc9e8");
    t.success = c("#8de0bd");
    t.warning = c("#ffd979");
    t.error = c("#ff8fa7");
    t.chart_cpu = c("#ff79c6");
    t.chart_mem = c("#8be9fd");
    t.chart_disk = c("#ffd166");
    t.chart_net = c("#8de0bd");
    t.chart_gpu = c("#bd93f9");
    t.chart_bg = c("#201a2d");
    t
}
