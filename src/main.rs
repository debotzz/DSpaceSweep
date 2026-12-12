#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{
    self, Align, Color32, CursorIcon, FontId, Layout, Rect, RichText, Rounding, ScrollArea, Stroke, Vec2,
};
use eframe::egui::text::{LayoutJob, TextWrapping};
use eframe::egui::Margin;
use eframe::egui::ThemePreference;
use rfd::FileDialog;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use walkdir::WalkDir;

const APP_NAME: &str = "DSpaceSweep";
const APP_VERSION: &str = "1.1.0";
const APP_AUTHOR: &str = "Developed by DEBOTZ";
const GITHUB_RELEASES_URL: &str = "https://github.com/debotzz/DSpaceSweep/releases";

// ============ WARNA ============
mod theme {
    use eframe::egui::Color32;
    use std::sync::atomic::{AtomicBool, Ordering};

    static LIGHT: AtomicBool = AtomicBool::new(false);

    pub fn set_light(light: bool) {
        LIGHT.store(light, Ordering::Relaxed);
    }

    pub fn is_light() -> bool {
        LIGHT.load(Ordering::Relaxed)
    }

    /// Terima warna versi gelap, kembalikan pasangannya sesuai tema aktif.
    pub fn c(r: u8, g: u8, b: u8) -> Color32 {
        if !is_light() {
            return Color32::from_rgb(r, g, b);
        }
        let (r, g, b) = match (r, g, b) {
            (13, 15, 20) => (243, 245, 249),
            (15, 17, 23) => (243, 245, 249),
            (17, 20, 27) => (248, 250, 252),
            (18, 21, 28) => (255, 255, 255),
            (20, 23, 31) => (255, 255, 255),
            (23, 27, 36) => (255, 255, 255),
            (24, 28, 38) => (255, 255, 255),
            (28, 33, 44) => (232, 237, 244),
            (30, 35, 48) => (237, 240, 245),
            (30, 36, 48) => (241, 244, 248),
            (36, 42, 56) => (232, 237, 244),
            (44, 52, 70) => (226, 234, 247),
            (31, 37, 50) => (236, 242, 252),
            (26, 40, 66) => (219, 234, 254),
            (30, 58, 116) => (191, 219, 254),
            (38, 44, 58) => (214, 220, 230),
            (33, 38, 50) => (214, 220, 230),
            (28, 33, 45) => (228, 232, 240),
            (30, 35, 46) => (228, 232, 240),
            (62, 72, 92) => (186, 196, 212),
            (232, 237, 245) => (23, 30, 44),
            (148, 163, 184) => (71, 85, 105),
            (110, 125, 148) => (100, 116, 139),
            (96, 165, 250) => (29, 78, 216),
            (147, 197, 253) => (29, 78, 216),
            (251, 191, 36) => (180, 83, 9),
            (248, 113, 113) => (185, 28, 28),
            (74, 222, 128) => (21, 128, 61),
            other => other,
        };
        Color32::from_rgb(r, g, b)
    }

    /// Teks paling tegas (judul): putih di tema gelap, hampir hitam di tema terang.
    pub fn strong() -> Color32 {
        if is_light() {
            Color32::from_rgb(15, 23, 42)
        } else {
            Color32::WHITE
        }
    }

    #[allow(non_snake_case)]
    pub fn BG_APP() -> Color32 {
        c(13, 15, 20)
    }
    #[allow(non_snake_case)]
    pub fn BG_PANEL() -> Color32 {
        c(18, 21, 28)
    }
    #[allow(non_snake_case)]
    pub fn BG_ELEVATED() -> Color32 {
        c(28, 33, 44)
    }
    #[allow(non_snake_case)]
    pub fn BG_ROW() -> Color32 {
        c(20, 23, 31)
    }
    #[allow(non_snake_case)]
    pub fn BG_ROW_ALT() -> Color32 {
        c(17, 20, 27)
    }
    #[allow(non_snake_case)]
    pub fn BG_HOVER() -> Color32 {
        c(31, 37, 50)
    }
    #[allow(non_snake_case)]
    pub fn BG_CHECKED() -> Color32 {
        c(26, 40, 66)
    }
    #[allow(non_snake_case)]
    pub fn BORDER() -> Color32 {
        c(38, 44, 58)
    }
    #[allow(non_snake_case)]
    pub fn BORDER_SUBTLE() -> Color32 {
        c(28, 33, 45)
    }
    #[allow(non_snake_case)]
    pub fn TEXT_PRIMARY() -> Color32 {
        c(232, 237, 245)
    }
    #[allow(non_snake_case)]
    pub fn TEXT_SECONDARY() -> Color32 {
        c(148, 163, 184)
    }
    #[allow(non_snake_case)]
    pub fn TEXT_MUTED() -> Color32 {
        c(110, 125, 148)
    }
    #[allow(non_snake_case)]
    pub fn ACCENT_HOVER() -> Color32 {
        c(96, 165, 250)
    }
    #[allow(non_snake_case)]
    pub fn ACCENT_SOFT() -> Color32 {
        c(30, 58, 116)
    }
    #[allow(non_snake_case)]
    pub fn WARN() -> Color32 {
        c(251, 191, 36)
    }
    #[allow(non_snake_case)]
    pub fn HUGE() -> Color32 {
        c(248, 113, 113)
    }
}

// ============ UKURAN TABEL ============
mod table {
    pub const HEADER_H: f32 = 36.0;
    pub const ROW_H: f32 = 34.0;
    pub const PAD_X: f32 = 12.0;
    pub const GAP: f32 = 16.0;
    pub const CHECK_W: f32 = 24.0;
    pub const KIND_W: f32 = 70.0;
    pub const SIZE_W: f32 = 100.0;
    pub const NAME_MIN_W: f32 = 180.0;
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ItemKind {
    Folder,
    File,
}

impl ItemKind {
    fn label(self) -> &'static str {
        match self {
            ItemKind::Folder => "Folder",
            ItemKind::File => "File",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FilterKind {
    All,
    OnlyFolder,
    OnlyFile,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SortColumn {
    Size,
    Kind,
    Name,
}

#[derive(Clone)]
struct ScanEntry {
    size_bytes: u64,
    name: String,
    kind: ItemKind,
    path: PathBuf,
}

enum ScanMsg {
    Done(Vec<ScanEntry>),
}

struct SpaceSweepApp {
    target_path: String,
    min_mb_input: String,
    filter_kind: FilterKind,
    ext_filter_input: String,
    search_query: String,
    sort_col: SortColumn,
    sort_desc: bool,
    items: Vec<ScanEntry>,
    checked_paths: Vec<PathBuf>,
    focused_paths: Vec<PathBuf>,
    is_scanning: bool,
    status_text: String,
    rx: Option<Receiver<ScanMsg>>,
    confirm_delete_open: bool,
    about_open: bool,
    update_open: bool,
    access_help_open: bool,
    theme_open: bool,
    theme_choice: ThemePreference,
}

impl Default for SpaceSweepApp {
    fn default() -> Self {
        Self {
            target_path: String::new(),
            min_mb_input: "10".to_string(),
            filter_kind: FilterKind::All,
            ext_filter_input: String::new(),
            search_query: String::new(),
            sort_col: SortColumn::Size,
            sort_desc: true,
            items: Vec::new(),
            checked_paths: Vec::new(),
            focused_paths: Vec::new(),
            is_scanning: false,
            status_text: "Siap. Pilih folder target untuk mulai memindai.".to_string(),
            rx: None,
            confirm_delete_open: false,
            about_open: false,
            update_open: false,
            access_help_open: false,
            theme_open: false,
            theme_choice: load_theme(),
        }
    }
}

impl SpaceSweepApp {
    fn apply_pro_theme(&self, ctx: &egui::Context) {
        let mut visuals = if theme::is_light() {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        visuals.panel_fill = theme::c(15, 17, 23);
        visuals.window_fill = theme::c(20, 23, 31);
        visuals.extreme_bg_color = theme::c(24, 28, 38);
        visuals.faint_bg_color = theme::c(30, 35, 48);
        visuals.selection.bg_fill = theme::c(59, 130, 246);
        visuals.selection.stroke = egui::Stroke::new(1.5_f32, Color32::WHITE);

        visuals.widgets.noninteractive.rounding = egui::Rounding::same(8.0);
        visuals.widgets.noninteractive.bg_fill = theme::c(23, 27, 36);
        visuals.widgets.noninteractive.bg_stroke =
            egui::Stroke::new(1.0_f32, theme::c(38, 44, 58));

        visuals.widgets.inactive.rounding = egui::Rounding::same(6.0);
        visuals.widgets.inactive.bg_fill = theme::c(30, 36, 48);
        visuals.widgets.inactive.bg_stroke =
            egui::Stroke::new(1.0_f32, theme::c(62, 72, 92));

        visuals.widgets.hovered.rounding = egui::Rounding::same(6.0);
        visuals.widgets.hovered.bg_fill = theme::c(44, 52, 70);
        visuals.widgets.hovered.bg_stroke =
            egui::Stroke::new(1.5_f32, theme::c(96, 165, 250));

        visuals.widgets.active.rounding = egui::Rounding::same(6.0);
        visuals.widgets.active.bg_fill = theme::c(59, 130, 246);
        visuals.widgets.active.bg_stroke = egui::Stroke::new(1.5_f32, Color32::WHITE);

        visuals.widgets.active.fg_stroke.color = Color32::WHITE;
        ctx.set_visuals(visuals);

        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = Vec2::new(8.0, 6.0);
        style.spacing.button_padding = Vec2::new(14.0, 6.0);
        style.spacing.interact_size.y = 30.0;
        ctx.set_style(style);
    }

    fn pick_target_folder(&mut self) {
        if let Some(picked) = FileDialog::new().pick_folder() {
            self.target_path = picked.display().to_string();
        }
    }

    fn restart_table_state(&mut self) {
        self.rx = None;
        self.is_scanning = false;
        self.items.clear();
        self.checked_paths.clear();
        self.focused_paths.clear();
        self.search_query.clear();
        self.ext_filter_input.clear();
        self.filter_kind = FilterKind::All;
        self.sort_col = SortColumn::Size;
        self.sort_desc = true;
        self.status_text = "Tabel di-reset. Siap memindai ulang.".to_string();
    }

    fn parse_extensions(&self) -> Vec<String> {
        self.ext_filter_input
            .split(',')
            .map(|part| part.trim().trim_start_matches('.').to_lowercase())
            .filter(|ext| !ext.is_empty())
            .collect()
    }

    fn matches_extension(&self, item: &ScanEntry, allowed_exts: &[String]) -> bool {
        if allowed_exts.is_empty() {
            return true;
        }
        if item.kind != ItemKind::File {
            return false;
        }
        let file_ext = item
            .path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .unwrap_or_default();

        !file_ext.is_empty() && allowed_exts.iter().any(|ext| ext == &file_ext)
    }

    fn start_scan(&mut self, ctx: &egui::Context) {
        let trimmed = self.target_path.trim().to_string();
        if trimmed.is_empty() || !Path::new(&trimmed).exists() {
            self.status_text = "Pilih folder target yang valid terlebih dahulu.".to_string();
            return;
        }
        if self.is_scanning {
            return;
        }

        self.is_scanning = true;
        self.items.clear();
        self.checked_paths.clear();
        self.focused_paths.clear();
        self.status_text = "Sedang memindai ukuran folder dan file...".to_string();

        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let ctx_clone = ctx.clone();
        let root_path = PathBuf::from(trimmed);

        thread::spawn(move || {
            let entries = scan_directory(&root_path);
            let _ = tx.send(ScanMsg::Done(entries));
            ctx_clone.request_repaint();
        });
    }

    fn filtered_items(&self) -> Vec<ScanEntry> {
        let min_mb: f64 = self
            .min_mb_input
            .trim()
            .parse::<f64>()
            .unwrap_or(0.0_f64)
            .max(0.0_f64);
        let min_bytes = (min_mb * 1024.0 * 1024.0) as u64;
        let q = self.search_query.trim().to_lowercase();
        let allowed_exts = self.parse_extensions();

        let mut list: Vec<ScanEntry> = self
            .items
            .iter()
            .filter(|item| {
                if item.size_bytes < min_bytes {
                    return false;
                }
                match self.filter_kind {
                    FilterKind::All => {}
                    FilterKind::OnlyFolder if item.kind != ItemKind::Folder => return false,
                    FilterKind::OnlyFile if item.kind != ItemKind::File => return false,
                    _ => {}
                }
                if !self.matches_extension(item, &allowed_exts) {
                    return false;
                }
                if !q.is_empty()
                    && !item.name.to_lowercase().contains(&q)
                    && !item.path.to_string_lossy().to_lowercase().contains(&q)
                {
                    return false;
                }
                true
            })
            .cloned()
            .collect();

        list.sort_by(|a, b| {
            let ord = match self.sort_col {
                SortColumn::Size => a.size_bytes.cmp(&b.size_bytes),
                SortColumn::Kind => a.kind.label().cmp(b.kind.label()),
                SortColumn::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            };
            if self.sort_desc {
                ord.reverse()
            } else {
                ord
            }
        });

        list
    }

    fn toggle_sort(&mut self, col: SortColumn) {
        if self.sort_col == col {
            self.sort_desc = !self.sort_desc;
        } else {
            self.sort_col = col;
            self.sort_desc = matches!(col, SortColumn::Size);
        }
    }

    fn sort_indicator(&self, col: SortColumn) -> &'static str {
        if self.sort_col != col {
            ""
        } else if self.sort_desc {
            "  ⏷"
        } else {
            "  ⏶"
        }
    }

    fn is_checked(&self, path: &Path) -> bool {
        self.checked_paths.iter().any(|p| p == path)
    }

    fn set_checked(&mut self, path: &Path, checked: bool) {
        if checked {
            if !self.is_checked(path) {
                self.checked_paths.push(path.to_path_buf());
            }
        } else {
            self.checked_paths.retain(|p| p != path);
        }
    }

    fn is_focused(&self, path: &Path) -> bool {
        self.focused_paths.iter().any(|p| p == path)
    }

    fn handle_row_click(&mut self, path: &Path, ctrl_pressed: bool) {
        if ctrl_pressed {
            if self.is_focused(path) {
                self.focused_paths.retain(|p| p != path);
            } else {
                self.focused_paths.push(path.to_path_buf());
            }

            if self.focused_paths.len() >= 2 {
                let to_check = self.focused_paths.clone();
                for fp in to_check {
                    self.set_checked(&fp, true);
                }
            }
        } else {
            self.focused_paths = vec![path.to_path_buf()];
        }
    }

    fn draw_table(&mut self, ui: &mut egui::Ui, rows: &[ScanEntry], ctrl: bool) {
        let checked: HashSet<PathBuf> = self.checked_paths.iter().cloned().collect();
        let focused: HashSet<PathBuf> = self.focused_paths.iter().cloned().collect();

        ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
        ui.spacing_mut().item_spacing.y = 0.0;
        let scrollbar_w = ui.spacing().scroll.allocated_width();

        // ----- Header -----
        let (header, _) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), table::HEADER_H),
            egui::Sense::hover(),
        );
        ui.painter().rect_filled(header, Rounding::same(6.0), theme::BG_ELEVATED());
        // Kurangi lebar scrollbar agar sejajar dengan baris
        let mut usable = header;
        usable.max.x -= scrollbar_w;
        let c = columns(usable);

        let mut all = !rows.is_empty() && rows.iter().all(|i| checked.contains(&i.path));
        if cell_checkbox(ui, c.check, &mut all) {
            if all {
                for item in rows {
                    if !checked.contains(&item.path) {
                        self.checked_paths.push(item.path.clone());
                    }
                }
            } else {
                let shown: HashSet<&PathBuf> = rows.iter().map(|i| &i.path).collect();
                self.checked_paths.retain(|p| !shown.contains(p));
            }
        }

        let headers = [
            (c.name, "NAMA", Some(SortColumn::Name), Align::Min),
            (c.kind, "TIPE", Some(SortColumn::Kind), Align::Min),
            (c.size, "UKURAN", Some(SortColumn::Size), Align::Max),
            (c.path, "LOKASI", None, Align::Min),
        ];
        for (rect, title, sort, align) in headers {
            let mut label = title.to_string();
            let mut color = theme::TEXT_SECONDARY();
            if let Some(col) = sort {
                label.push_str(self.sort_indicator(col));
                let resp = ui
                    .interact(rect, egui::Id::new(("header", title)), egui::Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand);
                if resp.hovered() || self.sort_col == col {
                    color = theme::TEXT_PRIMARY();
                }
                if resp.clicked() {
                    self.toggle_sort(col);
                }
            }
            paint_text(ui, rect, &label, 11.0, color, align);
        }

        // Jarak kecil agar baris yang di-scroll tidak menimpa header
        ui.add_space(4.0);

        // ----- Keadaan kosong -----
        if rows.is_empty() {
            let message = if self.is_scanning {
                "Sedang memindai..."
            } else if self.items.is_empty() {
                "Belum ada data. Pilih folder lalu klik Mulai Scan."
            } else {
                "Tidak ada item yang cocok dengan filter."
            };
            ui.add_space(48.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(message).size(13.0).color(theme::TEXT_MUTED()));
            });
            return;
        }

        // ----- Baris (hanya yang terlihat digambar, tetap ringan untuk ribuan file) -----
        let mut clicked_row: Option<PathBuf> = None;
        let mut open_row: Option<(PathBuf, ItemKind)> = None;
        let mut trash_row: Option<PathBuf> = None;
        ScrollArea::vertical()
            .id_salt("dspacesweep_table")
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .show_rows(ui, table::ROW_H, rows.len(), |ui, range| {
                for idx in range {
                    let item = &rows[idx];
                    let mut is_checked = checked.contains(&item.path);
                    let (rect, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), table::ROW_H),
                        egui::Sense::hover(),
                    );
                    let resp = ui.interact(
                        rect,
                        egui::Id::new(("row", &item.path)),
                        egui::Sense::click(),
                    );

                    let bg = if focused.contains(&item.path) {
                        theme::ACCENT_SOFT()
                    } else if is_checked {
                        theme::BG_CHECKED()
                    } else if resp.hovered() {
                        theme::BG_HOVER()
                    } else if idx % 2 == 0 {
                        theme::BG_ROW()
                    } else {
                        theme::BG_ROW_ALT()
                    };
                    ui.painter().rect_filled(rect, Rounding::ZERO, bg);
                    ui.painter().hline(
                        rect.x_range(),
                        rect.bottom() - 0.5,
                        Stroke::new(1.0_f32, theme::BORDER_SUBTLE()),
                    );

                    if resp.clicked() {
                        clicked_row = Some(item.path.clone());
                    }
                    let path_text = item.path.display().to_string();
                    if resp.secondary_clicked() && !focused.contains(&item.path) {
                        clicked_row = Some(item.path.clone());
                    }
                    resp.on_hover_text(&path_text).context_menu(|ui| {
                        ui.set_min_width(210.0);
                        if ui.button("Buka Folder").clicked() {
                            open_row = Some((item.path.clone(), item.kind));
                            ui.close_menu();
                        }
                        ui.separator();
                        let label = if is_checked && checked.len() > 1 {
                            format!("Kirim {} item ke Recycle Bin", checked.len())
                        } else {
                            "Kirim ke Recycle Bin".to_string()
                        };
                        if ui.button(label).clicked() {
                            trash_row = Some(item.path.clone());
                            ui.close_menu();
                        }
                    });

                    let c = columns(rect);
                    if cell_checkbox(ui, c.check, &mut is_checked) {
                        self.set_checked(&item.path, is_checked);
                    }

                    let size_color = if item.size_bytes >= 1024 * 1024 * 1024 {
                        theme::HUGE()
                    } else if item.size_bytes >= 100 * 1024 * 1024 {
                        theme::WARN()
                    } else {
                        theme::TEXT_PRIMARY()
                    };
                    paint_text(ui, c.name, &item.name, 13.0, theme::TEXT_PRIMARY(), Align::Min);
                    paint_text(ui, c.kind, item.kind.label(), 12.0, theme::TEXT_SECONDARY(), Align::Min);
                    paint_text(ui, c.size, &format_bytes(item.size_bytes), 12.5, size_color, Align::Max);
                    paint_text(ui, c.path, &path_text, 11.5, theme::TEXT_MUTED(), Align::Min);
                }
            });

        if let Some(p) = clicked_row {
            self.handle_row_click(&p, ctrl);
        }
        if let Some((path, kind)) = open_row {
            Self::open_folder(&path, kind);
        }
        if let Some(path) = trash_row {
            // Baris yang belum dicentang: hanya item itu yang akan dihapus
            if !self.is_checked(&path) {
                self.checked_paths = vec![path];
            }
            self.confirm_delete_open = true;
        }
    }

    fn checked_total_bytes(&self) -> u64 {
        let checked: HashSet<&PathBuf> = self.checked_paths.iter().collect();
        total_unique(self.items.iter().filter(|i| checked.contains(&i.path)))
    }

    fn open_in_explorer(&self) {
        let target = self
            .focused_paths
            .last()
            .or_else(|| self.checked_paths.first());
        if let Some(first) = target {
            if first.exists() {
                #[cfg(target_os = "windows")]
                {
                    let _ = Command::new("explorer").arg("/select,").arg(first).spawn();
                }
                #[cfg(target_os = "linux")]
                {
                    if let Some(parent) = first.parent() {
                        let _ = Command::new("xdg-open").arg(parent).spawn();
                    }
                }
            }
        }
    }

    /// Folder dibuka isinya; file ditampilkan terpilih di dalam foldernya.
    fn open_folder(path: &Path, kind: ItemKind) {
        #[cfg(target_os = "windows")]
        {
            let mut cmd = Command::new("explorer");
            if kind == ItemKind::File {
                cmd.arg("/select,");
            }
            let _ = cmd.arg(path).spawn();
        }
        #[cfg(target_os = "linux")]
        {
            let dir = if kind == ItemKind::File { path.parent() } else { Some(path) };
            if let Some(dir) = dir {
                let _ = Command::new("xdg-open").arg(dir).spawn();
            }
        }
    }

    fn open_protection_settings() {
        #[cfg(target_os = "windows")]
        {
            let _ = Command::new("explorer")
                .arg("windowsdefender://RansomwareProtection")
                .spawn();
        }
    }

    fn open_url_in_browser(url: &str) {
        #[cfg(target_os = "windows")]
        {
            let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
        }
        #[cfg(target_os = "linux")]
        {
            let _ = Command::new("xdg-open").arg(url).spawn();
        }
    }

    fn move_checked_to_trash(&mut self) {
        let mut moved = Vec::new();
        let mut errors = Vec::new();

        let targets = self.checked_paths.clone();
        for path in &targets {
            if !path.exists() {
                moved.push(path.clone());
                continue;
            }
            match trash::delete(path) {
                Ok(()) => moved.push(path.clone()),
                Err(e) => {
                    let reason = e.to_string();
                    let reason = if reason.contains("-2144927711") || reason.contains("access denied") {
                        self.access_help_open = true;
                        "akses ditolak (tutup program yang membuka file, atau cek izinnya)".to_string()
                    } else {
                        reason
                    };
                    errors.push(format!("{}: {}", path.display(), reason));
                }
            }
        }

        if !moved.is_empty() {
            let gone: HashSet<&Path> = moved.iter().map(|p| p.as_path()).collect();
            let inside = |p: &Path| p.ancestors().any(|a| gone.contains(a));

            let mut freed: HashMap<PathBuf, u64> = HashMap::new();
            for item in &self.items {
                let is_top = gone.contains(item.path.as_path())
                    && !item.path.ancestors().skip(1).any(|a| gone.contains(a));
                if is_top {
                    for parent in item.path.ancestors().skip(1) {
                        *freed.entry(parent.to_path_buf()).or_default() += item.size_bytes;
                    }
                }
            }

            self.items.retain(|item| !inside(&item.path));
            for item in &mut self.items {
                if let Some(bytes) = freed.get(&item.path) {
                    item.size_bytes = item.size_bytes.saturating_sub(*bytes);
                }
            }
            self.checked_paths.retain(|p| !inside(p));
            self.focused_paths.retain(|p| !inside(p));
        }

        if errors.is_empty() {
            self.status_text = format!(
                "Berhasil memindahkan {} item ke Recycle Bin.",
                moved.len()
            );
        } else {
            self.status_text = format!(
                "{} item ke Recycle Bin, {} gagal: {}",
                moved.len(),
                errors.len(),
                errors[0]
            );
        }
    }
}

fn scan_directory(root_path: &Path) -> Vec<ScanEntry> {
    let mut dir_sizes: HashMap<PathBuf, u64> = HashMap::new();
    let mut file_entries: Vec<ScanEntry> = Vec::new();

    let mut all_paths: Vec<(usize, PathBuf, bool)> = Vec::new();
    for entry in WalkDir::new(root_path)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let depth = entry.depth();
        let is_dir = entry.file_type().is_dir();
        all_paths.push((depth, entry.into_path(), is_dir));
    }

    all_paths.sort_by(|a, b| b.0.cmp(&a.0));

    for (_depth, path, is_dir) in all_paths {
        if is_dir {
            let mut total = 0u64;
            if let Ok(read_dir) = std::fs::read_dir(&path) {
                for child in read_dir.flatten() {
                    let cp = child.path();
                    if cp.is_dir() {
                        total += dir_sizes.get(&cp).copied().unwrap_or(0);
                    } else if let Ok(meta) = std::fs::symlink_metadata(&cp) {
                        if !meta.file_type().is_symlink() {
                            total += meta.len();
                        }
                    }
                }
            }
            dir_sizes.insert(path, total);
        } else if let Ok(meta) = std::fs::symlink_metadata(&path) {
            if !meta.file_type().is_symlink() {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| path.display().to_string());
                file_entries.push(ScanEntry {
                    size_bytes: meta.len(),
                    name,
                    kind: ItemKind::File,
                    path,
                });
            }
        }
    }

    let mut combined: Vec<ScanEntry> = Vec::new();
    for (dp, size) in dir_sizes {
        if dp != root_path {
            let name = dp
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| dp.display().to_string());
            combined.push(ScanEntry {
                size_bytes: size,
                name,
                kind: ItemKind::Folder,
                path: dp,
            });
        }
    }
    combined.extend(file_entries);
    combined.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    combined
}

/// Jumlah ukuran tanpa hitung ganda: item yang berada di dalam folder
/// yang juga ikut dihitung akan dilewati.
fn total_unique<'a>(items: impl Iterator<Item = &'a ScanEntry>) -> u64 {
    let list: Vec<&ScanEntry> = items.collect();
    let paths: HashSet<&Path> = list.iter().map(|i| i.path.as_path()).collect();
    list.iter()
        .filter(|i| !i.path.ancestors().skip(1).any(|a| paths.contains(a)))
        .map(|i| i.size_bytes)
        .sum()
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut val = bytes as f64;
    let mut idx = 0;
    while val >= 1024.0 && idx < UNITS.len() - 1 {
        val /= 1024.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{} {}", bytes, UNITS[idx])
    } else {
        format!("{:.2} {}", val, UNITS[idx])
    }
}

fn stat_card(ui: &mut egui::Ui, title: &str, value: String, accent: Color32) {
    egui::Frame::none()
        .fill(theme::BG_PANEL())
        .stroke(Stroke::new(1.0_f32, theme::BORDER()))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::symmetric(16.0, 12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).size(10.5).strong().color(theme::TEXT_MUTED()));
            ui.add_space(2.0);
            ui.label(RichText::new(value).size(20.0).strong().color(accent));
        });
}

/// Posisi kolom. Header dan semua baris memakai fungsi yang sama, jadi selalu sejajar.
struct Columns {
    check: Rect,
    name: Rect,
    kind: Rect,
    size: Rect,
    path: Rect,
}

fn columns(row: Rect) -> Columns {
    let fixed = table::PAD_X * 2.0
        + table::CHECK_W
        + table::KIND_W
        + table::SIZE_W
        + table::GAP * 4.0;
    let flex = (row.width() - fixed).max(0.0);
    let name_w = (flex * 0.36).max(table::NAME_MIN_W).min(flex);

    let mut x = row.left() + table::PAD_X;
    let mut next = |w: f32| {
        let r = Rect::from_min_size(egui::pos2(x, row.top()), Vec2::new(w, row.height()));
        x += w + table::GAP;
        r
    };
    Columns {
        check: next(table::CHECK_W),
        name: next(name_w),
        kind: next(table::KIND_W),
        size: next(table::SIZE_W),
        path: next(flex - name_w),
    }
}

/// Teks satu baris di dalam sel; dipotong dengan "…" jika terlalu panjang.
fn paint_text(ui: &egui::Ui, cell: Rect, text: &str, size: f32, color: Color32, align: Align) {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), FontId::proportional(size), color);
    job.wrap = TextWrapping::truncate_at_width(cell.width());
    let galley = ui.painter().layout_job(job);
    let x = match align {
        Align::Max => cell.right() - galley.size().x,
        _ => cell.left(),
    };
    let y = cell.center().y - galley.size().y / 2.0;
    ui.painter()
        .with_clip_rect(cell)
        .galley(egui::pos2(x, y), galley, color);
}

/// Checkbox di tengah sel tanpa menggeser posisi baris.
fn cell_checkbox(ui: &mut egui::Ui, cell: Rect, value: &mut bool) -> bool {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(cell)
            .layout(Layout::centered_and_justified(egui::Direction::LeftToRight)),
    );
    child.add(egui::Checkbox::without_text(value)).changed()
}

/// Pilihan tema disimpan di %APPDATA%\DSpaceSweep\theme.txt
fn theme_file() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(base).join("DSpaceSweep").join("theme.txt"))
}

fn load_theme() -> ThemePreference {
    let saved = theme_file().and_then(|p| std::fs::read_to_string(p).ok());
    match saved.as_deref().map(str::trim) {
        Some("dark") => ThemePreference::Dark,
        Some("light") => ThemePreference::Light,
        _ => ThemePreference::System,
    }
}

fn save_theme(choice: ThemePreference) {
    let Some(path) = theme_file() else { return };
    let value = match choice {
        ThemePreference::Dark => "dark",
        ThemePreference::Light => "light",
        ThemePreference::System => "system",
    };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    // Jika gagal disimpan, tema tetap berlaku sampai aplikasi ditutup
    let _ = std::fs::write(path, value);
}

fn load_app_icon() -> Option<egui::IconData> {
    let icon_bytes = include_bytes!("../SpaceSweep.ico");
    let img = image::load_from_memory(icon_bytes).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

impl eframe::App for SpaceSweepApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // "System" mengikuti tema Windows, termasuk saat diubah ketika aplikasi terbuka
        ctx.set_theme(self.theme_choice);
        theme::set_light(ctx.theme() == egui::Theme::Light);
        self.apply_pro_theme(ctx);
        let ctrl_pressed = ctx.input(|i| i.modifiers.ctrl || i.modifiers.command);

        if let Some(rx) = &self.rx {
            if let Ok(ScanMsg::Done(entries)) = rx.try_recv() {
                self.items = entries;
                self.is_scanning = false;
                self.rx = None;
                self.status_text = format!(
                    "Pemindaian selesai. {} item terdeteksi.",
                    self.items.len()
                );
            }
        }

        // --- Top Nav Bar (File | Help) ---
        egui::TopBottomPanel::top("nav_bar")
            .frame(
                egui::Frame::none()
                    .fill(theme::BG_APP())
                    .stroke(egui::Stroke::new(1.0_f32, theme::c(28, 33, 45)))
                    .inner_margin(egui::Margin::symmetric(12.0, 6.0)),
            )
            .show(ctx, |ui| {
                egui::menu::bar(ui, |ui| {
                    ui.menu_button("File", |ui| {
                        if ui.button("Pilih Folder").clicked() {
                            self.pick_target_folder();
                            ui.close_menu();
                        }
                        if ui.button("Restart").clicked() {
                            self.restart_table_state();
                            ui.close_menu();
                        }
                        if ui.button("Tema...").clicked() {
                            self.theme_open = true;
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Exit").clicked() {
                            ui.close_menu();
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });

                    ui.menu_button("Help", |ui| {
                        if ui.button("About").clicked() {
                            self.about_open = true;
                            ui.close_menu();
                        }
                        if ui.button("Check Update").clicked() {
                            self.update_open = true;
                            ui.close_menu();
                        }
                    });
                });
            });

        // --- Top Header & Target Bar ---
        egui::TopBottomPanel::top("top_header")
            .frame(
                egui::Frame::none()
                    .fill(theme::c(20, 23, 31))
                    .stroke(egui::Stroke::new(1.0_f32, theme::c(33, 38, 50)))
                    .inner_margin(14.0),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(APP_NAME)
                            .size(18.0)
                            .strong()
                            .color(theme::strong()),
                    );
                    ui.label(
                        RichText::new(format!("v{APP_VERSION}"))
                            .size(11.0)
                            .strong()
                            .color(theme::c(96, 165, 250)),
                    );

                    if self.is_scanning {
                        ui.add_space(10.0);
                        ui.spinner();
                        ui.label(
                            RichText::new("Memindai...")
                                .size(12.0)
                                .color(theme::c(96, 165, 250)),
                        );
                    }
                });

                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.target_path)
                            .hint_text("Path folder target, contoh: D:\\Downloads atau C:\\Users\\...")
                            .desired_width(440.0)
                            .margin(Vec2::new(10.0, 7.0)),
                    );

                    if ui
                        .add(
                            egui::Button::new(RichText::new("Pilih Folder").color(theme::strong()))
                                .fill(theme::c(36, 42, 56)),
                        )
                        .clicked()
                    {
                        self.pick_target_folder();
                    }

                    let scan_btn = egui::Button::new(
                        RichText::new(if self.is_scanning {
                            "Memindai..."
                        } else {
                            "Mulai Scan"
                        })
                        .strong()
                        .color(Color32::WHITE),
                    )
                    .fill(theme::c(37, 99, 235));

                    if ui.add_enabled(!self.is_scanning, scan_btn).clicked() {
                        self.start_scan(ctx);
                    }
                });
            });

        // --- Filter Toolbar ---
        egui::TopBottomPanel::top("filter_bar")
            .frame(
                egui::Frame::none()
                    .fill(theme::c(17, 20, 27))
                    .stroke(egui::Stroke::new(1.0_f32, theme::c(30, 35, 46)))
                    .inner_margin(egui::Margin::symmetric(14.0, 10.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("Tipe:")
                            .size(12.0)
                            .color(theme::c(148, 163, 184)),
                    );
                    ui.selectable_value(&mut self.filter_kind, FilterKind::All, "Semua");
                    ui.selectable_value(&mut self.filter_kind, FilterKind::OnlyFolder, "Folder");
                    ui.selectable_value(&mut self.filter_kind, FilterKind::OnlyFile, "File");

                    ui.separator();

                    ui.label(
                        RichText::new("Min (MB):")
                            .size(12.0)
                            .color(theme::c(148, 163, 184)),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.min_mb_input).desired_width(58.0),
                    );

                    ui.separator();

                    ui.label(
                        RichText::new("Ext:")
                            .size(12.0)
                            .color(theme::c(148, 163, 184)),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.ext_filter_input)
                            .hint_text(".mp4, .zip, .iso")
                            .desired_width(145.0),
                    );

                    if ui.small_button("Video").clicked() {
                        self.ext_filter_input = ".mp4, .mkv, .avi, .mov".to_string();
                    }
                    if ui.small_button("Arsip/ISO").clicked() {
                        self.ext_filter_input = ".zip, .rar, .7z, .iso".to_string();
                    }
                    if !self.ext_filter_input.trim().is_empty()
                        && ui.small_button("Reset").clicked()
                    {
                        self.ext_filter_input.clear();
                    }

                    ui.separator();

                    ui.label(
                        RichText::new("Cari:")
                            .size(12.0)
                            .color(theme::c(148, 163, 184)),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.search_query)
                            .hint_text("Nama atau path...")
                            .desired_width(175.0),
                    );
                });
            });

        // --- Bottom Action Bar ---
        egui::TopBottomPanel::bottom("bottom_bar")
            .frame(
                egui::Frame::none()
                    .fill(theme::c(20, 23, 31))
                    .stroke(egui::Stroke::new(1.0_f32, theme::c(33, 38, 50)))
                    .inner_margin(egui::Margin::symmetric(14.0, 10.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(&self.status_text)
                            .size(12.0)
                            .color(theme::c(148, 163, 184)),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let has_checked = !self.checked_paths.is_empty();
                        let has_location =
                            !self.focused_paths.is_empty() || !self.checked_paths.is_empty();

                        let del_btn = egui::Button::new(
                            RichText::new("Kirim ke Recycle Bin")
                                .strong()
                                .color(Color32::WHITE),
                        )
                        .fill(if has_checked {
                            theme::c(220, 38, 38)
                        } else {
                            Color32::from_rgb(55, 65, 81)
                        });

                        if ui.add_enabled(has_checked, del_btn).clicked() {
                            self.confirm_delete_open = true;
                        }

                        if ui
                            .add_enabled(has_location, egui::Button::new("Buka Lokasi"))
                            .clicked()
                        {
                            self.open_in_explorer();
                        }
                    });
                });
            });

        let visible_rows = self.filtered_items();
        let visible_bytes: u64 = total_unique(visible_rows.iter());
        let checked_bytes: u64 = self.checked_total_bytes();

        // --- Pop-up About ---
        if self.about_open {
            egui::Window::new(format!("About {APP_NAME}"))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_min_width(350.0);
                    ui.label(RichText::new(APP_NAME).size(16.0).strong().color(theme::strong()));
                    ui.label(
                        RichText::new(format!("Versi {APP_VERSION}"))
                            .size(12.0)
                            .color(theme::c(96, 165, 250)),
                    );
                    ui.label(
                        RichText::new(APP_AUTHOR)
                            .size(12.0)
                            .strong()
                            .color(theme::c(74, 222, 128)),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        "Aplikasi pemindai ukuran file dan folder besar dengan filter tipe/ekstensi serta pemindahan item terpilih ke Recycle Bin.",
                    );
                    ui.add_space(12.0);
                    if ui.button("Tutup").clicked() {
                        self.about_open = false;
                    }
                });
        }

        // --- Pop-up Check Update (GitHub Release) ---
        if self.update_open {
            egui::Window::new("Check Update")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_min_width(380.0);
                    ui.label(RichText::new(APP_NAME).size(15.0).strong().color(theme::strong()));
                    ui.label(format!("Versi saat ini: v{APP_VERSION}"));
                    ui.label(
                        RichText::new(APP_AUTHOR)
                            .size(11.5)
                            .color(theme::c(148, 163, 184)),
                    );
                    ui.add_space(8.0);
                    ui.label("Halaman GitHub Release:");
                    ui.label(
                        RichText::new(GITHUB_RELEASES_URL)
                            .font(FontId::monospace(11.5))
                            .color(theme::c(147, 197, 253)),
                    );
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button("Buka GitHub Release").clicked() {
                            Self::open_url_in_browser(GITHUB_RELEASES_URL);
                        }
                        if ui.button("Tutup").clicked() {
                            self.update_open = false;
                        }
                    });
                });
        }

        // --- Pop-up Tema ---
        if self.theme_open {
            egui::Window::new("Pilih Tema")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_min_width(280.0);
                    let before = self.theme_choice;
                    ui.radio_value(&mut self.theme_choice, ThemePreference::System, "Ikuti Windows (default)");
                    ui.radio_value(&mut self.theme_choice, ThemePreference::Dark, "Gelap");
                    ui.radio_value(&mut self.theme_choice, ThemePreference::Light, "Terang");
                    if self.theme_choice != before {
                        save_theme(self.theme_choice);
                        ctx.request_repaint();
                    }
                    ui.add_space(12.0);
                    if ui.button("Tutup").clicked() {
                        self.theme_open = false;
                    }
                });
        }

        // --- Bantuan jika akses ditolak ---
        if self.access_help_open {
            egui::Window::new("Akses Ditolak oleh Windows")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_width(460.0);
                    ui.label("Kemungkinan Controlled Folder Access (perlindungan ransomware Windows) memblokir aplikasi ini. Untuk mengizinkannya:");
                    ui.add_space(8.0);
                    ui.label("1. Klik \"Buka Pengaturan Windows\" di bawah.");
                    ui.label("2. Pilih \"Allow an app through Controlled folder access\".");
                    ui.label("3. Klik \"Add an allowed app\", lalu \"Browse all apps\".");
                    ui.label("4. Pilih file aplikasi ini, lalu buka ulang aplikasinya.");

                    let exe = std::env::current_exe()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default();
                    ui.add_space(8.0);
                    ui.label(RichText::new(&exe).monospace().color(theme::TEXT_SECONDARY()));
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("Jika fitur itu tidak aktif, tutup program yang membuka file atau cek antivirus lain.")
                            .size(11.5)
                            .color(theme::TEXT_MUTED()),
                    );
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button("Buka Pengaturan Windows").clicked() {
                            Self::open_protection_settings();
                        }
                        if ui.button("Salin Lokasi Aplikasi").clicked() {
                            ui.output_mut(|o| o.copied_text = exe.clone());
                        }
                        if ui.button("Tutup").clicked() {
                            self.access_help_open = false;
                        }
                    });
                });
        }

        // --- Konfirmasi Modal Recycle Bin ---
        if self.confirm_delete_open {
            egui::Window::new("Konfirmasi Recycle Bin")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(format!(
                        "Pindahkan {} item tercentang ({}) ke Recycle Bin?",
                        self.checked_paths.len(),
                        format_bytes(checked_bytes)
                    ));
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        let yes_btn = egui::Button::new(
                            RichText::new("Ya, Kirim").strong().color(Color32::WHITE),
                        )
                        .fill(theme::c(220, 38, 38));
                        if ui.add(yes_btn).clicked() {
                            self.confirm_delete_open = false;
                            self.move_checked_to_trash();
                        }
                        if ui.button("Batal").clicked() {
                            self.confirm_delete_open = false;
                        }
                    });
                });
        }

        // --- Main Content ---
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(theme::BG_APP())
                    .inner_margin(14.0),
            )
            .show(ctx, |ui| {
                // Kartu ringkasan (lebar sama rata)
                ui.columns(3, |cols| {
                    stat_card(&mut cols[0], "ITEM TAMPIL", visible_rows.len().to_string(), theme::TEXT_PRIMARY());
                    stat_card(&mut cols[1], "TOTAL UKURAN TAMPIL", format_bytes(visible_bytes), theme::TEXT_PRIMARY());
                    stat_card(
                        &mut cols[2],
                        "TERPILIH",
                        format!("{} item  ·  {}", self.checked_paths.len(), format_bytes(checked_bytes)),
                        theme::ACCENT_HOVER(),
                    );
                });
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Klik judul kolom untuk mengurutkan. Ctrl+klik untuk memilih beberapa baris.")
                            .size(11.5)
                            .color(theme::TEXT_MUTED()),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if !self.checked_paths.is_empty() && ui.button("Batal Pilih").clicked() {
                            self.checked_paths.clear();
                            self.focused_paths.clear();
                        }
                        if !visible_rows.is_empty() && ui.button("Pilih Semua").clicked() {
                            self.checked_paths = visible_rows.iter().map(|i| i.path.clone()).collect();
                        }
                    });
                });
                ui.add_space(8.0);

                self.draw_table(ui, &visible_rows, ctrl_pressed);
            });
    }
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1140.0, 700.0])
        .with_min_inner_size([880.0, 540.0]);

    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|_cc| Ok(Box::new(SpaceSweepApp::default()))),
    )
}