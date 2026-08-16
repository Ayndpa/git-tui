# git-tui

一个用 Rust 编写的 Git 仓库信息查看器（TUI）。在终端里展示任意 Git 仓库的分支、提交、工作区状态，以及类似 GitHub 的语言组成统计，并为选中的语言渲染内置 Logo。

## 功能特性

- **Git 信息面板**：仓库路径、远程地址、当前分支（含 `↑n ↓n` ahead/behind 提示）、最近提交哈希/说明/作者、未提交与未跟踪文件数
- **语言组成统计**：按行数统计各语言占比，GitHub 风格配色与占比条；展开后可按行数降序查看该语言的每个文件
- **语言 Logo 展示**：内置 30+ 语言图标（编译期嵌入二进制），随选中语言切换
- **终端自适应**：使用 half-blocks 字符协议渲染图像，任何终端都能显示；通过 OSC 查询终端背景色合成 Logo 透明区域，视觉上无背景色块

## 依赖要求

- Rust（edition 2024）工具链
- `git` 可执行文件位于 PATH 中

## 构建与运行

```powershell
# 直接运行（查看指定路径的仓库）
cargo run --release -- E:\path\to\repo

# 不带参数时，默认分析当前工作目录
cargo run --release

# 构建
cargo build --release

# 体积优化的构建（opt-level=z + LTO + strip）
.\build-min-size.ps1
```

将构建产物所在目录加入 `PATH` 环境变量后，在任意仓库目录下直接运行 `git-tui` 即可分析当前目录。

## 按键操作

| 按键 | 功能 |
| --- | --- |
| `↑` / `↓` | 选择语言（展开时遍历文件列表） |
| `Enter` / `→` / `空格` | 展开/收起当前语言的文件列表 |
| `←` / `Esc` | 收起文件列表（未展开时 `Esc` 退出） |
| `r` | 重新解析仓库 |
| `q` | 退出 |

## 项目结构

```
src/
├── main.rs     # 入口：参数解析、终端能力查询、事件循环与按键处理
├── app.rs      # 应用状态：选中/展开、滚动、重新加载
├── gitinfo.rs  # 调用 git 命令收集仓库信息
├── langs.rs    # 递归扫描文件，统计各语言文件数与行数
├── logo.rs     # 内置图标的解码与渲染状态（include_bytes! 嵌入）
└── ui.rs       # ratatui 界面绘制

assets/logos/   # 各语言 PNG 图标（编译期嵌入）
```

## 测试

```powershell
cargo test
```

## 致谢

- [ratatui](https://github.com/ratatui/ratatui) — TUI 框架
- [ratatui-image](https://github.com/brooklet/ratatui-image) — 终端图像渲染
- [crossterm](https://github.com/crossterm-rs/crossterm) — 终端后端
