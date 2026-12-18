# Rule Set Source Provider Example / 规则集订阅源配置示例 / Regelset-Quellen-Beispiel

---

## English (EN)

`ruleset-provider.toml` demonstrates `[Rule.sets.<name>]` and `[DNS.sets.<name>]` subscriptions strictly matching `Profile/Sources/Rule Set Subscription/Parameters.md`.

### Allowed Schema Keys

| Key | Type | Required | Default | Notes |
| :--- | :--- | :--- | :--- | :--- |
| `url` | String | One of 3 | — | Remote HTTPS URL (`egress_http`, max 5 redirects, no plaintext downgrade); mutually exclusive with `path` / `entries`. |
| `path` | String | One of 3 | — | Local file path (forbidden inside native modules); mutually exclusive with `url` / `entries`. |
| `entries` | Array\<InlineTable\> | One of 3 | — | Inline rule entries; mutually exclusive with `url` / `path`. |
| `format` | String | For `url`/`path` | `"toml"` (inline) | One of 13 supported formats (`surge`, `surge-domain-set`, `shadowrocket`, `loon`, `quantumult-x`, `clash`, `clash-domain`, `clash-ipcidr`, `toml`, `hosts`, `clash-mrs`, `sing-box`, `sing-box-srs`). |
| `update-interval` | Integer | No | `86400` | Refresh interval in seconds (non-negative). |
| `category` | String | No | Auto L1–L4 | Explicit L1 Meta Category slug: `ads`, `trackers`, `gambling`, `security`, `adult`, `routing`, `optimize`, `compat`, `other`. |

### Official vs. Third-Party & Signing Model
- **Official catalog**: `https://rules.shirabe.de/catalog.toml` (172 groups, `toml` format, SHA-256 digests, automatic L3 Meta Category resolution from URL path).
- **Signed repositories (`SIGNED_PINNED_REPO`)**: Ed25519 minisign public keys and RFC 7469 TLS SPKI SHA-256 pins are registered **locally** via `sudo rgst module repo add` into `runtime.sqlite3` — **never** stored as inline keys inside `kirika.toml` so cloud config sync cannot silently inject trust anchors.
- **Third-party protections**: `MAX_SET_LEN = 64 MiB`, `MAX_INFLATED = 256 MiB`, Change Gate, Broad Guard (rejects public suffixes, IPv4 `< /8`, IPv6 `< /16`, `FINAL`, nested `RULE-SET`), linear-time regex (ReDoS-immune), and protected-component anti-lockout.

### CLI Management
```sh
rgst source list --kind rule-set
rgst source list --kind dns-rule-set
sudo rgst source disable rule-set third-party-trackers
sudo rgst source enable rule-set third-party-trackers
```

---

## 中文 (ZH)

`ruleset-provider.toml` 演示完全符合 `Profile/Sources/Rule Set Subscription/Parameters.md` 规范的 `[Rule.sets.<name>]` 与 `[DNS.sets.<name>]` 规则集订阅源配置。

### 规范字段一览

| 字段 | 类型 | 必填 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- | :--- |
| `url` | String | 三选一 | — | 远程 HTTPS 订阅地址（经 `egress_http` 拉取，最多 5 跳重定向、禁明文降级），与 `path`/`entries` 互斥。 |
| `path` | String | 三选一 | — | 本地规则集路径（原生模块内禁止使用），与 `url`/`entries` 互斥。 |
| `entries` | Array\<InlineTable\> | 三选一 | — | 内联条目数组，与 `url`/`path` 互斥。 |
| `format` | String | `url`/`path` 必填 | 内联默认 `"toml"` | 支持 13 种格式：`surge`、`surge-domain-set`、`shadowrocket`、`loon`、`quantumult-x`、`clash`、`clash-domain`、`clash-ipcidr`、`toml`、`hosts`、`clash-mrs`、`sing-box`、`sing-box-srs`。 |
| `update-interval` | Integer | 否 | `86400` | 自动刷新间隔（秒），非负整数。 |
| `category` | String | 否 | 四级自动解析 | L1 显式 Meta Category：`ads`/`trackers`/`gambling`/`security`/`adult`/`routing`/`optimize`/`compat`/`other`。 |

### 官方源、第三方源与签名信任说明
- **官方目录**：`https://rules.shirabe.de/catalog.toml`（172 组规则集，原生 `toml` 格式，自动触发 L3 元分类解析）。
- **签名仓库信任锚（`SIGNED_PINNED_REPO`）**：Ed25519 minisign 公钥与 RFC 7469 TLS SPKI SHA-256 钉扎仅通过 `sudo rgst module repo add` 写入本机 `runtime.sqlite3`，**不会**作为内联字段写入 `kirika.toml`，以防云同步被攻破时静默注入恶意公钥。
- **第三方安全围栏**：`64 MiB` 拉取上限、`256 MiB` 解压上限、Change Gate、Broad Guard（拦截公共后缀、IPv4 `< /8`、IPv6 `< /16`、`FINAL` 与嵌套 `RULE-SET`）、纯线性正则防 ReDoS 以及受保护组件防自锁。

---

## Deutsch (DE)

`ruleset-provider.toml` zeigt `[Rule.sets.<name>]`- und `[DNS.sets.<name>]`-Abonnements gemäß `Profile/Sources/Rule Set Subscription/Parameters.md`.

### Erlaubte Schema-Felder

| Feld | Typ | Pflicht | Standard | Hinweise |
| :--- | :--- | :--- | :--- | :--- |
| `url` | String | 1 von 3 | — | Remote-HTTPS-URL (`egress_http`, max. 5 Weiterleitungen, kein Klartext-Downgrade). |
| `path` | String | 1 von 3 | — | Lokaler Dateipfad (in nativen Modulen verboten). |
| `entries` | Array\<InlineTable\> | 1 von 3 | — | Inline-Regel-Einträge. |
| `format` | String | Bei `url`/`path` | `"toml"` (inline) | 13 Formate (`surge`, `surge-domain-set`, `shadowrocket`, `loon`, `quantumult-x`, `clash`, `clash-domain`, `clash-ipcidr`, `toml`, `hosts`, `clash-mrs`, `sing-box`, `sing-box-srs`). |
| `update-interval` | Integer | Nein | `86400` | Aktualisierungsintervall in Sekunden. |
| `category` | String | Nein | Auto L1–L4 | Explizite L1-Meta-Kategorie (`ads`, `trackers`, `gambling`, `security`, `adult`, `routing`, `optimize`, `compat`, `other`). |

### Signatur- & Sicherheitsmodell
- **Offizieller Katalog**: `https://rules.shirabe.de/catalog.toml` (172 Gruppen, `toml`-Format, automatische L3-Kategorieauflösung).
- **Signierte Repositories (`SIGNED_PINNED_REPO`)**: Ed25519-minisign-Schlüssel und RFC-7469-TLS-SPKI-Pins werden ausschließlich **lokal** per `sudo rgst module repo add` in `runtime.sqlite3` gespeichert — niemals als Inline-Felder in `kirika.toml`.
- **Schutzmechanismen**: `64 MiB`-Limit, `256 MiB`-Entpacklimit, Change Gate, Broad Guard, lineare Regex-Automaten (ReDoS-sicher) und Anti-Lockout für geschützte Komponenten.
