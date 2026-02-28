<p align="center">
  <img
    src="assets/icon.svg"
    width="128" height="128" alt="hexr icon" />
</p>
<h1 align="center">hexr</h1>

<p align="center">
  <a href="https://rust-lang.org/tools/install" target="_blank" rel="noopener noreferrer"><img alt="Rust 1.88.0" src="https://img.shields.io/badge/Rust-1.88.0%2B-C98372?style=for-the-badge&cacheSeconds=4300&labelColor=192330" /></a>
  <a href="https://github.com/WhoSowSee/hexr/stargazers"><img src="https://img.shields.io/github/stars/WhoSowSee/hexr?colorA=192330&colorB=khaki&style=for-the-badge&cacheSeconds=4300"></a>
  <a href="https://github.com/WhoSowSee/hexr/issues"><img src="https://img.shields.io/github/issues/WhoSowSee/hexr?colorA=192330&colorB=skyblue&style=for-the-badge&cacheSeconds=4300"></a>
  <a href="https://github.com/WhoSowSee/hexr/contributors"><img src="https://img.shields.io/github/contributors/WhoSowSee/hexr?colorA=192330&colorB=8FD1C7&style=for-the-badge&cacheSeconds=4300"></a>
  <a href="https://github.com/WhoSowSee/hexr/network/members"><img src="https://img.shields.io/github/forks/WhoSowSee/hexr?colorA=192330&colorB=CFA7FF&style=for-the-badge&cacheSeconds=4300"></a>
</p>

<p align="center">Minimal terminal hex editor written in Rust</p>

<div style="text-align: center;">
  <img src="assets/preview.png" alt="hexr preview" width="1000px">
</div>

---

> [!TIP]
> **Russian version:** [README-RU.md](README-RU.md)

## ✨ Features

- Interactive hex + ASCII editing in terminal
- Standard and Vim keymaps
- Two view styles: `pretty` and `simple`
- Theming support
- Open from file or from stdin (`[command] | hexr`)
- Undo/redo, search, selection, copy/cut/paste

## 📦 Installation

### 🦀 Install from crates.io

```bash
cargo install hexr
```

This installs the latest published release from crates.io into your Cargo bin directory

### ⚙️ Install from source

```bash
git clone https://github.com/WhoSowSee/hexr.git hexr
cd hexr
cargo install --path .
```

The command above builds hexr and places the binary into the Cargo bin directory (usually `~/.cargo/bin`)

### 🛠️ Build

```bash
git clone https://github.com/WhoSowSee/hexr.git hexr
cd hexr
cargo build --release
```

## 🚀 Usage

```bash
# Empty buffer
hexr

# Open file
hexr sample.bin

# Read from stdin
xxd -r -p dump.hex | hexr
```

## 🧩 CLI options

```text
-h, --help
-v, --version
-t, --theme <name>

-k, --keymap <standard|vim>

-w, --view <pretty|simple>
```

Available themes:

```text
terminal, kanagawa, tokyonight, catppuccin, gruvbox, material-ocean, nord, monokai
```

Example:

```bash
hexr --theme nord --keymap vim --view pretty sample.bin
```

## 🎹 Keybindings

### 🧭 Standard & Vim

- `Arrow keys`: move cursor
- `Esc`: abort selection / reset soft input state
- `:`: enter command
- `/`: search
- `n` `N`: jump to next/previous match
- `[` `]`: increase/decrease number of columns
- `Ctrl+G`: show file name and current position
- `Ctrl+L`: redraw screen

### 🧰 Standard keymap

- `Tab`: switch between hex and ascii input
- `Ctrl+Q`: quit
- `Ctrl+W` `Ctrl+E`: jump to start/end of screen/file
- `Ctrl+K` `Ctrl+J`: scroll up/down one page
- `Ctrl+D`: delete current byte or selection
- `Ctrl+N`: switch between replace and insert modes
- `Ctrl+S`: save (prompts filename for unnamed buffer)
- `Ctrl+F`: search
- `Ctrl+Z` `Ctrl+Y`: undo/redo
- `Ctrl+C` `Ctrl+X` `Ctrl+V`: copy/cut/paste
- `Ctrl+P`: paste and move cursor
- `Ctrl+T`: start/stop selection
- `Ctrl+A`: select all
- `Ctrl+O`: suspend editor (`fg` to continue on Unix)
- `+` `-`: increment/decrement current byte

### ⚡ Vim keymap

- `t`: switch between hex and ascii input
- `q`: quit
- `h` `j` `k` `l`: move cursor
- `i`: switch between replace and insert modes
- `u` `r`: undo/redo
- `v`: start a selection
- `x`: delete current byte or selection
- `s`: substitute current byte or selection
- `y`: copy current byte or selection to clipboard
- `p`: paste
- `P`: paste and move cursor
- `Ctrl+W` `Ctrl+E`: scroll up/down one page
- `g` `G`: jump to start/end of screen or file
- `^` `$`: jump to start/end of current line
- `Ctrl+Z`: suspend editor (`fg` to continue on Unix)
- `Ctrl+A` `Ctrl+D`: increment/decrement current byte

## 🧾 Command mode (`:`)

- `q` - quit
- `q!` - force quit without save check
- `w [filename]` - save
- `wq [filename]` - save and quit
- `x [filename]` - save and quit
- `colors y/n` - toggle colors
- `<offset>` - jump to offset (`hex`, `dec`, `oct` formats supported)

## 🔍 Search mode (`/`)

- `/x <hex-bytes>` - search hex bytes
- `/s <text>` - search UTF-8 text
- `/w <text>` - search UCS-2 text

<p align="center">
  <img src="https://raw.githubusercontent.com/catppuccin/catppuccin/main/assets/footers/gray0_ctp_on_line.svg?sanitize=true" alt="catppuccin" />
</p>

<p align="center">
  <i><code>&copy 2026-present <a href="https://github.com/WhoSowSee">WhoSowSee</a></code></i>
</p>

<div align="center">
  <a href="https://github.com/WhoSowSee/hexr/blob/main/LICENSE"><img src="https://img.shields.io/github/license/WhoSowSee/hexr?style=for-the-badge&color=CBA6F7&logoColor=cdd6f4&labelColor=302D41" alt="LICENSE"></a>&nbsp;&nbsp;
</div>
