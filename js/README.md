# Kirika JavaScript Debugging Examples / JS 调试脚本示例 / JavaScript-Beispiele

---

## English (EN)

Standalone JavaScript scripts targeting Kirika's sandboxed HTTPS debugging runtime. Every file keeps its top `// ==KirikaScript== ... // ==/KirikaScript==` manifest header intact on line 1 (with least-privilege `@grant`, `@match`, `@connect`, and typed `@arg` declarations) and includes trilingual notes at the bottom.

| File | `@type` | Grants | Highlights |
| :--- | :--- | :--- | :--- |
| `01-request-header-and-shortcircuit.js` | `http-request` | `modify-request` | Header rewrite, local JSON mock, `@connect`-checked 302 redirect, abort |
| `02-response-tape-json-filter.js` | `http-response` | `modify-response` | Zero-copy Tape JSON (`$response.json()`, `retain`, `set`) |
| `03-cron-health-check-httpclient.js` | `cron` | `http-client`, `persistent-store`, `notification` | Async `$httpClient.get`, SHA-256 alert dedup, `cookie` secret arg (`sync=no`) |
| `04-event-network-change-logger.js` | `event` | `persistent-store` | Ring buffer of lifecycle/network events encoded with Base64 + UUID |
| `05-response-text-url-and-codec.js` | `http-response` | `modify-response` | `URL`/`URLSearchParams`, `TextEncoder`/`TextDecoder`, `$crypto.sha256`, `$base64.encode` |
| `06-request-json-body-rewrite.js` | `http-request` | `modify-request` | Strip `utm_*` query params and delete JSON fields via Tape JSON |
| `07-response-html-banner-and-bytes.js` | `http-response` | `modify-response`, `modify-html-script` | Raw `$response.bodyBytes` rewrite with mandatory `@grant-reason` (Notarized/LocalDev only) |

### Key Reminders
- Keep `// ==KirikaScript==` starting on **line 1** so Kirika's manifest parser reads it cleanly.
- `$persistentStore.write(value, key)` takes **value first, key second**.
- High-risk grant `modify-html-script` requires `@grant-reason` and is blocked for untrusted third-party sources.

---

## 中文 (ZH)

面向 Kirika 沙箱化 HTTPS 调试运行时的独立 JavaScript 示例集合。每个文件的第 1 行均完整保留 `// ==KirikaScript== ... // ==/KirikaScript==` 顶层清单（声明最小权限 `@grant`、`@match`、`@connect` 与强类型 `@arg`），并在文件末尾附带中英德三语说明注释。

| 文件 | `@type` | 权限 (`@grant`) | 核心特性 |
| :--- | :--- | :--- | :--- |
| `01-request-header-and-shortcircuit.js` | `http-request` | `modify-request` | 修改请求头、本地 JSON Mock、受 `@connect` 校验的 302 重定向、直接中止 |
| `02-response-tape-json-filter.js` | `http-response` | `modify-response` | 零拷贝 Tape JSON API（`$response.json()`、`retain`、`set`） |
| `03-cron-health-check-httpclient.js` | `cron` | `http-client`, `persistent-store`, `notification` | 异步 `$httpClient.get`、SHA-256 告警去重、`cookie` 私密参数（`sync=no`） |
| `04-event-network-change-logger.js` | `event` | `persistent-store` | 使用 Base64 与 UUID 保存有界事件环形缓冲 |
| `05-response-text-url-and-codec.js` | `http-response` | `modify-response` | `URL`/`URLSearchParams`、`TextEncoder`/`TextDecoder`、`$crypto.sha256`、`$base64.encode` |
| `06-request-json-body-rewrite.js` | `http-request` | `modify-request` | 清理 `utm_*` 查询参数并经 Tape JSON 删除请求体追踪字段 |
| `07-response-html-banner-and-bytes.js` | `http-response` | `modify-response`, `modify-html-script` | `$response.bodyBytes` 原始字节改写，演示高危权限必填 `@grant-reason`（仅限公证/LocalDev） |

### 使用提示
- 必须保持 `// ==KirikaScript==` 位于文件**第 1 行**。
- `$persistentStore.write(value, key)` 参数顺序为**值在前、键在后**。
- 高危权限 `modify-html-script` 必须附带 `@grant-reason`，且第三方未公证源禁止启用。

---

## Deutsch (DE)

Eigenständige JavaScript-Beispiele für Kirikas Sandbox-HTTPS-Debugging-Laufzeit. Jede Datei behält ihren `// ==KirikaScript== ... // ==/KirikaScript==`-Manifestkopf ab Zeile 1 unverändert bei (mit minimalen `@grant`-, `@match`-, `@connect`- und typisierten `@arg`-Deklarationen) und enthält am Dateiende dreisprachige Hinweise.

| Datei | `@type` | Berechtigungen (`@grant`) | Schwerpunkte |
| :--- | :--- | :--- | :--- |
| `01-request-header-and-shortcircuit.js` | `http-request` | `modify-request` | Header-Rewrite, lokales JSON-Mock, `@connect`-geprüfte 302-Weiterleitung, Abbruch |
| `02-response-tape-json-filter.js` | `http-response` | `modify-response` | Zero-Copy-Tape-JSON (`$response.json()`, `retain`, `set`) |
| `03-cron-health-check-httpclient.js` | `cron` | `http-client`, `persistent-store`, `notification` | Asynchrones `$httpClient.get`, SHA-256-Alarm-Deduplizierung, `cookie`-Parameter (`sync=no`) |
| `04-event-network-change-logger.js` | `event` | `persistent-store` | Ringpuffer für Ereignisse mit Base64 und UUID |
| `05-response-text-url-and-codec.js` | `http-response` | `modify-response` | `URL`/`URLSearchParams`, `TextEncoder`/`TextDecoder`, `$crypto.sha256`, `$base64.encode` |
| `06-request-json-body-rewrite.js` | `http-request` | `modify-request` | Entfernen von `utm_*`-Parametern und JSON-Feldern via Tape JSON |
| `07-response-html-banner-and-bytes.js` | `http-response` | `modify-response`, `modify-html-script` | Raw-Byte-Rewrite (`$response.bodyBytes`) mit Pflichtfeld `@grant-reason` (nur beglaubigt/LocalDev) |

### Hinweise
- Der Kopf `// ==KirikaScript==` muss in **Zeile 1** stehen.
- `$persistentStore.write(value, key)` erwartet **zuerst den Wert, dann den Schlüssel**.
- `modify-html-script` erfordert `@grant-reason` und ist für nicht beglaubigte Drittanbieterquellen gesperrt.
