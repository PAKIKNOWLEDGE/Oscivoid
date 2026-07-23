# Oscivoid

像素风格数字时钟 TUI 应用，使用 FIGlet 字体渲染，支持多种流行配色主题。

## Preview

![screenshot](./2026-07-19_18-36.png)

## 功能

- **实时时钟** — 时:分:秒，带冒号闪烁动画
- **日期显示** — 星期、月份、日、年
- **Day / Year 进度条** — 紧凑 LineGauge 显示
- **12 种流行配色主题** — 按 `t` 循环切换
  - Catppuccin (Latte / Frappuccino / Macchiato / Mocha)
  - Tokyo Night (Night / Storm / Moon / Day)
  - Rose Pine · Dracula · Nord · Gruvbox Dark
- **3 种显示模式** — 按 `Tab` 切换
  - Full: 装饰 + 日期 + 时钟 + 进度条
  - Clock: 仅时钟，沉浸式极简
  - Compact: 日期 + 时钟 + 进度条
- **多种 FIGlet 字体** — 按 `←` `→` 切换
- **终端标题同步** — 窗口标题显示当前时间
- **颜色自定义** — 通过 `config.toml` 配置
- **透明背景** — 配合终端透明度使用

## 安装

### 从源码编译

```bash
cargo build --release
./target/release/oscivoid
```

### 静态二进制分发

编译不依赖系统库的静态二进制，可在任何 Linux 上运行：

```bash
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
```

或使用打包脚本：

```bash
TARGET=x86_64-unknown-linux-musl ./pack.sh
# 产出 oscivoid-0.2.0.tar.gz
```

### NixOS

```bash
nix-shell
cargo run
```

## 使用

```bash
./oscivoid
```

### 快捷键

| 键 | 功能 |
|----|------|
| `←` `→` | 切换字体 |
| `t` | 循环切换配色主题 |
| `Tab` | 切换显示模式 |
| `q` / `Esc` | 退出 |

## 配置

编辑 `config.toml` 自定义外观：

```toml
[display]
tick_rate_ms = 200      # 刷新率（毫秒）
theme_index = 0          # 默认主题
transparent = false      # 透明背景

[colors]
# 自定义颜色（当 theme_index = 0 时生效）
# 格式: {bg,clock,date,progress,deco}_{r,g,b}
bg_r = 42; bg_g = 26; bg_b = 58
clock_r = 255; clock_g = 182; clock_b = 193
```

## 字体

支持 FIGlet 字体格式（`.flf` 文件）。两个默认字体已编译进二进制：

- [ANSI Shadow](https://github.com/patorjk/figlet.js/tree/master/fonts)
- Terrace

将额外的 `.flf` 文件放在工作目录即可自动加载。
