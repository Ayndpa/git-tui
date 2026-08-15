mod app;
mod gitinfo;
mod langs;
mod logo;
mod ui;

use std::io;
use std::path::PathBuf;
use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::DefaultTerminal;
use ratatui_image::picker::Picker;

use crate::app::App;

/// 事件轮询间隔：没有输入时每 100ms 刷新一次（数据不变，仅响应窗口大小变化）
const POLL: Duration = Duration::from_millis(100);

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

    // 直接使用半块字符协议：任何终端都能渲染，且无需向终端发送图形能力
    // 查询转义序列（from_query_stdio 在非交互/部分终端下会挂死或误判协议）。
    let picker = Picker::halfblocks();

    let result = run(&mut terminal, target, picker);
    ratatui::restore();
    result
}

fn run(terminal: &mut DefaultTerminal, target: PathBuf, picker: Picker) -> io::Result<()> {
    let mut app = App::new(target, picker);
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
