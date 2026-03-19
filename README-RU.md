<p align="center">
  <img
    src="assets/icon.svg"
    width="128" height="128" alt="иконка hexr" />
</p>
<h1 align="center">hexr</h1>

<p align="center">
  <a href="https://rust-lang.org/tools/install" target="_blank" rel="noopener noreferrer"><img alt="Rust 1.88.0" src="https://img.shields.io/badge/Rust-1.88.0%2B-C98372?style=for-the-badge&cacheSeconds=4300&labelColor=192330" /></a>
  <a href="https://github.com/WhoSowSee/hexr/stargazers"><img src="https://img.shields.io/github/stars/WhoSowSee/hexr?colorA=192330&colorB=khaki&style=for-the-badge&cacheSeconds=4300"></a>
  <a href="https://github.com/WhoSowSee/hexr/issues"><img src="https://img.shields.io/github/issues/WhoSowSee/hexr?colorA=192330&colorB=skyblue&style=for-the-badge&cacheSeconds=4300"></a>
  <a href="https://github.com/WhoSowSee/hexr/contributors"><img src="https://img.shields.io/github/contributors/WhoSowSee/hexr?colorA=192330&colorB=8FD1C7&style=for-the-badge&cacheSeconds=4300"></a>
  <a href="https://github.com/WhoSowSee/hexr/network/members"><img src="https://img.shields.io/github/forks/WhoSowSee/hexr?colorA=192330&colorB=CFA7FF&style=for-the-badge&cacheSeconds=4300"></a>
</p>

<p align="center">Минималистичный hex-редактор для терминала на Rust</p>

<div style="text-align: center;">
  <img src="assets/preview.png" alt="превью hexr" width="800px">
</div>

---

> [!TIP]
> **English version:** [README.md](README.md)

## ✨ Возможности

- Интерактивное редактирование в hex + ASCII прямо в терминале
- Раскладки клавиш Standard и Vim
- Два стиля отображения: `pretty` и `simple`
- Поддержка тем оформления
- Открытие из файла или из stdin (`[command] | hexr`)
- Undo/redo, поиск, выделение, copy/cut/paste

## 📦 Установка

### 🦀 Установка из crates.io

```bash
cargo install hexr
```

Устанавливает последнюю опубликованную версию из crates.io в директорию бинарников Cargo

### ⚙️ Установка из исходников

```bash
git clone https://github.com/WhoSowSee/hexr.git hexr
cd hexr
cargo install --path .
```

Команда выше собирает `hexr` и кладет бинарник в директорию Cargo bin (обычно `~/.cargo/bin`)

### 🛠️ Сборка

```bash
git clone https://github.com/WhoSowSee/hexr.git hexr
cd hexr
cargo build --release
```

## 🚀 Использование

```bash
# Пустой буфер
hexr

# Открыть файл
hexr sample.bin

# Читать из stdin
xxd -r -p dump.hex | hexr
```

## 🧩 CLI-параметры

```text
-h, --help
-v, --version
-t, --theme <name>

-k, --keymap <standard|vim>

-w, --view <pretty|simple>
```

Доступные темы:

```text
terminal, kanagawa, tokyonight, catppuccin, gruvbox, material-ocean, nord, monokai
```

Пример:

```bash
hexr --theme nord --keymap vim --view pretty sample.bin
```

## 🎹 Горячие клавиши

### 🧭 Standard и Vim

- `Arrow keys`: перемещение курсора
- `Esc`: отмена выделения / сброс мягкого состояния ввода
- `Backspace`: удалить предыдущий байт или выделение
- `Delete`: удалить текущий байт или выделение
- `:`: перейти в командный режим
- `/`: поиск
- `n` `N`: перейти к следующему/предыдущему совпадению
- `[` `]`: уменьшить/увеличить число колонок
- `Ctrl+G`: показать имя файла и текущую позицию
- `Ctrl+L`: перерисовать экран

> [!NOTE]
> Новый пустой буфер автоматически переходит в режим вставки при первом вводе байта. Существующие файлы открываются в режиме замены; чтобы дописывать в конец файла, сначала включите режим вставки (`Ctrl+N` в standard, `i` в vim).

### 🧰 Раскладка Standard

- `Tab`: переключение между hex- и ascii-вводом
- `Ctrl+Q`: выход
- `Ctrl+W` `Ctrl+E`: переход к началу/концу экрана или файла
- `Ctrl+K` `Ctrl+J`: прокрутка на страницу вверх/вниз
- `Ctrl+D`: удалить текущий байт или выделение
- `Ctrl+N`: переключение между режимами replace и insert
- `Ctrl+S`: сохранить (для безымянного буфера запросит имя файла)
- `Ctrl+F`: поиск
- `Ctrl+Z` `Ctrl+Y`: undo/redo
- `Ctrl+C` `Ctrl+X` `Ctrl+V`: copy/cut/paste
- `Ctrl+P`: вставить и сдвинуть курсор
- `Ctrl+T`: начать/остановить выделение
- `Ctrl+A`: выделить все
- `Ctrl+O`: приостановить редактор (`fg` для продолжения в Unix)
- `+` `-`: увеличить/уменьшить текущий байт

### ⚡ Раскладка Vim

- `t`: переключение между hex- и ascii-вводом
- `q`: выход
- `h` `j` `k` `l`: перемещение курсора
- `i`: переключение между режимами replace и insert
- `u` `r`: undo/redo
- `v`: начать выделение
- `x`: удалить текущий байт или выделение
- `s`: заменить текущий байт или выделение
- `y`: копировать текущий байт или выделение в буфер обмена
- `p`: вставить
- `P`: вставить и сдвинуть курсор
- `Ctrl+W` `Ctrl+E`: прокрутка на страницу вверх/вниз
- `g` `G`: переход к началу/концу экрана или файла
- `^` `$`: переход к началу/концу текущей строки
- `Ctrl+Z`: приостановить редактор (`fg` для продолжения в Unix)
- `Ctrl+A` `Ctrl+D`: увеличить/уменьшить текущий байт

## 🧾 Командный режим (`:`)

- `q` - выйти
- `q!` - выйти принудительно без проверки сохранения
- `w [filename]` - сохранить
- `wq [filename]` - сохранить и выйти
- `x [filename]` - сохранить и выйти
- `colors y/n` - включить/выключить цвета
- `<offset>` - перейти к смещению (поддерживаются `hex`, `dec`, `oct`)

## 🔍 Режим поиска (`/`)

- `/x <hex-bytes>` - поиск по hex-байтам
- `/s <text>` - поиск UTF-8 текста
- `/w <text>` - поиск UCS-2 текста

<p align="center">
  <img src="https://raw.githubusercontent.com/catppuccin/catppuccin/main/assets/footers/gray0_ctp_on_line.svg?sanitize=true" alt="catppuccin" />
</p>

<p align="center">
  <i><code>&copy 2026-present <a href="https://github.com/WhoSowSee">WhoSowSee</a></code></i>
</p>

<div align="center">
  <a href="https://github.com/WhoSowSee/hexr/blob/main/LICENSE"><img src="https://img.shields.io/github/license/WhoSowSee/hexr?style=for-the-badge&color=CBA6F7&logoColor=cdd6f4&labelColor=302D41" alt="LICENSE"></a>&nbsp;&nbsp;
</div>
