> **Language:** English | [简体中文](VI_GUIDELINES.zh-CN.md)

# `rooster-term` Visual Identity System (VI Kit)

This directory contains the complete brand visual identity assets for **`rooster-term`**, unified around the cartoon-geometric 3D-faceted colorful rooster mascot.

## 1. Directory Structure

- `github-social-preview.png`: `1280×640` GitHub repository Social Media Preview (Open Graph) banner
- `vi-board/`
  - `rooster-term-vi-system-board.jpg`: 16:9 full brand visual identity system board (primary brandmark, dark/light app icons, construction grid, color palette, and terminal mockup)
  - `rooster-term-app-icon-master.jpg`: 1:1 high-resolution Dark Mode master app icon render
- `svg/`
  - `rooster-term-icon-dark.svg`: Dark Mode pure vector application icon
  - `rooster-term-icon-light.svg`: Light Mode pure vector application icon
  - `rooster-term-horizontal-lockup.svg`: Horizontal brand lockup (Logo + `rooster-term` wordmark)
- `icons/` (synced directly to `packaging/icons/` and `crates/rooster-term/assets/`)
  - `icon-16.png`, `icon-32.png`, `icon-48.png`, `icon-64.png`, `icon-128.png`, `icon-256.png`, `icon-512.png`: Rounded-squircle transparent PNG icons in all standard sizes
  - `rooster.ico`: Multi-size Windows icon file (embedded into `rooster-term.exe` via `crates/rooster-term/build.rs`)
  - `icon-64.rgba`: `64×64` raw RGBA byte stream (`16,384` bytes), synced to `crates/rooster-term/assets/icon-64.rgba` for the `eframe` window icon
- `palette/`
  - `rooster-term-palette.json`: Standard color tokens and typography definitions

## 2. Color Tokens

| Role | Name | Hex | RGB | Usage |
| :--- | :--- | :--- | :--- | :--- |
| Primary BG | Midnight Slate | `#12161F` | `Rgb::new(18, 22, 31)` | Terminal background, Dark Mode icon base |
| Panel BG | Roost Charcoal | `#1C2230` | `Rgb::new(28, 34, 48)` | Session manager, SFTP panel, tab bar background |
| Brand Primary | Crest Amber | `#FF6B35` | `Rgb::new(255, 107, 53)` | Primary buttons (`primary_button`), rooster comb & wing |
| Brand Secondary | Dawn Gold | `#FFB800` | `Rgb::new(255, 184, 0)` | `tmux -CC` gateway badge, banner highlights, beak & feet |
| Accent Cyan | Terminal Cyan | `#38BDF8` | `Rgb::new(56, 189, 248)` | Active tab indicator line, terminal cursor, hyperlinks, body facets |
| Light Surface | Nordic Snow | `#F4F6F9` | `Rgb::new(244, 246, 249)` | Light Mode surface, Dark Mode primary foreground text, tail pennant |

## 3. CLI / Welcome ASCII Badge

```text
          \\//
         / o |-   rooster-term
   ___  /    /    Fast, memory-safe SSH & tmux terminal
  / >_\/  __/     v0.7.0
  \___/\ /  \
       /_\__/
```
