mod app;
mod gitinfo;
mod langs;
mod logo;
mod ui;

use std::io;
use std::path::PathBuf;
use std::time::Duration;

use image::Rgba;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::DefaultTerminal;
use ratatui_image::picker::cap_parser::QueryStdioOptions;
use ratatui_image::picker::{Capability, Picker, ProtocolType};

use crate::app::App;

/// 事件轮询间隔：没有输入时每 100ms 刷新一次（数据不变，仅响应窗口大小变化）
const POLL: Duration = Duration::from_millis(100);

/// Logo 面板背景回退色：查询不到终端背景色时使用
const FALLBACK_BG: (u8, u8, u8) = (30, 30, 30);

fn main() -> io::Result<()> {
    let target = match std::env::args().nth(1) {
        Some(p) => PathBuf::from(p),
        None => {
            eprintln!("用法: git-tui <仓库路径>\n示例: git-tui E:\\Codes\\Rust\\git-tui");
            std::process::exit(2);
        }
    };
    if !target.exists() {
        eprintln!("路径不存在: {}", target.display());
        std::process::exit(2);
    }

    let mut terminal = ratatui::init();

    // 仍然只使用半块字符协议：任何终端都能渲染，无需图形协议支持。
    // 但通过一次转义序列查询拿到终端背景色，用于把 Logo 的透明区域
    // 合成为终端背景色，视觉上消除 Logo 的背景色块。
    let (picker, bg) = init_picker();

    let result = run(&mut terminal, target, picker, bg);
    ratatui::restore();
    result
}

/// 查询终端能力与背景色，返回固定为 halfblocks 的 Picker 和背景色。
/// 查询失败（非交互/终端不支持）时回退为默认 halfblocks Picker 与回退背景色。
fn init_picker() -> (Picker, (u8, u8, u8)) {
    let options = QueryStdioOptions {
        timeout: Duration::from_millis(500),
        terminal_background_color_osc: true,
        // 只关心字体大小与背景色，不参与图形协议探测，避免误判
        blacklist_protocols: vec![ProtocolType::Kitty, ProtocolType::Sixel],
        ..Default::default()
    };
    let Ok(mut picker) = Picker::from_query_stdio_with_options(options) else {
        let mut picker = Picker::halfblocks();
        picker.set_background_color(Some(Rgba([FALLBACK_BG.0, FALLBACK_BG.1, FALLBACK_BG.2, 255])));
        return (picker, FALLBACK_BG);
    };
    picker.set_protocol_type(ProtocolType::Halfblocks);
    let bg = picker
        .capabilities()
        .iter()
        .find_map(|cap| match cap {
            Capability::Background(r, g, b) => Some((*r, *g, *b)),
            _ => None,
        })
        .unwrap_or(FALLBACK_BG);
    // 让 ratatui-image 在缩放/填充时用该背景色合成透明像素
    picker.set_background_color(Some(Rgba([bg.0, bg.1, bg.2, 255])));
    (picker, bg)
}

fn run(
    terminal: &mut DefaultTerminal,
    target: PathBuf,
    picker: Picker,
    bg: (u8, u8, u8),
) -> io::Result<()> {
    let mut app = App::new(target, picker, bg);
    while app.running {
        terminal.draw(|frame| ui::draw(frame, &mut app))?;
        if event::poll(POLL)?
            && let Event::Key(key) = event::read()? {
                handle_key(&mut app, key);
            }
    }
    Ok(())
}

fn handle_key(app: &mut App, key: KeyEvent) {
    if key.kind != KeyEventKind::Press {
        return;
    }
    match key.code {
        KeyCode::Char('q') => app.running = false,
        KeyCode::Esc => {
            // 展开态下 Esc 收起文件列表，否则退出
            if app.expanded.is_some() {
                app.collapse();
            } else {
                app.running = false;
            }
        }
        KeyCode::Up => app.move_up(),
        KeyCode::Down => app.move_down(),
        KeyCode::Enter | KeyCode::Right | KeyCode::Char(' ') => app.toggle_expand(),
        KeyCode::Left => app.collapse(),
        KeyCode::Char('r') => app.reload(),
        _ => {}
    }
}
