use ratatui::prelude::*;
use ratatui::widgets::*;
use ratatui_image::{Resize, StatefulImage};

use crate::app::App;
use crate::langs::FileStat;

pub fn draw(frame: &mut Frame, app: &mut App) {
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

fn draw_body(frame: &mut Frame, area: Rect, app: &mut App) {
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

    // 顶部一行并排：选中语言 Logo + Git 信息；下方为语言组成（可展开文件列表）
    let [top_area, langs_area] = Layout::vertical([
        Constraint::Length(11),
        Constraint::Min(0),
    ])
    .spacing(1)
    .areas(area);

    let [logo_area, git_area] = Layout::horizontal([
        // 终端字符格宽高约 1:2，取 2 倍高度使 Logo 面板视觉上接近 1:1
        Constraint::Length(top_area.height.saturating_mul(2)),
        Constraint::Min(0),
    ])
    .spacing(1)
    .areas(top_area);

    draw_logo_section(frame, logo_area, app);
    draw_git_section(frame, git_area, app);
    draw_lang_section(frame, langs_area, app);
}

/// 语言组成面板（GitHub 风格）：每个语言一行，含名称、占比条、百分比；
/// 展开后按行数降序列出该语言的每个文件
fn draw_lang_section(frame: &mut Frame, area: Rect, app: &mut App) {
    let header = Line::from(Span::styled(
        format!(" 语言组成（{} 个文件，{} 行） ", app.langs.total_files, app.langs.total_lines),
        Style::default().fg(Color::Cyan).bold(),
    ));

    let inner_w = area.width.saturating_sub(2) as usize;
    let mut rows: Vec<Line> = Vec::new();
    for (i, stat) in app.lang_list.iter().enumerate() {
        let pct = if app.langs.total_lines > 0 {
            stat.lines as f64 / app.langs.total_lines as f64
        } else {
            0.0
        };
        let expanded_here = app.expanded == Some(i);
        let selected = i == app.selected && app.expanded.is_none();
        let style = if selected || expanded_here {
            Style::default().bg(Color::DarkGray)
        } else {
            Style::default()
        };

        let mut line = Vec::new();
        if expanded_here {
            line.push(Span::styled("  ▼ ", Style::default().fg(Color::Yellow).bold()));
        } else if selected {
            line.push(Span::styled("  ▶ ", Style::default().fg(Color::Yellow).bold()));
        } else {
            line.push(Span::raw("    "));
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

        if expanded_here {
            for f in &stat.file_list {
                rows.push(file_row(f, inner_w));
            }
        }
    }

    if rows.is_empty() {
        app.list_state.select(None);
    } else {
        let selected_row = match app.expanded {
            Some(e) if e < app.lang_list.len() => {
                let n = app.lang_list[e].file_list.len();
                e + 1 + app.file_cursor.min(n.saturating_sub(1))
            }
            _ => app.selected.min(rows.len() - 1),
        };
        app.list_state.select(Some(selected_row));
    }

    let list = List::new(rows)
        .block(Block::bordered().title(header))
        .highlight_style(Style::default().bg(Color::DarkGray));
    frame.render_stateful_widget(list, area, &mut app.list_state);
}

/// 展开后的文件行：相对路径 + 右对齐行数
fn file_row(f: &FileStat, inner_w: usize) -> Line<'static> {
    const INDENT: &str = "        ";
    let lines_txt = f.lines.to_string();
    let path_w = inner_w.saturating_sub(INDENT.chars().count() + lines_txt.len() + 2);
    let path = truncate_chars(&f.path, path_w);
    let pad = path_w.saturating_sub(path.chars().count()) + 2;
    Line::from(vec![
        Span::raw(INDENT),
        Span::styled(path, Style::default().fg(Color::Gray)),
        Span::raw(" ".repeat(pad)),
        Span::styled(lines_txt, Style::default().fg(Color::DarkGray)),
    ])
}

/// 按字符数截断字符串（超长时以 … 结尾）
fn truncate_chars(s: &str, max: usize) -> String {
    let count = s.chars().count();
    if count <= max {
        return s.to_string();
    }
    if max == 0 {
        return String::new();
    }
    let mut out: String = s.chars().take(max - 1).collect();
    out.push('…');
    out
}

/// 顶部 Logo 区域：边框包裹，居中显示当前选中语言的 Logo
fn draw_logo_section(frame: &mut Frame, area: Rect, app: &mut App) {
    let title = Line::from(Span::styled(" 语言图标 ", Style::default().fg(Color::Cyan).bold()));
    // 背景跟随终端背景色（与图像透明区合成色一致），视觉上消除背景色块
    let (r, g, b) = app.bg;
    let bg = Color::Rgb(r, g, b);
    frame.render_widget(
        Block::bordered()
            .title(title)
            .style(Style::default().bg(bg)),
        area,
    );
    let inner = area.inner(Margin { horizontal: 1, vertical: 1 });
    draw_logo(frame, inner, app);
}

/// 在给定区域里渲染当前选中语言的 Logo（自适应缩放并居中，名称标注在下方）
fn draw_logo(frame: &mut Frame, area: Rect, app: &mut App) {
    let Some(logo) = app.logo.as_mut() else {
        let text = Paragraph::new(Line::from("(无 Logo)"))
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center);
        frame.render_widget(text, area);
        return;
    };

    // 给图像留出最后一行显示名称；其余区域交给 StatefulImage 自适应
    let img_area = if area.height >= 2 {
        Rect::new(area.x, area.y, area.width, area.height - 1)
    } else {
        area
    };

    // StatefulImage 从区域左上角渲染：先算出 Fit 后的编码尺寸，再居中放置
    let resize = Resize::Fit(None);
    let size = logo
        .protocol
        .size_for(resize.clone(), Size::new(img_area.width, img_area.height));
    let img_area = Rect {
        x: img_area.x + (img_area.width.saturating_sub(size.width)) / 2,
        y: img_area.y + (img_area.height.saturating_sub(size.height)) / 2,
        width: size.width.min(img_area.width),
        height: size.height.min(img_area.height),
    };
    frame.render_stateful_widget(
        StatefulImage::new().resize(resize),
        img_area,
        &mut logo.protocol,
    );

    let name = Paragraph::new(Line::from(Span::styled(
        &logo.name,
        Style::default().fg(Color::White).bold(),
    )))
    .alignment(Alignment::Center);
    if area.height >= 2 {
        let name_y = area.y + area.height - 1;
        frame.render_widget(name, Rect::new(area.x, name_y, area.width, 1));
    }
}

fn draw_git_section(frame: &mut Frame, area: Rect, app: &App) {
    let git = &app.git;
    let mut lines = Vec::new();
    lines.push(Line::from(format!(
        " 路径: {}",
        git.root.as_deref().unwrap_or("-")
    )));
    if let Some(r) = &git.remote {
        lines.push(Line::from(format!(" 远程: {r}")));
    }
    let mut branch_line = format!(" 分支: {}", git.branch.as_deref().unwrap_or("-"));
    if let Some(s) = &git.status_line {
        branch_line.push_str(s);
    }
    lines.push(Line::from(branch_line));
    if let Some(sha) = &git.short_sha {
        lines.push(Line::from(format!(" 提交: {sha}")));
    }
    if let Some(c) = &git.last_commit {
        lines.push(Line::from(format!(" 信息: {c}")));
    }
    if let Some(a) = &git.last_author {
        lines.push(Line::from(format!(" 作者: {a}")));
    }
    lines.push(Line::from(format!(
        " 未提交: {}   未跟踪: {}",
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
