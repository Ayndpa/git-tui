use std::path::Path;
use std::process::Command;

/// 从仓库收集到的 Git 信息
#[derive(Debug, Clone, Default)]
pub struct GitInfo {
    /// 仓库根目录（若 .git 向上找到）
    pub root: Option<String>,
    /// 当前分支名（或 detached HEAD 的短哈希）
    pub branch: Option<String>,
    /// 最近一条提交的说明
    pub last_commit: Option<String>,
    /// 最近提交作者
    pub last_author: Option<String>,
    /// 当前提交短哈希
    pub short_sha: Option<String>,
    /// 远程地址（取 origin，否则第一个）
    pub remote: Option<String>,
    /// 尚未提交的改动数（工作区 + 暂存区）
    pub dirty_count: usize,
    /// 未跟踪文件数
    pub untracked: usize,
    /// 相对仓库根的分支名带 ahead/behind 信息（如 main ↑1 ↓2）
    pub status_line: Option<String>,
}

fn run_git(args: &[&str], cwd: &Path) -> Option<String> {
    Command::new("git")
        .args(args)
        .current_dir(cwd)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
}

/// 读取仓库信息。`dir` 可以是仓库内任意路径。
pub fn collect(dir: &Path) -> GitInfo {
    let mut info = GitInfo::default();

    // 仓库根目录
    if let Some(root) = run_git(&["rev-parse", "--show-toplevel"], dir) {
        info.root = Some(root.clone());
    } else {
        return info; // 不是 git 仓库，其余信息无从谈起
    }
    let root = Path::new(info.root.as_deref().unwrap_or(""));

    // 分支名（无分支时为 detached HEAD 提示）
    if let Some(branch) = run_git(&["symbolic-ref", "--short", "HEAD"], root) {
        info.branch = Some(branch);
    } else if let Some(sha) = run_git(&["rev-parse", "--short", "HEAD"], root) {
        info.branch = Some(format!("(detached) {sha}"));
    }

    // 远程地址（优先 origin）
    let remotes = run_git(&["remote"], root).unwrap_or_default();
    let mut remote_lines = remotes.lines();
    if let Some(first) = remote_lines.next() {
        info.remote = run_git(&["remote", "get-url", first], root);
    }

    // 最近一次提交
    info.short_sha = run_git(&["rev-parse", "--short", "HEAD"], root);
    info.last_commit = run_git(
        &["log", "-1", "--format=%s", "--no-decorate"],
        root,
    );
    info.last_author = run_git(&["log", "-1", "--format=%an"], root);

    // 工作区状态：改动数 + 未跟踪数
    let status = run_git(
        &["status", "--porcelain", "--untracked-files=all"],
        root,
    )
    .unwrap_or_default();
    for line in status.lines() {
        match line.as_bytes().first() {
            Some(b'?') => info.untracked += 1,
            _ => info.dirty_count += 1,
        }
    }

    // 分支进度（ahead/behind）
    if let Some(upstream) = run_git(
        &["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"],
        root,
    )
        && let Some(counts) = run_git(
            &[
                "rev-list",
                "--left-right",
                "--count",
                &format!("{upstream}...HEAD"),
            ],
            root,
        ) {
            let mut parts = counts.split_whitespace();
            let behind = parts.next().unwrap_or("0").parse::<i64>().unwrap_or(0);
            let ahead = parts.next().unwrap_or("0").parse::<i64>().unwrap_or(0);
            let mut line = String::new();
            if ahead > 0 {
                line.push_str(&format!(" ↑{ahead}"));
            }
            if behind > 0 {
                line.push_str(&format!(" ↓{behind}"));
            }
            if !line.is_empty() {
                info.status_line = Some(line);
            }
        }

    info
}
