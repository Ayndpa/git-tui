use std::io::Cursor;

use image::ImageReader;
use ratatui_image::picker::Picker;
use ratatui_image::protocol::StatefulProtocol;

/// 当前展示的语言 Logo：基于 ratatui-image 的可缩放图像协议状态
pub struct Logo {
    pub protocol: StatefulProtocol,
    pub name: String,
}

/// 内置在二进制里的图标（编译期嵌入 assets/logos 下的 PNG）。
/// 透明像素由 ratatui-image 按 Picker 的背景色合成，无需在这里预处理。
macro_rules! embedded_icons {
    ($($name:ident),+ $(,)?) => {
        /// 按图标名返回内置 PNG 字节，未知名称回退到 default
        pub fn icon_bytes(name: &str) -> &'static [u8] {
            match name {
                $(stringify!($name) => include_bytes!(concat!("../assets/logos/", stringify!($name), ".png")),)+
                _ => include_bytes!("../assets/logos/default.png"),
            }
        }
    };
}

embedded_icons! {
    bash, c, cpp, csharp, css, dart, default, docker, go, haskell, html,
    java, javascript, julia, kotlin, lua, markdown, matlab, php, powershell,
    python, r, ruby, rust, scala, sqlite, svelte, swift, typescript, vue, zig,
}

impl Logo {
    /// 解码内置图标并创建可缩放渲染状态，解码失败时返回 None（调用方静默回退）。
    pub fn load(icon_name: &str, name: &str, picker: &Picker) -> Option<Logo> {
        let img = ImageReader::new(Cursor::new(icon_bytes(icon_name)))
            .with_guessed_format()
            .ok()?
            .decode()
            .ok()?;
        Some(Logo {
            protocol: picker.new_resize_protocol(img),
            name: name.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_icons_decode() {
        for name in ["rust", "python", "default", "unknown-fallback"] {
            let bytes = icon_bytes(name);
            let img = ImageReader::new(Cursor::new(bytes))
                .with_guessed_format()
                .unwrap()
                .decode();
            assert!(img.is_ok(), "icon {name} should decode");
        }
    }
}
