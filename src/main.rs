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
    let result = run(&mut terminal, target);
    ratatui::restore();
    result
}

fn run(terminal: &mut DefaultTerminal, target: PathBuf) -> io::Result<()> {
    let mut app = App::new(target);
    while app.running {
        terminal.draw(|frame| ui::draw(frame, &app))?;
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
        KeyCode::Char('q') | KeyCode::Esc => app.running = false,
        KeyCode::Up => app.select_prev(),
        KeyCode::Down => app.select_next(),
        KeyCode::Char('r') => app.reload(),
        _ => {}
    }
}
