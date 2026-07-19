# Oscivoid

像素风格数字时钟 TUI 应用，使用 FIGlet 字体渲染。

---

## Preview

![](./2026-07-19_18-36.png)

## 功能

- 实时时钟显示（时:分:秒）
- 日期显示
- Day/Year 进度条
- 多种 FIGlet 字体支持
- 自定义颜色配置
- 透明背景支持

## 安装

### 从源码编译

```bash
# 需要 Rust 工具链
cargo build --release

# 或使用打包脚本
./pack.sh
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

- `← →` - 切换字体
- `q / Esc` - 退出

## 配置

编辑 `config.toml` 自定义外观：

```toml
[display]
tick_rate_ms = 200      # 刷新率
transparent = false     # 透明背景

[colors]
bg_r = 42               # 背景色
bg_g = 26
bg_b = 58
clock_r = 255           # 时钟颜色
clock_g = 182
clock_b = 193
```

## 字体

支持 FIGlet 字体格式（`.flf` 文件）。将字体文件放在项目根目录：

- [ANSI Shadow](https://github.com/patorjk/figlet.js/tree/master/fonts)
- [更多字体](http://www.figlet.org/fontdb.cgi)
