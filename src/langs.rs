use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// 一种语言及其统计信息
#[derive(Debug, Clone)]
pub struct LangStat {
    pub name: String,
    /// 内置图标名（对应 assets/logos 下的 PNG 文件名）
    pub icon: String,
    /// 文件数
    pub files: usize,
    /// 代码行数（近似，按文件统计）
    pub lines: usize,
    /// GitHub 语言条颜色（CSS 十六进制），无法映射时用灰色
    pub color: String,
    /// 该语言的文件列表（相对路径 + 行数），按行数降序
    pub file_list: Vec<FileStat>,
}

/// 单个文件的统计信息
#[derive(Debug, Clone)]
pub struct FileStat {
    /// 相对仓库扫描根目录的路径（统一使用 `/` 分隔符）
    pub path: String,
    pub lines: usize,
}

/// 扩展名 -> (语言名, 语言图标文件名, GitHub 配色)
const LANG_MAP: &[(&str, &str, &str, &str)] = &[
    ("rs", "Rust", "rust", "#dea584"),
    ("toml", "TOML", "default", "#9c4221"),
    ("py", "Python", "python", "#3572A5"),
    ("js", "JavaScript", "javascript", "#f1e05a"),
    ("jsx", "JavaScript", "javascript", "#f1e05a"),
    ("mjs", "JavaScript", "javascript", "#f1e05a"),
    ("ts", "TypeScript", "typescript", "#3178c6"),
    ("tsx", "TypeScript", "typescript", "#3178c6"),
    ("c", "C", "c", "#555555"),
    ("h", "C", "c", "#555555"),
    ("cpp", "C++", "cpp", "#f34b7d"),
    ("cc", "C++", "cpp", "#f34b7d"),
    ("cxx", "C++", "cpp", "#f34b7d"),
    ("hpp", "C++", "cpp", "#f34b7d"),
    ("cs", "C#", "csharp", "#178600"),
    ("go", "Go", "go", "#00ADD8"),
    ("java", "Java", "java", "#b07219"),
    ("kt", "Kotlin", "kotlin", "#A97BFF"),
    ("kts", "Kotlin", "kotlin", "#A97BFF"),
    ("swift", "Swift", "swift", "#F05138"),
    ("scala", "Scala", "scala", "#c22d40"),
    ("rb", "Ruby", "ruby", "#701516"),
    ("php", "PHP", "php", "#4F5D95"),
    ("lua", "Lua", "lua", "#000080"),
    ("r", "R", "r", "#198CE7"),
    ("dart", "Dart", "dart", "#00B4AB"),
    ("jl", "Julia", "julia", "#a270ba"),
    ("hs", "Haskell", "haskell", "#5e5086"),
    ("zig", "Zig", "zig", "#ec915c"),
    ("sh", "Shell", "bash", "#89e051"),
    ("bash", "Shell", "bash", "#89e051"),
    ("zsh", "Shell", "bash", "#89e051"),
    ("ps1", "PowerShell", "powershell", "#012456"),
    ("css", "CSS", "css", "#663399"),
    ("scss", "SCSS", "css", "#c6538c"),
    ("html", "HTML", "html", "#e34c26"),
    ("htm", "HTML", "html", "#e34c26"),
    ("vue", "Vue", "vue", "#41b883"),
    ("svelte", "Svelte", "svelte", "#ff3e00"),
    ("md", "Markdown", "markdown", "#083fa1"),
    ("markdown", "Markdown", "markdown", "#083fa1"),
    ("sql", "SQL", "sqlite", "#e38c00"),
    ("sqlite", "SQLite", "sqlite", "#e38c00"),
    ("dockerfile", "Dockerfile", "docker", "#384d54"),
    ("yml", "YAML", "default", "#cb171e"),
    ("yaml", "YAML", "default", "#cb171e"),
    ("json", "JSON", "default", "#292929"),
    ("xml", "XML", "default", "#0060ac"),
    ("txt", "Text", "default", "#606060"),
    ("conf", "Config", "default", "#8a8a8a"),
    ("cfg", "Config", "default", "#8a8a8a"),
    ("ini", "Config", "default", "#8a8a8a"),
    ("lock", "Lockfile", "default", "#aaaaaa"),
    ("gitignore", "GitIgnore", "default", "#606060"),
];

/// 返回 (语言名, 图标文件名, GitHub 配色)。`file_name` 用于特殊文件名匹配
/// （如 Dockerfile、.gitignore）。找不到时回退为 "Text"。
pub fn detect_language(file_name: &str) -> (String, String, String) {
    let lower = file_name.to_lowercase();
    if lower == "dockerfile" || lower.ends_with(".dockerfile") {
        return map_to("dockerfile");
    }
    if lower.ends_with(".gitignore") {
        return map_to("gitignore");
    }
    let ext = Path::new(file_name)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if ext.is_empty() {
        return ("Text".into(), "default".into(), "#606060".into());
    }
    if let Some(&(_, lang, icon, color)) = LANG_MAP.iter().find(|(e, _, _, _)| *e == ext) {
        return (lang.to_string(), icon.to_string(), color.to_string());
    }
    // 未知扩展名归为 Text，但保留原始扩展名提示
    (format!("Text ({ext})"), "default".into(), "#606060".into())
}

fn map_to(key: &str) -> (String, String, String) {
    let (_, lang, icon, color) = LANG_MAP
        .iter()
        .find(|(e, _, _, _)| *e == key)
        .expect("key must exist in LANG_MAP");
    (lang.to_string(), icon.to_string(), color.to_string())
}

/// 语言统计结果，按行数降序排列
pub struct LanguageStats {
    pub stats: Vec<LangStat>,
    pub total_files: usize,
    pub total_lines: usize,
}

/// 递归扫描 `root` 下的文件并统计各语言占比。
/// 跳过常见构建产物与版本控制目录。
pub fn scan_languages(root: &Path) -> LanguageStats {
    // 需要跳过的目录名（任意层级匹配）
    const SKIP_DIRS: &[&str] = &[
        ".git", ".hg", ".svn", "target", "node_modules", "dist", "build", "out", "vendor",
        "bin", "obj", "__pycache__", ".gradle", ".idea", ".vscode", "coverage", ".next",
        ".nuxt", ".cache", "Pods",
    ];
    const SKIP_EXTS: &[&str] = &["png", "jpg", "jpeg", "gif", "webp", "ico", "bmp", "svg", "woff", "woff2", "ttf", "eot", "exe", "dll", "so", "dylib", "o", "a", "lib", "class", "jar", "zip", "gz", "tar", "7z", "rar", "lock"];

    let mut counts: BTreeMap<String, (String, String, Vec<FileStat>)> = BTreeMap::new();
    let mut total_files = 0usize;
    let mut total_lines = 0usize;

    fn walk(
        root: &Path,
        dir: &Path,
        counts: &mut BTreeMap<String, (String, String, Vec<FileStat>)>,
        total_files: &mut usize,
        total_lines: &mut usize,
    ) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let file_name = entry.file_name().to_string_lossy().to_lowercase();
            if path.is_dir() {
                if !SKIP_DIRS.iter().any(|d| file_name == *d) {
                    walk(root, &path, counts, total_files, total_lines);
                }
            } else {
                let ext = path
                    .extension()
                    .map(|e| e.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                if SKIP_EXTS.iter().any(|e| *e == ext) {
                    continue;
                }
                // 统计行数（忽略空文件与读取失败）
                let lines = fs::read_to_string(&path)
                    .map(|s| s.lines().count())
                    .unwrap_or(1);
                let fname = entry.file_name().to_string_lossy().into_owned();
                let (lang, icon, color) = detect_language(&fname);
                let rel = path
                    .strip_prefix(root)
                    .map(|p| p.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_else(|_| fname.clone());
                let entry = counts
                    .entry(lang.clone())
                    .or_insert_with(|| (icon, color, Vec::new()));
                entry.2.push(FileStat { path: rel, lines });
                *total_files += 1;
                *total_lines += lines;
            }
        }
    }

    walk(root, root, &mut counts, &mut total_files, &mut total_lines);

    let mut stats: Vec<LangStat> = counts
        .into_iter()
        .map(|(name, (icon, color, mut file_list))| {
            file_list.sort_by(|a, b| b.lines.cmp(&a.lines).then_with(|| a.path.cmp(&b.path)));
            let files = file_list.len();
            let lines = file_list.iter().map(|f| f.lines).sum();
            LangStat {
                name,
                icon,
                files,
                lines,
                color,
                file_list,
            }
        })
        .filter(|s| s.files > 0)
        .collect();
    stats.sort_by_key(|b| std::cmp::Reverse(b.lines));

    LanguageStats { stats, total_files, total_lines }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_common_languages() {
        assert_eq!(detect_language("main.rs").0, "Rust");
        assert_eq!(detect_language("app.py").0, "Python");
        assert_eq!(detect_language("index.tsx").0, "TypeScript");
        assert_eq!(detect_language("style.css").0, "CSS");
        assert_eq!(detect_language("Dockerfile").0, "Dockerfile");
        assert_eq!(detect_language("README.md").0, "Markdown");
        assert_eq!(detect_language("noext").0, "Text");
    }

    #[test]
    fn scan_skips_target_and_git() {
        // 临时目录模拟一个项目
        let dir = std::env::temp_dir().join(format!("git-tui-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::create_dir_all(dir.join("target")).unwrap();
        fs::create_dir_all(dir.join(".git")).unwrap();
        fs::write(dir.join("src/main.rs"), "fn main() {}\nfn foo() {}\n").unwrap();
        fs::write(dir.join("src/lib.rs"), "a\nb\nc\nd\ne\n").unwrap();
        fs::write(dir.join("src/app.py"), "print('hi')\n").unwrap();
        fs::write(dir.join("target/x.rs"), "junk\n").unwrap();
        fs::write(dir.join(".git/head"), "junk\n").unwrap();

        let result = scan_languages(&dir);
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(result.total_files, 3);
        let rust = result.stats.iter().find(|s| s.name == "Rust").unwrap();
        assert_eq!(rust.files, 2);
        assert_eq!(rust.lines, 7);
        // 文件列表按行数降序
        assert_eq!(rust.file_list[0].path, "src/lib.rs");
        assert_eq!(rust.file_list[0].lines, 5);
        assert_eq!(rust.file_list[1].path, "src/main.rs");
        assert_eq!(rust.file_list[1].lines, 2);
        assert!(result.stats.iter().any(|s| s.name == "Python" && s.files == 1));
        assert!(!result.stats.iter().any(|s| s.name == "Text"));
    }
}
