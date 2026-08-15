use std::path::{Path, PathBuf};

use image::{DynamicImage, GenericImageView, ImageReader, Rgba, RgbaImage};
use ratatui_image::picker::Picker;
use ratatui_image::protocol::StatefulProtocol;

/// Logo 渲染区域的合成背景色（与 ui.rs 中 logo 区块背景保持一致）。
/// halfblocks 协议会丢弃 alpha 通道，透明像素必须先合成到不透明背景上，
/// 否则会被当作黑色，导致深色图标在黑底上不可见。
pub const BG_RGB: (u8, u8, u8) = (30, 30, 30);

/// 当前展示的语言 Logo：基于 ratatui-image 的可缩放图像协议状态
pub struct Logo {
    pub protocol: StatefulProtocol,
    pub name: String,
}

impl Logo {
    /// 读取 `<dir>/<icon_name>.png`，用 `picker` 创建可缩放渲染状态。
    /// 文件不存在或解码失败时返回 None（调用方静默回退）。
    pub fn load(dir: &Path, icon_name: &str, name: &str, picker: &Picker) -> Option<Logo> {
        let path = logo_path(dir, icon_name)?;
        let img = ImageReader::open(&path).ok()?.decode().ok()?;
        let img = flatten_alpha(img);
        Some(Logo {
            protocol: picker.new_resize_protocol(img),
            name: name.to_string(),
        })
    }
}

/// 把透明像素合成到 `BG_RGB` 背景上，输出不透明 RGBA。
fn flatten_alpha(img: DynamicImage) -> DynamicImage {
    let (w, h) = img.dimensions();
    let src = img.to_rgba8();
    let mut out = RgbaImage::from_fn(w, h, |x, y| {
        let p = src.get_pixel(x, y);
        if p[3] >= 255 {
            *p
        } else {
            blend(p, BG_RGB)
        }
    });
    // 确保完全不透明
    for px in out.pixels_mut() {
        px[3] = 255;
    }
    DynamicImage::ImageRgba8(out)
}

/// 按 alpha 把前景色 `fg` 混合到背景色 `bg` 上
fn blend(fg: &Rgba<u8>, bg: (u8, u8, u8)) -> Rgba<u8> {
    let a = fg[3] as u32;
    let inv = 255 - a;
    let r = (fg[0] as u32 * a + bg.0 as u32 * inv) / 255;
    let g = (fg[1] as u32 * a + bg.1 as u32 * inv) / 255;
    let b = (fg[2] as u32 * a + bg.2 as u32 * inv) / 255;
    Rgba([r as u8, g as u8, b as u8, 255])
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
