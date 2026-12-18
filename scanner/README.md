# Supply-Chain Guard Custom Scanner Examples / 声明式扫描器规则示例 / Beispiele für deklarative Scanner-Regeln

> Languages: [English](#english) · [中文](#中文) · [Deutsch](#deutsch)

---

## English

Four verified, pure-JSON declarative custom package-manager scanner rules covering every supported input format (`metadata`, `toml`, `json`, `lines`) and both evaluation modes (`per_file`, `batch`). All JSON files contain zero comments so they pass standard JSON parsers and Kirika Core validation directly.

### Files

| File | Source | `ecosystem` | `format` | `mode` | Typical Local Input |
|---|---|---|---|---|---|
| `uv-tools.json` | `uv` tool packages | `pypi` | `metadata` | `per_file` | `.dist-info/METADATA` under each tool directory (repeatable `--input`) |
| `cargo-installed-binaries.json` | `cargo install` binaries | `cargo` | `toml` | `batch` | `$HOME/.cargo/.crates.toml` |
| `vscode-extensions.json` | VS Code extension index | `vscode` | `json` | `batch` | `$HOME/.vscode/extensions/extensions.json` |
| `requirements-lines.json` | Pinned Python requirements | `pypi` | `lines` | `per_file` | `requirements.txt` / `requirements-prod.txt` (`pkg==ver` lines only) |

Keep `lines` expressions linear and concise to stay well within Core's `100 ms` static complexity budget (`jq_complexity_exceeded`).

### CLI Validation, Preview & Scan

These read-only commands execute zero subprocesses, write no ledger state, and do not require an OS password:

```sh
# 1. Validate each rule JSON and restricted jq expression
/Applications/Shirabe.app/Contents/Helpers/rgst --json guard scanner validate uv-tools.json
/Applications/Shirabe.app/Contents/Helpers/rgst --json guard scanner validate cargo-installed-binaries.json
/Applications/Shirabe.app/Contents/Helpers/rgst --json guard scanner validate vscode-extensions.json
/Applications/Shirabe.app/Contents/Helpers/rgst --json guard scanner validate requirements-lines.json

# 2. Read-only extraction preview against an explicit local file (no threat-intel lookup)
/Applications/Shirabe.app/Contents/Helpers/rgst guard scanner preview cargo-installed-binaries.json \
  --input "$HOME/.cargo/.crates.toml"

/Applications/Shirabe.app/Contents/Helpers/rgst guard scanner preview vscode-extensions.json \
  --input "$HOME/.vscode/extensions/extensions.json"

# 3. Extract and check against local Sterngazer intel (uncovered ecosystems report `unknown`)
/Applications/Shirabe.app/Contents/Helpers/rgst guard scanner scan cargo-installed-binaries.json \
  --input "$HOME/.cargo/.crates.toml" \
  --json
```

If `rgst` is already on your `PATH`, you can invoke `rgst` directly.

### Desktop Import

1. Open **Settings › Supply-Chain Guard** in Shirabe and click to add a custom scanner.
2. In **1 · Configure**, import any `.json` file from this directory and confirm validation succeeds.
3. In **2 · Preview**, select the matching local metadata file and inspect the extracted `{name, version, path}` rows.
4. In **3 · Scan**, review risk verdicts against local Sterngazer threat intelligence. Ecosystems not yet covered by a shard (such as `vscode`) are honestly marked `unknown` rather than safe.

### Documentation

- Documentation: [https://docs.shirabe.de/](https://docs.shirabe.de/)
- Reference: [https://docs.shirabe.de/reference](https://docs.shirabe.de/reference)

---

## 中文

本目录收录 4 份经验证的纯 JSON 声明式自定义包管理器扫描规则，完整覆盖全部四种解析格式（`metadata` / `toml` / `json` / `lines`）与两种求值模式（`per_file` / `batch`）。所有 `.json` 文件均为严格合法的纯 JSON（不含任何注释），可直接通过标准解析器与 Kirika Core 校验。

### 文件清单

| 文件 | 适用来源 | `ecosystem` | `format` | `mode` | 典型本地输入文件 |
|---|---|---|---|---|---|
| `uv-tools.json` | `uv` 工具包 | `pypi` | `metadata` | `per_file` | 各工具目录下的 `.dist-info/METADATA`（可重复传 `--input`） |
| `cargo-installed-binaries.json` | `cargo install` 已装二进制 | `cargo` | `toml` | `batch` | `$HOME/.cargo/.crates.toml` |
| `vscode-extensions.json` | VS Code 扩展索引 | `vscode` | `json` | `batch` | `$HOME/.vscode/extensions/extensions.json` |
| `requirements-lines.json` | Python 锁定依赖文本 | `pypi` | `lines` | `per_file` | 项目中的 `requirements.txt` / `requirements-prod.txt`（仅提取 `pkg==ver` 行） |

建议保持 `lines` 规则表达式简洁线性，避免触发 Core 的 `100 ms` 静态复杂度预算（`jq_complexity_exceeded`）。

### 命令行校验、预览与扫描

以下命令均为只读操作，不会执行外部命令、不会写入台账，也无需 OS 密码：

```sh
# 1. 逐一校验规则 JSON 与内置受限 jq 表达式
/Applications/Shirabe.app/Contents/Helpers/rgst --json guard scanner validate uv-tools.json
/Applications/Shirabe.app/Contents/Helpers/rgst --json guard scanner validate cargo-installed-binaries.json
/Applications/Shirabe.app/Contents/Helpers/rgst --json guard scanner validate vscode-extensions.json
/Applications/Shirabe.app/Contents/Helpers/rgst --json guard scanner validate requirements-lines.json

# 2. 对显式本地文件做只读提取预览（不查询威胁情报）
/Applications/Shirabe.app/Contents/Helpers/rgst guard scanner preview cargo-installed-binaries.json \
  --input "$HOME/.cargo/.crates.toml"

/Applications/Shirabe.app/Contents/Helpers/rgst guard scanner preview vscode-extensions.json \
  --input "$HOME/.vscode/extensions/extensions.json"

# 3. 提取并核对本机 Sterngazer 情报（若未加载情报或生态未覆盖，risk 一律标注 unknown）
/Applications/Shirabe.app/Contents/Helpers/rgst guard scanner scan cargo-installed-binaries.json \
  --input "$HOME/.cargo/.crates.toml" \
  --json
```

若 `rgst` 已加入系统 `PATH`，可省略完整路径直接调用。

### 桌面端导入步骤

1. 打开 Shirabe **Settings › Supply-Chain Guard**，点击添加自定义扫描器。
2. 在 **1 · Configure** 中导入本目录任意 `.json` 文件，确认校验通过（`"valid": true`）。
3. 切换至 **2 · Preview**，手动选择对应的本地元数据文件核对提取出的 `{name, version, path}` 行。
4. 切换至 **3 · Scan**，对照本机 Sterngazer 情报查看风险结论（如 `vscode` 等尚未被情报分片覆盖的生态会明确标注为未验证 / `unknown`，不会误报安全）。

### 文档链接

- 文档首页：[https://docs.shirabe.de/](https://docs.shirabe.de/)
- 参考手册：[https://docs.shirabe.de/reference](https://docs.shirabe.de/reference)

---

## Deutsch

Vier geprüfte, rein JSON-konforme deklarative Scanner-Regeln für benutzerdefinierte Paketmanager. Sie decken alle vier Eingabeformate (`metadata`, `toml`, `json`, `lines`) sowie beide Auswertungsmodi (`per_file`, `batch`) ab. Sämtliche JSON-Dateien enthalten keine Kommentare und lassen sich direkt mit Standard-Parsern und Kirika Core validieren.

### Dateien

| Datei | Quelle | `ecosystem` | `format` | `mode` | Typische lokale Eingabedatei |
|---|---|---|---|---|---|
| `uv-tools.json` | `uv`-Tool-Pakete | `pypi` | `metadata` | `per_file` | `.dist-info/METADATA` je Tool-Verzeichnis (mehrfaches `--input`) |
| `cargo-installed-binaries.json` | `cargo install`-Binaries | `cargo` | `toml` | `batch` | `$HOME/.cargo/.crates.toml` |
| `vscode-extensions.json` | VS-Code-Erweiterungsindex | `vscode` | `json` | `batch` | `$HOME/.vscode/extensions/extensions.json` |
| `requirements-lines.json` | Fixierte Python-Abhängigkeiten | `pypi` | `lines` | `per_file` | `requirements.txt` / `requirements-prod.txt` (nur `pkg==ver`-Zeilen) |

Halte `lines`-Ausdrücke kompakt und linear, um das statische Core-Komplexitätsbudget von `100 ms` (`jq_complexity_exceeded`) nicht zu überschreiten.

### CLI-Prüfung, Vorschau & Scan

Alle folgenden Befehle arbeiten rein lesend, führen keine Unterprozesse aus, ändern keinen Ledger-Zustand und erfordern kein Betriebssystempasswort:

```sh
# 1. Regel-JSON und eingeschränkten jq-Ausdruck einzeln validieren
/Applications/Shirabe.app/Contents/Helpers/rgst --json guard scanner validate uv-tools.json
/Applications/Shirabe.app/Contents/Helpers/rgst --json guard scanner validate cargo-installed-binaries.json
/Applications/Shirabe.app/Contents/Helpers/rgst --json guard scanner validate vscode-extensions.json
/Applications/Shirabe.app/Contents/Helpers/rgst --json guard scanner validate requirements-lines.json

# 2. Schreibgeschützte Extraktionsvorschau für eine explizite lokale Datei (ohne Intel-Abfrage)
/Applications/Shirabe.app/Contents/Helpers/rgst guard scanner preview cargo-installed-binaries.json \
  --input "$HOME/.cargo/.crates.toml"

/Applications/Shirabe.app/Contents/Helpers/rgst guard scanner preview vscode-extensions.json \
  --input "$HOME/.vscode/extensions/extensions.json"

# 3. Extrahieren und gegen lokale Sterngazer-Intel prüfen (nicht abgedeckte Ökosysteme: `unknown`)
/Applications/Shirabe.app/Contents/Helpers/rgst guard scanner scan cargo-installed-binaries.json \
  --input "$HOME/.cargo/.crates.toml" \
  --json
```

Befindet sich `rgst` im `PATH`, kann der vollständige Pfad weggelassen werden.

### Import in der Desktop-App

1. Öffne in Shirabe **Settings › Supply-Chain Guard** und lege einen benutzerdefinierten Scanner an.
2. Importiere unter **1 · Configure** eine beliebige `.json`-Datei aus diesem Ordner und prüfe, ob die Validierung erfolgreich ist.
3. Wähle unter **2 · Preview** die passende lokale Metadatendatei und kontrolliere die extrahierten `{name, version, path}`-Zeilen.
4. Prüfe unter **3 · Scan** die Risikoeinstufung gegen die lokale Sterngazer-Intel. Noch nicht abgedeckte Ökosysteme (z. B. `vscode`) werden ehrlich als `unknown` markiert.

### Dokumentation

- Dokumentation: [https://docs.shirabe.de/](https://docs.shirabe.de/)
- Referenz: [https://docs.shirabe.de/reference](https://docs.shirabe.de/reference)
