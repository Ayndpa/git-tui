use std::path::{Path, PathBuf};

use ratatui::widgets::ListState;
use ratatui_image::picker::Picker;

use crate::gitinfo::{collect, GitInfo};
use crate::langs::{scan_languages, LangStat, LanguageStats};
use crate::logo::Logo;

pub struct App {
    pub target: PathBuf,
    pub git: GitInfo,
    pub langs: LanguageStats,
    /// 按行数降序的语言列表（已排序）
    pub lang_list: Vec<LangStat>,
    /// 选中语言的下标（详情/Logo 展示）
    pub selected: usize,
    /// 展开的语言下标（展开时显示该语言的文件列表）
    pub expanded: Option<usize>,
    /// 展开状态下选中文件的下标
    pub file_cursor: usize,
    /// 语言/文件列表的滚动状态
    pub list_state: ListState,
    /// 当前展示 Logo 的语言图标名
    pub logo: Option<Logo>,
    /// 图像渲染器：决定图形协议与字符格映射
    pub picker: Picker,
    pub running: bool,
    /// 目录解析失败的错误提示
    pub error: Option<String>,
}

impl App {
    pub fn new(target: PathBuf, picker: Picker) -> Self {
        let mut app = App {
            target,
            git: GitInfo::default(),
            langs: LanguageStats { stats: vec![], total_files: 0, total_lines: 0 },
            lang_list: vec![],
            selected: 0,
            expanded: None,
            file_cursor: 0,
            list_state: ListState::default(),
            logo: None,
            picker,
            running: true,
            error: None,
        };
        app.reload();
        app
    }

    /// （重新）解析目标目录：Git 信息 + 语言统计
    pub fn reload(&mut self) {
        self.error = None;
        self.git = collect(&self.target);
        if self.git.root.is_none() {
            self.error = Some(format!(
                "{} 不是有效的 Git 仓库（未找到 .git）",
                self.target.display()
            ));
        }
        self.langs = scan_languages(&self.target);
        self.lang_list = self.langs.stats.clone();
        if self.selected >= self.lang_list.len().max(1) {
            self.selected = 0;
        }
        self.expanded = None;
        self.file_cursor = 0;
        self.load_logo();
    }

    /// 根据当前选中语言加载 Logo（懒加载 + 缓存，失败时静默回退）。
    /// 从多个候选位置查找 logos 目录：目标仓库内、当前工作目录、
    /// 可执行文件同级、以及与可执行文件同级的上级（便于开发与发布）。
    pub fn load_logo(&mut self) {
        let Some(stat) = self.lang_list.get(self.selected) else {
            self.logo = None;
            return;
        };
        // 图标名在 langs.rs 里与 logos 目录文件名对应
        let icon_name = icon_for(&stat.name);
        let logos_dir = find_logos_dir(&self.target);
        self.logo = logos_dir
            .as_deref()
            .and_then(|d| Logo::load(d, icon_name, &stat.name, &self.picker));
    }

    pub fn move_down(&mut self) {
        if self.lang_list.is_empty() {
            return;
        }
        if let Some(e) = self.expanded {
            let n = self.lang_list[e].file_list.len();
            if self.file_cursor + 1 < n {
                self.file_cursor += 1;
            } else {
                // 末行继续下移：收起并进入下一个语言
                self.expanded = None;
                if self.selected + 1 < self.lang_list.len() {
                    self.selected += 1;
                    self.load_logo();
                }
            }
        } else if self.selected + 1 < self.lang_list.len() {
            self.selected += 1;
            self.load_logo();
        }
    }

    pub fn move_up(&mut self) {
        if self.lang_list.is_empty() {
            return;
        }
        if self.expanded.is_some() {
            if self.file_cursor > 0 {
                self.file_cursor -= 1;
            } else {
                // 首行继续上移：收起文件列表
                self.expanded = None;
            }
        } else if self.selected > 0 {
            self.selected -= 1;
            self.load_logo();
        }
    }

    /// 展开/收起当前选中语言的文件列表
    pub fn toggle_expand(&mut self) {
        if self.lang_list.is_empty() {
            return;
        }
        if self.expanded.is_some() {
            self.expanded = None;
        } else {
            self.expanded = Some(self.selected);
            self.file_cursor = 0;
        }
    }

    pub fn collapse(&mut self) {
        self.expanded = None;
    }
}

/// 在多个候选位置查找 logos 目录，返回第一个存在的。
/// 查找顺序：目标仓库根目录、当前工作目录、可执行文件所在目录。
fn find_logos_dir(target: &Path) -> Option<PathBuf> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("logos")));
    let candidates: [Option<PathBuf>; 3] = [
        Some(target.join("logos")),
        Some(PathBuf::from("logos")),
        exe_dir,
    ];
    candidates.into_iter().flatten().find(|p| p.is_dir())
}

/// 语言名 -> 图标文件名（与 langs.rs 中的映射保持一致）
fn icon_for(lang: &str) -> &'static str {
    match lang {
        "Rust" => "rust",
        "Python" => "python",
        "JavaScript" => "javascript",
        "TypeScript" => "typescript",
        "C" => "c",
        "C++" => "cpp",
        "C#" => "csharp",
        "Go" => "go",
        "Java" => "java",
        "Kotlin" => "kotlin",
        "Swift" => "swift",
        "Scala" => "scala",
        "Ruby" => "ruby",
        "PHP" => "php",
        "Lua" => "lua",
        "R" => "r",
        "Dart" => "dart",
        "Julia" => "julia",
        "Haskell" => "haskell",
        "Zig" => "zig",
        "Shell" => "bash",
        "PowerShell" => "powershell",
        "CSS" => "css",
        "SCSS" => "css",
        "HTML" => "html",
        "Vue" => "vue",
        "Svelte" => "svelte",
        "Markdown" => "markdown",
        "SQL" => "sqlite",
        "SQLite" => "sqlite",
        "Dockerfile" => "docker",
        "TOML" => "default",
        "YAML" => "default",
        "JSON" => "default",
        "XML" => "default",
        "Text" => "default",
        "Config" => "default",
        "Lockfile" => "default",
        "GitIgnore" => "default",
        _ => "default",
    }
}