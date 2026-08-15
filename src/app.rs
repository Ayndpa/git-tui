use std::path::{Path, PathBuf};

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
    /// 当前展示 Logo 的语言图标名
    pub logo: Option<Logo>,
    pub running: bool,
    /// 目录解析失败的错误提示
    pub error: Option<String>,
}

impl App {
    pub fn new(target: PathBuf) -> Self {
        let mut app = App {
            target,
            git: GitInfo::default(),
            langs: LanguageStats { stats: vec![], total_files: 0, total_lines: 0 },
            lang_list: vec![],
            selected: 0,
            logo: None,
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
        self.load_logo();
    }

    /// 根据当前选中语言加载 Logo（懒加载 + 缓存，失败时静默回退）
    pub fn load_logo(&mut self) {
        let logos_dir = Path::new("logos");
        let Some(stat) = self.lang_list.get(self.selected) else {
            self.logo = None;
            return;
        };
        // 图标名在 langs.rs 里与 logos 目录文件名对应
        let icon_name = icon_for(&stat.name);
        self.logo = Logo::load(logos_dir, icon_name, &stat.name, 24, 8);
    }

    pub fn select_next(&mut self) {
        if !self.lang_list.is_empty() && self.selected + 1 < self.lang_list.len() {
            self.selected += 1;
            self.load_logo();
        }
    }

    pub fn select_prev(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
            self.load_logo();
        }
    }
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