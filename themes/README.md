# Theme Scheme & Theme Store Examples / 主题方案与主题市场示例 / Beispiele für Themes & Theme Store

> Languages: [English](#english) · [中文](#中文) · [Deutsch](#deutsch)

---

## English

A complete, import-ready colors-only Shirabe theme scheme and a minimal Theme Store index (`format = 1`). All text contrast pairs satisfy WCAG 2.1 AA (`>= 4.5:1`), and accent/data-visualization pairs satisfy UI graphics contrast (`>= 3.0:1`).

### Files

| File | Format | Purpose |
|---|---|---|
| `slate-amber.toml` | TOML (`format = 1`) | Dual-variant (`[dark]` and `[light]`) theme defining all 21 editable color tokens; `status_danger` is permanently locked by Shirabe (`#E5735C` dark / `#C93B2B` light) |
| `themes.json` | Pure JSON (`format = 1`) | Minimal Theme Store index referencing `slate-amber.toml` with a 5-color preview strip `[window_bg, card_bg, text_primary, accent, proxy]` |

### Contrast Summary (WCAG 2.1 AA)

| Variant | Color Pair | Ratio | Threshold | Status |
|---|---|---|---|---|
| Dark | `text` (`#EDF1F7`) on `card` (`#1F252F`) | `13.58 : 1` | `>= 4.5 : 1` | Pass |
| Dark | `text` (`#EDF1F7`) on `background` (`#151920`) | `15.54 : 1` | `>= 4.5 : 1` | Pass |
| Dark | `text_secondary` (`#B2BDCC`) on `card` (`#1F252F`) | `8.10 : 1` | `>= 4.5 : 1` | Pass |
| Dark | `text_tertiary` (`#9AA6B8`) on `card` (`#1F252F`) | `6.25 : 1` | `>= 4.5 : 1` | Pass |
| Dark | `accent_foreground` (`#151920`) on `accent` (`#E6A845`) | `8.43 : 1` | `>= 4.5 : 1` | Pass |
| Dark | `accent` / `upload` on `card` | `7.37 : 1` | `>= 3.0 : 1` | Pass |
| Dark | `download` (`#6FA8E8`) on `card` (`#1F252F`) | `6.19 : 1` | `>= 3.0 : 1` | Pass |
| Light | `text` (`#18202B`) on `card` (`#FFFFFF`) | `16.40 : 1` | `>= 4.5 : 1` | Pass |
| Light | `text` (`#18202B`) on `background` (`#F4F6F9`) | `15.15 : 1` | `>= 4.5 : 1` | Pass |
| Light | `text_secondary` (`#4B5666`) on `card` (`#FFFFFF`) | `7.44 : 1` | `>= 4.5 : 1` | Pass |
| Light | `text_tertiary` (`#626E80`) on `card` (`#FFFFFF`) | `5.17 : 1` | `>= 4.5 : 1` | Pass |
| Light | `accent_foreground` (`#FFFFFF`) on `accent` (`#9A6315`) | `5.04 : 1` | `>= 4.5 : 1` | Pass |
| Light | `accent` / `upload` on `card` | `5.04 : 1` | `>= 3.0 : 1` | Pass |
| Light | `download` (`#2865A8`) on `card` (`#FFFFFF`) | `5.97 : 1` | `>= 3.0 : 1` | Pass |

### Import & Hosting

1. **Import a single theme**: Open **Settings › Appearance**, click **Import → Choose File…**, pick `slate-amber.toml` (or paste its contents via **Paste**), inspect the live preview, and click **Save & Apply**.
2. **Host a custom Theme Store**: Serve `themes.json` and `slate-amber.toml` from the same public `https://` origin, then add the `themes.json` URL under **Settings › Appearance › Theme Store**. For production distribution, add the `sha256` field (64 lowercase hex characters) for `slate-amber.toml` so Kirika Core verifies release integrity.

### Documentation

- Documentation: [https://docs.shirabe.de/](https://docs.shirabe.de/)
- Reference: [https://docs.shirabe.de/reference](https://docs.shirabe.de/reference)

---

## 中文

本目录提供一套可直接导入的纯颜色主题方案与最小主题市场索引（`format = 1`）。深浅双变体的全部文本配对均满足 WCAG 2.1 AA（`>= 4.5:1`），强调色与数据可视化配对满足 UI 图形对比度门槛（`>= 3.0:1`）。

### 文件清单

| 文件 | 格式 | 用途 |
|---|---|---|
| `slate-amber.toml` | TOML（`format = 1`） | 同时包含 `[dark]` 与 `[light]` 双变体，涵盖全部 21 个可编辑颜色 token；危险红 `status_danger` 由 Shirabe 永久锁定（深色 `#E5735C` / 浅色 `#C93B2B`） |
| `themes.json` | 纯 JSON（`format = 1`） | 最小主题市场索引（不含注释），引用同目录 `slate-amber.toml` 并提供 5 色预览条 `[window_bg, card_bg, text_primary, accent, proxy]` |

### 导入与托管方式

1. **导入单个主题**：打开 **Settings › Appearance**，点击 **Import → Choose File…** 选择 `slate-amber.toml`（或通过 **Paste** 粘贴全文），在预览区确认效果后点击 **Save & Apply**。
2. **托管自定义主题市场**：将 `themes.json` 与 `slate-amber.toml` 部署到同一公开 `https://` 源站，随后在 **Settings › Appearance › Theme Store** 中添加该 `themes.json` 的 `https://` URL 即可由 Kirika Core 安全拉取。面向生产分发时，可在条目中补充 `slate-amber.toml` 的 64 位小写十六进制 `sha256` 字段以启用 Core 完整性校验。

### 文档链接

- 文档首页：[https://docs.shirabe.de/](https://docs.shirabe.de/)
- 参考手册：[https://docs.shirabe.de/reference](https://docs.shirabe.de/reference)

---

## Deutsch

Ein direkt importierbares, reines Farbschema für Shirabe sowie ein minimaler Theme-Store-Index (`format = 1`). Alle Textpaare erfüllen WCAG 2.1 AA (`>= 4,5:1`), Akzent- und Diagrammpaare erfüllen `>= 3,0:1`.

### Dateien

| Datei | Format | Zweck |
|---|---|---|
| `slate-amber.toml` | TOML (`format = 1`) | Theme mit `[dark]`- und `[light]`-Variante und allen 21 bearbeitbaren Farb-Tokens; `status_danger` ist in Shirabe fest gesperrt (dunkel `#E5735C` / hell `#C93B2B`) |
| `themes.json` | Reines JSON (`format = 1`) | Minimaler Theme-Store-Index (ohne Kommentare), verweist auf `slate-amber.toml` und liefert eine 5-Farben-Vorschau `[window_bg, card_bg, text_primary, accent, proxy]` |

### Import & Hosting

1. **Einzelnes Theme importieren**: Öffne **Settings › Appearance**, wähle **Import → Choose File…** und lade `slate-amber.toml` (oder nutze **Paste**), prüfe die Live-Vorschau und klicke auf **Save & Apply**.
2. **Eigenen Theme Store bereitstellen**: Stelle `themes.json` und `slate-amber.toml` unter derselben öffentlichen `https://`-Basis-URL bereit und trage die URL unter **Settings › Appearance › Theme Store** ein. Für Produktiv-Releases kann zusätzlich das `sha256`-Feld (64 kleingeschriebene Hex-Zeichen) ergänzt werden, damit Kirika Core die Integrität prüft.

### Dokumentation

- Dokumentation: [https://docs.shirabe.de/](https://docs.shirabe.de/)
- Referenz: [https://docs.shirabe.de/reference](https://docs.shirabe.de/reference)
