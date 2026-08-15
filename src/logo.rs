use image::{DynamicImage, GenericImageView};
use std::path::{Path, PathBuf};

/// 预渲染好的 Logo：按目标尺寸缩放后的字符画网格
#[derive(Debug, Clone)]
pub struct Logo {
    rows: Vec<Vec<Cell>>,
    pub width: usize,
    pub height: usize,
    pub name: String,
}

/// 一个半块字符单元。颜色为 None 表示透明（渲染为终端背景色）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub fg: Option<(u8, u8, u8)>,
    pub bg: Option<(u8, u8, u8)>,
}

impl Logo {
    /// 按目标尺寸（字符网格）渲染一个 PNG。
    /// 半块字符 ▀▄█ 让每个字符显示 1×2 原始像素。
    pub fn load(
        dir: &Path,
        icon_name: &str,
        name: &str,
        target_w: usize,
        target_h: usize,
    ) -> Option<Logo> {
        let path = logo_path(dir, icon_name)?;
        let img = image::open(&path).ok()?;
        Some(Logo::from_image(&img, name, target_w, target_h))
    }

    pub fn from_image(
        img: &DynamicImage,
        name: &str,
        target_w: usize,
        target_h: usize,
    ) -> Logo {
        let (w, h) = img.dimensions();
        let rgba = img.to_rgba8();

        let target_w = target_w.max(1);
        let target_h = target_h.max(1);

        // 保持宽高比缩放，网格高优先
        let scale =
            ((target_h as f64) / (h as f64)).min((target_w as f64) / (w as f64)).max(0.01);
        let grid_w = ((w as f64) * scale).round().max(1.0) as usize;
        let grid_h = ((h as f64) * scale).round().max(1.0) as usize;

        let mut rows = Vec::with_capacity(grid_h);
        for gy in 0..grid_h {
            let mut row = Vec::with_capacity(grid_w);
            for gx in 0..grid_w {
                let top = sample(&rgba, w, h, gx, gy * 2, grid_w, grid_h);
                let bottom = sample(&rgba, w, h, gx, gy * 2 + 1, grid_w, grid_h);
                row.push(combine(top, bottom));
            }
            rows.push(row);
        }

        Logo { rows, width: grid_w, height: grid_h, name: name.to_string() }
    }

    pub fn rows(&self) -> &[Vec<Cell>] {
        &self.rows
    }
}

/// 把网格坐标映射回原始像素坐标并采样（含 alpha）
fn sample(
    img: &image::RgbaImage,
    w: u32,
    h: u32,
    gx: usize,
    gy: usize,
    grid_w: usize,
    grid_h: usize,
) -> (u8, u8, u8, u8) {
    let x = if grid_w <= 1 {
        0
    } else {
        (gx as u32 * (w - 1) / (grid_w - 1) as u32).min(w - 1)
    };
    let y = if grid_h <= 1 {
        0
    } else {
        (gy as u32 * (h - 1) / (grid_h - 1) as u32).min(h - 1)
    };
    let p = img.get_pixel(x, y);
    (p[0], p[1], p[2], p[3])
}

/// 决定单个字符及其颜色。
/// 半块字符：▀ 上半实心（前景色），▄ 下半实心（前景色），█ 上下都实心。
fn combine(top: (u8, u8, u8, u8), bottom: (u8, u8, u8, u8)) -> Cell {
    let top_vis = top.3 > 128;
    let bottom_vis = bottom.3 > 128;
    let t = (top.0, top.1, top.2);
    let b = (bottom.0, bottom.1, bottom.2);

    match (top_vis, bottom_vis) {
        (false, false) => Cell { ch: ' ', fg: None, bg: None },
        (true, false) => Cell { ch: '▀', fg: Some(t), bg: None },
        (false, true) => Cell { ch: '▄', fg: Some(b), bg: None },
        (true, true) => Cell { ch: '█', fg: Some(t), bg: Some(b) },
    }
}

/// 在 `dir` 里找 `<icon>.png`（大小写不敏感）
fn logo_path(dir: &Path, icon_name: &str) -> Option<PathBuf> {
    let lower = icon_name.to_lowercase();
    let entries = std::fs::read_dir(dir).ok()?;
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_lowercase();
        if name == format!("{lower}.png") {
            return Some(e.path());
        }
    }
    None
}
