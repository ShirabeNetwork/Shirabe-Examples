# Icon Pack Examples / 图标包示例 / Icon-Pack-Beispiele

> Languages: [English](#english) · [中文](#中文) · [Deutsch](#deutsch)

---

## English

Minimal dual-style icon pack that passes Shirabe's `shirabe_icon_library` validator out of the box.

```text
icon-pack/
├── manifest.json          # Standard schema_version = 1 manifest (pure JSON)
└── icons/
    ├── globe-color.svg    # Clean vector SVG (no <mask>, scripts, or external refs)
    └── globe-mono.png     # 40×40 transparent 8-bit RGBA PNG (monochrome wireframe globe)
```

### Validation Rules Illustrated

- `manifest.json` declares `schema_version = 1`, avoids reserved `pack_id` values (`shirabe-core-embedded`, `shirabe-custom-icons`), and uses clean relative POSIX paths without `..` or backslashes.
- `icons/globe-color.svg` stays well below the `512 KiB` cap and contains no NUL bytes, `<script>`, `<foreignObject>`, `<!ENTITY>`, `on*=` handlers, `<mask>` elements, or external `href`/`url()` references.
- `icons/globe-mono.png` is a valid `40×40 px` 8-bit RGBA PNG with transparency. It works both as a pack's `mono_png` asset and as a standalone **Custom Icon** upload (automatically downsampled in linear-light premultiplied Lanczos3 into `16 / 24 / 40 px` tiers).

### Import

1. **Pack import (ZIP)**: Zip the contents of `icon-pack/` (keeping `manifest.json` at the archive root) and select **Settings › Appearance › Icon Packs › Import ZIP…**.
2. **Single custom icon**: Open the icon picker or policy group editor, click **Add Custom Icon**, pick `icons/globe-mono.png`, verify the three generated sizes, and save.

### Documentation

- Documentation: [https://docs.shirabe.de/](https://docs.shirabe.de/)
- Reference: [https://docs.shirabe.de/reference](https://docs.shirabe.de/reference)

---

## 中文

本目录提供一套最小且完整通过 Shirabe `shirabe_icon_library` 校验器的双风格图标包示例。

```text
icon-pack/
├── manifest.json          # schema_version = 1 标准清单（纯 JSON，无注释）
└── icons/
    ├── globe-color.svg    # 纯净彩色矢量 SVG（无 <mask>、无外部引用、无脚本）
    └── globe-mono.png     # 40×40 透明背景 8-bit RGBA 有效 PNG（单色线框地球）
```

### 校验要点

- `manifest.json` 声明 `schema_version = 1`，`pack_id` 避开保留值（`shirabe-core-embedded`、`shirabe-custom-icons`），全部资源路径均为不含 `..` 与反斜杠的相对 POSIX 路径。
- `icons/globe-color.svg` 体积远低于 `512 KiB` 上限，无 NUL 字节、无 `<script>` / `<foreignObject>` / `<!ENTITY>` / `on*=` / `<mask>` 及外部 `href` / `url()` 引用。
- `icons/globe-mono.png` 为有效的 `40×40 px` 透明背景 8-bit RGBA PNG，既可作为图标包的 `mono_png`，也可直接作为自定义单图标导入（导入时自动以线性光预乘 Lanczos3 生成 `16 / 24 / 40 px` 三档资产）。

### 导入方式

1. **图标包 ZIP 导入**：将本目录内容打包为 `.zip`（保证 `manifest.json` 位于压缩包根目录），在 **Settings › Appearance › Icon Packs** 中点击 **Import ZIP…** 导入。
2. **单图标自定义导入**：在策略组或图标选择器中点击 **Add Custom Icon**，直接选择 `icons/globe-mono.png`，预览三档清晰度后确认保存。

### 文档链接

- 文档首页：[https://docs.shirabe.de/](https://docs.shirabe.de/)
- 参考手册：[https://docs.shirabe.de/reference](https://docs.shirabe.de/reference)

---

## Deutsch

Minimales Dual-Style-Icon-Pack, das Shirabes `shirabe_icon_library`-Prüfung direkt besteht.

```text
icon-pack/
├── manifest.json          # Standard-Manifest mit schema_version = 1 (reines JSON)
└── icons/
    ├── globe-color.svg    # Sauberes Vektor-SVG (ohne <mask>, Skripte oder externe Referenzen)
    └── globe-mono.png     # Transparentes 40×40 8-bit RGBA PNG (monochrome Weltkugel)
```

### Validierungshinweise

- `manifest.json` setzt `schema_version = 1`, vermeidet reservierte `pack_id`-Werte (`shirabe-core-embedded`, `shirabe-custom-icons`) und nutzt relative POSIX-Pfade ohne `..` oder Backslashes.
- `icons/globe-color.svg` liegt weit unter dem Limit von `512 KiB` und enthält keine NUL-Bytes, `<script>`, `<foreignObject>`, `<!ENTITY>`, `on*=`-Handler, `<mask>`-Elemente oder externen `href`/`url()`-Verweise.
- `icons/globe-mono.png` ist ein gültiges transparentes `40×40 px` 8-bit RGBA PNG und funktioniert sowohl als `mono_png` im Icon-Pack als auch als einzelnes **Custom Icon** (beim Import automatisch in `16 / 24 / 40 px` skaliert).

### Import

1. **ZIP-Import**: Packe den Inhalt von `icon-pack/` als `.zip` (mit `manifest.json` im Archiv-Wurzelverzeichnis) und wähle **Settings › Appearance › Icon Packs › Import ZIP…**.
2. **Einzelnes benutzerdefiniertes Icon**: Öffne den Icon-Picker oder die Richtliniengruppe, klicke auf **Add Custom Icon**, wähle `icons/globe-mono.png`, prüfe alle drei Größen und speichere.

### Dokumentation

- Dokumentation: [https://docs.shirabe.de/](https://docs.shirabe.de/)
- Referenz: [https://docs.shirabe.de/reference](https://docs.shirabe.de/reference)
