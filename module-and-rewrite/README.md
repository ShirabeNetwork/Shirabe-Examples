# Module & Declarative Rewrite Examples / 模块与声明式改写示例 / Modul- & Rewrite-Beispiele

---

## English (EN)

Two examples verified against Kirika Core (`module_manifest::decode` and `http_rewrite::parse`):

| File | Format & Purpose | Verification Basis |
| :--- | :--- | :--- |
| `module.toml` | Native Kirika module manifest (`schema = 1`, valid TOML) with `[module]` (including localized labels), `[slots]` policy slot, inline `[[rewrites]]`, and `[[rules]]` referencing `slot:telemetry`. | `crates/module/module_manifest/src/manifest.rs` |
| `rewrite.toml` | Standalone declarative HTTP rewrite rules covering `strip-tracking`, `reject`, `redirect`, `reroute`, `mock`, `header-request`, `header-response`, and `body-jq-response`. | `crates/mitm/http_rewrite/src/syntax.rs` |

### Important Format Note
- **`rewrite.toml` is line-based `http_rewrite` syntax, NOT standard TOML.** Do **not** add `[[Rewrite]]` table headers to it, and expect standard TOML parsers (`tomllib`) to reject it. To bundle rewrites with metadata, rules, or scripts, put them inside lowercase `[[rewrites]]` in `module.toml`.

### How to Import
1. **Module (`module.toml`)**: Open **`Scripts › Modules`** → Import → **`From File`** (or zip with `module.toml` at archive root), review capabilities and the `telemetry` slot default (`REJECT`), and confirm with OS password.
2. **Rewrites (`rewrite.toml`)**: Open **`Scripts › Rewrite Rules`** → Import → **`From File`** (or **`Paste`**), choose **Append** or **Replace**, and commit. Kirika Core validates every line with `http_rewrite::parse`.

---

## 中文 (ZH)

本目录包含两组经 Kirika Core 源码（`module_manifest::decode` 与 `http_rewrite::parse`）逐字段核验的示例文件：

| 文件 | 格式与用途 | 核验依据 |
| :--- | :--- | :--- |
| `module.toml` | 原生 Kirika 模块清单（`schema = 1`，标准 TOML），演示 `[module]` 多语元数据、`[slots]` 策略槽、`[[rewrites]]` 内联规则与 `[[rules]]` 槽位引用。 | `crates/module/module_manifest/src/manifest.rs` |
| `rewrite.toml` | 独立声明式 HTTP 改写规则集合，覆盖 `strip-tracking`、`reject`、`redirect`、`reroute`、`mock`、`header-*` 与 `body-jq-response` 全部常用动词。 | `crates/mitm/http_rewrite/src/syntax.rs` |

### 重要格式说明
- **`rewrite.toml` 采用逐行解析的 `http_rewrite` 语法，不是标准 TOML**（标准 `tomllib` 无法解析它属预期行为）。**切勿在文件顶部添加 `[[Rewrite]]` 表头**；如需与模块元数据、规则或脚本打包，请使用 `module.toml` 中的小写 `[[rewrites]]` 数组表。

### 导入方式
1. **原生模块（`module.toml`）**：进入 **`Scripts › Modules`** → 导入 → **`From File`**（或打包为根目录含 `module.toml` 的 `.zip`），审查能力与 `telemetry` 策略槽默认值（`REJECT`），输入操作系统密码确认安装。
2. **独立改写规则（`rewrite.toml`）**：进入 **`Scripts › Rewrite Rules`** → 导入 → **`From File`**（或 **`Paste`**），选择「追加」或「替换」模式提交。

---

## Deutsch (DE)

Zwei gegen Kirika Core (`module_manifest::decode` und `http_rewrite::parse`) geprüfte Beispiele:

| Datei | Format & Zweck | Grundlage |
| :--- | :--- | :--- |
| `module.toml` | Natives Kirika-Modulmanifest (`schema = 1`, gültiges TOML) mit `[module]`, `[slots]`-Policy-Slot, eingebettetem `[[rewrites]]` und `[[rules]]` mit Referenz auf `slot:telemetry`. | `crates/module/module_manifest/src/manifest.rs` |
| `rewrite.toml` | Eigenständige deklarative HTTP-Rewrite-Regeln (`strip-tracking`, `reject`, `redirect`, `reroute`, `mock`, `header-*`, `body-jq-response`). | `crates/mitm/http_rewrite/src/syntax.rs` |

### Wichtiger Format-Hinweis
- **`rewrite.toml` nutzt zeilenbasierte `http_rewrite`-Syntax und ist KEIN Standard-TOML** (daher lehnt `tomllib` die Datei absichtlich ab). Fügen Sie **keinen** `[[Rewrite]]`-Tabellenkopf hinzu; verwenden Sie für gebündelte Pakete `[[rewrites]]` in `module.toml`.

### Import
1. **Modul (`module.toml`)**: **`Scripts › Modules`** → Import → **`From File`**, Rechte und Standardwert von `telemetry` (`REJECT`) prüfen und mit OS-Passwort bestätigen.
2. **Rewrites (`rewrite.toml`)**: **`Scripts › Rewrite Rules`** → Import → **`From File`** (oder **`Paste`**), **Append** oder **Replace** wählen und übernehmen.
