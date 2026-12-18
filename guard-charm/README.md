# Guard Charm Examples / Guard Charm 清单与判定示例 / Guard-Charm-Beispiele

---

## English (EN)

Schema-verified Guard Charm manifests and verdict output samples matching Kirika Core's L0 contract crate `crates/charm/charm_contract` (`src/manifest.rs`, `src/event.rs`, `src/verdict.rs`, `src/alert.rs`).

> **Status note**: The `K-CHARM0` contract layer is merged; `R-CHARM1` (`rgst charm ...` CLI) and `K-CHARM1` (runner integration) are still in progress, so these files are verified against `charm_contract` unit tests.

### Files

| File | Form | Description |
| :--- | :--- | :--- |
| `beacon-watch.charm.js` | JavaScript Charm (`kind = "traffic"`) | Complete `// ==KirikaCharm==` top manifest, narrowing `@prefilter` rules (`target:unfamiliar`, `sender:lolbin`), typed `@arg`, `$event.kind` dispatch (`connection` / `decision`), `$persistentStore` counting, and standard `alert`/`pass` verdict output. |
| `npm-install-guard.charm.toml` | WASM Charm manifest TOML (`kind = "guard"`) | Embedded into the WASM module's **`kirika-charm`** custom section at build time. Subscribes to `package_request` and `package_scan` for `ecosystems = ["npm"]`, declaring package metadata, SHA-256 artifact digest, and script inputs. **Never** use `kirika-manifest` (reserved for MITM plugins; Core rejects it with `charm.manifest.mitm_section`). |
| `verdict-examples.json` | Pure JSON `RawVerdict` samples | Four valid verdict objects (no comments inside JSON): minimal `pass`, third-party `traffic` alert, `guard` package scan alert (with positive integer `"line": 12` on `scripts[0]`), and `block` (effective **only** for official `Notarized` Charms; third-party `block` is automatically downgraded to `Alert` with severity capped at `warning` and logged as `charm.block_downgraded`). |

### Contract Verification Points
1. **Identifiers**: `name` matches `^[a-z0-9][a-z0-9._-]{0,63}$`; `version = "1.0.0"`.
2. **Subscriptions**: `traffic` subscribes to `connection`; `guard` subscribes to `package_request`/`package_scan`; `decision` is omitted from `subscribe`.
3. **Prefilters**: Required (`prefilter.narrows()`) for third-party `traffic` Charms; forbidden for `guard` Charms.
4. **Typed args**: Bounded integers with required `sync=` (`int(1..100) ... sync=no`, `int(4..8) ... sync=no`).
5. **Evidence references**: Contain only `ref` (plus optional positive integer `line` for script-text references such as `scripts[0]`), never raw `value`.
6. **Privilege ceiling**: Only official `Notarized` Charms can enforce `block`; third-party `block` verdicts are downgraded to `alert` (`warning`).

---

## 中文 (ZH)

本目录提供与 Kirika Core L0 契约 crate `crates/charm/charm_contract`（`src/manifest.rs`、`src/event.rs`、`src/verdict.rs`、`src/alert.rs`）逐字段核验一致的 Guard Charm 示例。

> **进度说明**：当前 `K-CHARM0` 契约层已合入，`R-CHARM1`（`rgst charm ...` CLI）与 `K-CHARM1`（新运行器接入）尚在开发中，因此本目录示例以 `charm_contract` 单元测试为准。

### 文件说明

| 文件 | 适用形态 | 详细说明 |
| :--- | :--- | :--- |
| `beacon-watch.charm.js` | JavaScript Charm（`kind = "traffic"`） | 包含完整 `// ==KirikaCharm==` 顶部清单、收窄 `prefilter`（`target:unfamiliar`、`sender:lolbin`）、强类型 `@arg`、`$event.kind` 分派（`connection` / `decision`）、`$persistentStore` 计数与标准判定输出。 |
| `npm-install-guard.charm.toml` | WASM Charm 清单 TOML（`kind = "guard"`） | 供构建期写入 WASM **`kirika-charm`** 自定义段的 TOML 清单。订阅 `npm` 生态的 `package_request` 与 `package_scan`，声明包元数据、制品摘要与脚本内容输入。**切勿混淆段名**：`kirika-manifest` 为 MITM 调试插件专用，出现在 Charm 中会被 Core 以 `charm.manifest.mitm_section` 拒绝。 |
| `verdict-examples.json` | 纯 JSON `RawVerdict` 样例 | 收录 4 种合法判定对象（JSON 内无注释）：极简 `pass`、第三方 `traffic` 告警、`guard` 安装脚本告警（含正整数 `"line": 12` 证据引用），以及仅官方 `Notarized` 可生效的 `block`（第三方返回会被 Core 降级为 `Alert` / `warning` 并记 `charm.block_downgraded`）。 |

### 核验要点
1. **名称与版本**：`name` 符合 `^[a-z0-9][a-z0-9._-]{0,63}$`，`version = "1.0.0"`。
2. **订阅事件**：`traffic` 订阅 `connection`；`guard` 订阅 `package_request` 与 `package_scan`；`decision` 均不写入 `subscribe`。
3. **预过滤器**：第三方 `traffic` 必须通过 `prefilter.narrows()`；`guard` 禁止声明 `prefilter`。
4. **参数语法**：整数上下界与必填 `sync=` 均符合 `script_guard::arg_schema`。
5. **证据引用**：仅含 `ref`（及脚本行的正整数 `line`），不含 `value`。
6. **权限天花板**：`category` 均在清单声明的固定枚举内；第三方无法强制执行 `block`。

---

## Deutsch (DE)

Schema-geprüfte Guard-Charm-Manifeste und Verdict-Beispiele passend zum Kirika-Core-L0-Contract-Crate `crates/charm/charm_contract` (`src/manifest.rs`, `src/event.rs`, `src/verdict.rs`, `src/alert.rs`).

> **Statushinweis**: Die Vertragsschicht `K-CHARM0` ist zusammengeführt; `R-CHARM1` (`rgst charm ...`) und `K-CHARM1` (Runner-Integration) sind noch in Entwicklung.

### Dateien

| Datei | Typ | Beschreibung |
| :--- | :--- | :--- |
| `beacon-watch.charm.js` | JavaScript-Charm (`kind = "traffic"`) | Vollständiger `// ==KirikaCharm==`-Kopf, einschränkende `@prefilter` (`target:unfamiliar`, `sender:lolbin`), typisiertes `@arg`, `$event.kind`-Dispatch (`connection` / `decision`), `$persistentStore`-Zähler und Standard-Verdict. |
| `npm-install-guard.charm.toml` | WASM-Charm-Manifest (`kind = "guard"`) | Wird beim Build in die Custom Section **`kirika-charm`** eingebettet. Abonniert `package_request` und `package_scan` für `ecosystems = ["npm"]`. **Niemals** `kirika-manifest` verwenden (reserviert für MITM-Plugins; führt zu `charm.manifest.mitm_section`). |
| `verdict-examples.json` | Reines JSON (`RawVerdict`) | Vier gültige Verdict-Objekte ohne Kommentare: minimales `pass`, Drittanbieter-`traffic`-Alarm, `guard`-Paketscan-Alarm (mit positivem `"line": 12` auf `scripts[0]`) sowie `block` (nur für offiziell `Notarized`-Charms wirksam; Drittanbieter-`block` wird automatisch auf `alert` / `warning` herabgestuft). |

### Prüfpunkte
1. **Bezeichner**: `name` entspricht `^[a-z0-9][a-z0-9._-]{0,63}$`, `version = "1.0.0"`.
2. **Abonnements**: `traffic` abonniert `connection`; `guard` abonniert `package_request` und `package_scan`; `decision` steht nicht in `subscribe`.
3. **Prefilter**: Für Drittanbieter-`traffic` Pflicht (`prefilter.narrows()`); für `guard` verboten.
4. **Argumente**: Begrenzte Ganzzahlen mit Pflichtangabe `sync=`.
5. **Beweisreferenzen**: Nur `ref` (plus optional positives `line` bei Skripttexten wie `scripts[0]`), niemals `value`.
6. **Rechteobergrenze**: Nur offizielle `Notarized`-Charms dürfen `block` erzwingen.
