use ratatui::prelude::*;
use ratatui::widgets::*;

use crate::app::App;
use crate::logo::Cell;

/// 语言名称 -> 展示用 Logo 名（实际渲染用 Cell）
pub fn draw(frame: &mut Frame, app: &App) {
    let [header, body, help] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    draw_header(frame, header, app);
    draw_body(frame, body, app);
    draw_help(frame, help);
}

fn draw_header(frame: &mut Frame, area: Rect, app: &App) {
    let repo = app
        .git
        .root
        .as_deref()
        .map(|r| r.rsplit(['\\', '/']).next().unwrap_or(r).to_string())
        .unwrap_or_else(|| "非 Git 仓库".to_string());
    let branch = app.git.branch.as_deref().unwrap_or("-");
    let line = Line::from(vec![
        Span::styled("  ", Style::default().fg(Color::White).bg(Color::Blue)),
        Span::styled("git-tui", Style::default().fg(Color::White).bold().bg(Color::Blue)),
        Span::styled(" ", Style::default().bg(Color::Blue)),
        Span::styled(&repo, Style::default().fg(Color::White).bold().bg(Color::Blue)),
        Span::styled("  ", Style::default().fg(Color::White).bg(Color::Blue)),
        Span::styled(branch, Style::default().fg(Color::Yellow).bold().bg(Color::Blue)),
        Span::styled(" ", Style::default().bg(Color::Blue)),
    ]);

    frame.render_widget(
        Paragraph::new(line).style(Style::default().bg(Color::Blue)),
        area,
    );
}

fn draw_body(frame: &mut Frame, area: Rect, app: &App) {
    if let Some(err) = &app.error {
        let lines = vec![
            Line::from(""),
            Line::from(Span::styled("  ⚠", Style::default().fg(Color::Red).bold())),
            Line::from(Span::styled(format!("  {err}"), Style::default().fg(Color::Red))),
            Line::from(""),
            Line::from(Span::styled(
                "  传入一个 Git 仓库路径，例如: git-tui E:\\project",
                Style::default().fg(Color::DarkGray),
            )),
        ];
        frame.render_widget(Paragraph::new(lines), area);
        return;
    }

    let [langs_area, git_area] = Layout::horizontal([
        Constraint::Percentage(62),
        Constraint::Percentage(38),
    ])
    .spacing(1)
    .areas(area);

    draw_lang_section(frame, langs_area, app);
    draw_git_section(frame, git_area, app);
}

/// 语言组成面板（GitHub 风格）：每个语言一行，含 Logo、名称、占比条、文件/行数
fn draw_lang_section(frame: &mut Frame, area: Rect, app: &App) {
    let header = Line::from(Span::styled(
        format!(" 语言组成（{} 个文件，{} 行） ", app.langs.total_files, app.langs.total_lines),
        Style::default().fg(Color::Cyan).bold(),
    ));

    let mut rows: Vec<Line> = Vec::new();
    for (i, stat) in app.lang_list.iter().enumerate() {
        let pct = if app.langs.total_lines > 0 {
            stat.lines as f64 / app.langs.total_lines as f64
        } else {
            0.0
        };
        let selected = i == app.selected;
        let style = if selected {
            Style::default().bg(Color::DarkGray)
        } else {
            Style::default()
        };

        let mut line = Vec::new();
        if selected {
            line.push(Span::styled("  ▶ ", Style::default().fg(Color::Yellow).bold()));
        } else {
            line.push(Span::raw("     "));
        }
        line.push(Span::styled(
            format!("{:<2} ", stat.files),
            Style::default().fg(Color::DarkGray),
        ));
        line.push(Span::styled(
            format!("{:<14} ", stat.name),
            Style::default().fg(Color::White).bold(),
        ));
        // 占比条：用颜色块表示（最多 10 格）
        let cells = (pct * 10.0).round() as usize;
        let bar = "█".repeat(cells.min(10)).to_string();
        let color = hex_to_color(&stat.color);
        line.push(Span::styled(format!("{bar:<10} "), Style::default().fg(color)));
        line.push(Span::styled(
            format!("{:>5.1}%", pct * 100.0),
            Style::default().fg(Color::Gray),
        ));
        rows.push(Line::from(line).style(style));
    }

    // 选中语言的 Logo 显示在面板右侧
    let [list_area, logo_area] = Layout::horizontal([
        Constraint::Percentage(70),
        Constraint::Percentage(30),
    ])
    .areas(area);

    let list = List::new(rows)
        .block(Block::bordered().title(header))
        .highlight_style(Style::default().bg(Color::DarkGray));
    frame.render_widget(list, list_area);

    draw_logo(frame, logo_area, app);
}

/// 在 logo_area 里渲染当前选中语言的 Logo
fn draw_logo(frame: &mut Frame, area: Rect, app: &App) {
    let Some(logo) = &app.logo else {
        let text = Paragraph::new(Line::from("  (无 Logo)")).style(Style::default().fg(Color::DarkGray));
        frame.render_widget(text, area);
        return;
    };

    let inner = area.inner(Margin { horizontal: 1, vertical: 1 });
    let max_w = inner.width as usize;
    let max_h = inner.height as usize;

    // 横向居中
    let logo_w = logo.width.min(max_w);
    let logo_h = logo.height.min(max_h);
    let offset_x = (max_w.saturating_sub(logo_w)) / 2;
    let offset_y = (max_h.saturating_sub(logo_h)) / 2;

    for (dy, row) in logo.rows().iter().take(logo_h).enumerate() {
        let y = inner.y + offset_y as u16 + dy as u16;
        if y >= area.bottom() {
            break;
        }
        for (dx, cell) in row.iter().take(logo_w).enumerate() {
            let x = inner.x + offset_x as u16 + dx as u16;
            if x >= area.right() {
                break;
            }
            let buf = frame.buffer_mut();
            let buf_cell = &mut buf[(x, y)];
            buf_cell.set_symbol(&cell.ch.to_string());
            if let Some((r, g, b)) = cell.fg {
                buf_cell.set_fg(Color::Rgb(r, g, b));
            } else {
                buf_cell.set_fg(Color::Reset);
            }
            if let Some((r, g, b)) = cell.bg {
                buf_cell.set_bg(Color::Rgb(r, g, b));
            } else {
                buf_cell.set_bg(Color::Reset);
            }
        }
    }
    // 名称标注
    let name = Paragraph::new(Line::from(Span::styled(
        &logo.name,
        Style::default().fg(Color::White).bold(),
    )))
    .alignment(Alignment::Center);
    if inner.height >= 2 {
        let name_y = inner.y + offset_y as u16 + logo_h as u16;
        if name_y < area.bottom() {
            frame.render_widget(name, Rect::new(inner.x, name_y, inner.width, 1));
        }
    }
}

fn draw_git_section(frame: &mut Frame, area: Rect, app: &App) {
    let git = &app.git;
    let mut lines = Vec::new();
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(" 仓库 ", Style::default().fg(Color::Cyan).bold())));
    lines.push(Line::from(format!("   路径: {}", git.root.as_deref().unwrap_or("-"))));
    if let Some(r) = &git.remote {
        lines.push(Line::from(format!("   远程: {r}")));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(" 当前分支 ", Style::default().fg(Color::Cyan).bold())));
    let mut branch_line = format!("   {}", git.branch.as_deref().unwrap_or("-"));
    if let Some(s) = &git.status_line {
        branch_line.push_str(s);
    }
    lines.push(Line::from(branch_line));
    if let Some(sha) = &git.short_sha {
        lines.push(Line::from(format!("   提交: {sha}")));
    }
    if let Some(c) = &git.last_commit {
        lines.push(Line::from(format!("   信息: {c}")));
    }
    if let Some(a) = &git.last_author {
        lines.push(Line::from(format!("   作者: {a}")));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(" 工作区 ", Style::default().fg(Color::Cyan).bold())));
    lines.push(Line::from(format!(
        "   未提交: {}   未跟踪: {}",
        git.dirty_count, git.untracked
    )));

    let paragraph = Paragraph::new(lines).block(Block::bordered().title(" Git 信息 "));
    frame.render_widget(paragraph, area);
}

fn draw_help(frame: &mut Frame, area: Rect) {
    let help = Paragraph::new(Line::from(vec![
        Span::styled(" ↑/↓ ", Style::default().fg(Color::Cyan)),
        Span::raw("选择语言  "),
        Span::styled(" r ", Style::default().fg(Color::Cyan)),
        Span::raw("重新解析  "),
        Span::styled(" q ", Style::default().fg(Color::Red).bold()),
        Span::raw("退出"),
    ]))
    .style(Style::default().bg(Color::DarkGray).fg(Color::Black));
    frame.render_widget(help, area);
}

/// 把 "#rrggbb" 转成 ratatui 颜色
fn hex_to_color(hex: &str) -> Color {
    let hex = hex.trim_start_matches('#');
    if hex.len() != 6 {
        return Color::Gray;
    }
    let Ok(v) = u32::from_str_radix(hex, 16) else {
        return Color::Gray;
    };
    Color::Rgb(
        ((v >> 16) & 0xFF) as u8,
        ((v >> 8) & 0xFF) as u8,
        (v & 0xFF) as u8,
    )
}

#[allow(dead_code)]
fn _unused(_c: &Cell) {}
