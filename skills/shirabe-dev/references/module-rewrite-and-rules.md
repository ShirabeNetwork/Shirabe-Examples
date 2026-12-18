# Native Module, Declarative Rewrite, Ruleset & Node Subscription Reference

Authoritative reference for `module.toml` (`schema = 1`), `http_rewrite`, `.list` rulesets, `[Rule.sets.*]` / `[DNS.sets.*]` ruleset sources, `[Subscription.*]` node subscriptions, and native `[Proxy.*]` definitions.

> **Unsupported formats**: Surge `.sgmodule`, Loon `.plugin`, and Stash `.stoverride` are rejected everywhere. Only native `module.toml`/`.zip` and line-oriented `http_rewrite` rules are supported.

---

## Part 1 — Native Modules (`module.toml`, `schema = 1`)

Overlay composition: installed content-addressed bundles live under `<config>/modules/<id>/<bundle12>/` and never edit user `mitm.toml`, `rewrites.conf`, scripts, or `[Rule]`. Strict **fail-closed** unknown-key rejection (`MODULE_UNKNOWN_KEY` with `line:col`).

```toml
schema = 1

[module]
id = "example.privacy.tracking-hygiene"     # ^[a-z0-9][a-z0-9._-]{0,63}$
name = "Privacy Tracking Hygiene"           # 1..=80 Unicode scalars
version = "1.0.0"                           # dotted non-negative ints, <= 4 segments
author = "Author Name"                      # 1..=80 Unicode scalars
description = "Concise summary (<= 500)"    # 0..=500 scalars (\n, \t allowed)
homepage = "https://example.org"            # optional, https:// only, <= 2,048 B
min-core = "0.1.0"                          # optional (MODULE_MIN_CORE if higher)
update-url = "https://example.org/mod.toml" # optional, https:// only, <= 2,048 B
name-l10n = { zh = "隐私追踪参数净化" }      # <= 32 BCP-47 tags
description-l10n = { zh = "移除追踪参数" }   # <= 32 BCP-47 tags

[mitm]
hostnames = ["api.example.org", "*.cdn.example.org"]

[slots]
specs = [
  'telemetry policy default=REJECT label="Telemetry" label:zh="遥测策略" sync=yes'
]

[[scripts]]
id = "clean-feed"                           # must match script @name exactly
source = "scripts/clean-feed.js"            # mutually exclusive with code
runtime = "js"                              # "js" | "wasm"
sha256 = "<64-hex>"                         # required for https:// members in signed modules
enabled = true
[scripts.args]
prefill = { region = "eu" }                 # forbids cookie secret args
lock = ["region"]

[[rewrites]]
id = "strip-campaign-query"
text = '''
strip-tracking *://*/*?* id=campaign-parameters
'''

[[rules]]
id = "telemetry-hosts"
rules = [
  { domain = "metrics.example.org", policy = "slot:telemetry", category = "trackers" }
]
# [rules.sets.blocklist] — https:// url only (no local path)
```

### Section Limits & Constraints

- **`[mitm].hostnames`**: `<= 256`/module (`<= 1,024` union with user scope). `*` and public-suffix wildcards (`*.com`, `*.co.uk`, `*.github.io`) fail with `MODULE_MITM_OVERBROAD`.
- **`[slots].specs`**: v1 allows `policy` type only (`<= 16` items). Slots without `default=` must be bound during `ReviewInstall`.
- **`[[scripts]]`**: `<= 32` items. `source` (relative path inside `.zip`/same-origin HTTPS only; single-file/paste rejects relative paths with `MODULE_MEMBER_UNRESOLVABLE`) or inline `code` (`<= 1 MiB`). `args.prefill` (`<= 64`) and `args.lock` forbid `cookie` secret fields.
- **`[[rewrites]]`**: `<= 8` blocks, `<= 1 MiB`/member, `<= 2,000` parsed rules/module. `source` or inline `text` (mutually exclusive).
- **`[[rules]]`**: `<= 8` blocks, `<= 5,000` rule lines/module. `policy` restricted to `slot:<name>` or built-ins (`DIRECT` / `REJECT` / `REJECT-*`). **Forbids `final = true`** (`MODULE_RULE_FINAL`). `[rules.sets.*]` (`<= 16`/module) allows `https://` `url` only — local `path` fails with `MODULE_RULE_SET_PATH`.
- **Bundle caps**: single source/remote object `<= 2 MiB`; expanded bundle `<= 4 MiB`; remote fetches `<= 32` (15 s/object); `.zip <= 64` entries, path `<= 255 B`, depth `<= 4`, ratio `<= 64:1`; `<= 64` installed modules total.

---

## Part 2 — Declarative HTTP Rewrites (`http_rewrite`)

Parsed **line-by-line** by `http_rewrite::parse` (`<= 1 MiB`). `#` starts comments; GUI single-line disable prefixes `# @disabled `.

> **No `[[Rewrite]]` header!** Standalone rewrite files (`.toml`/`.txt` / `rewrites.conf`) must contain bare verb lines only — writing a `[[Rewrite]]` TOML table header fails as an unknown verb. Inside `module.toml`, wrap lines in `[[rewrites]]` `text = '''...'''`.

### 2.1 Zero-Regex URL Match Pattern

`<scheme>://<host>/<path-and-query>` — no port, no `#fragment`, path **required** (write `https://a.com/*`, not `https://a.com`).

- `scheme`: `*` (`http` or `https`), `http`, `https`.
- `host`: `*`, `example.com` (exact), `*.example.com` (subdomains only), `*example.com` (apex + subdomains).
- `path`: starts with `/`, matched against `path + query`. Each `*` captures left-to-right as `$1`, `$2`… (`$0` = full URL, `$$` = literal `$`).

### 2.2 All Supported Verbs & Options

| Family | Syntax | Key Rules |
|---|---|---|
| `redirect` | `redirect <pattern> <location> [301\|302\|303\|307\|308]` | Default `302`; expands `$1`/`${1}`; never hits upstream |
| `reroute` | `reroute <pattern> <target-url>` | Transparent upstream rewrite; syncs `Host`/`:authority`; same scheme required |
| `strip-tracking` | `strip-tracking <pattern>` | Strips marketing query params on eligible GETs; preserves signed/transaction URLs |
| `reject` | `reject <pattern> [kind]` | Omitted = empty `404`; `200..299`/`400..599`; `gif` (1×1 transparent 200); `json-object` (`{}`); `json-array` (`[]`); `drop` (abort) |
| `mock` | `mock <pattern> [status=200..599] [content-type=...] [header="K: V"...] [data=...\|data-base64=...]` | `data-file=` is **forbidden** in control plane and modules |
| `header-request` / `header-response` | `header-{request\|response} <pattern> <add\|set\|replace\|delete\|replace-regex> <name> [...]` | Forbids pseudo-headers (`:*`), `content-length`, `transfer-encoding`; `replace-regex` uses linear `regex-automata` |
| `body-request` / `body-response` | `body-{request\|response} <pattern> <regex> <replacement> [max-size=1m]` | Decompressed `max-size`: default `1m`, max `64m`; output cap `max(max-size * 4, 64 KiB)` |
| `body-jq-request` / `body-jq-response` | `body-jq-{request\|response} <pattern> '<filter>' [max-size=1m]` | JSON only; halting `jaq` subset, default `500 ms` CPU budget |
| `id=<name>` | Appended to any verb | `[A-Za-z0-9._:/-]`, `<= 128` chars (default `source:line`) |

---

## Part 3 — Rulesets (`.list`) & Ruleset Source Subscriptions

`[Rule.sets.<name>]` and `[DNS.sets.<name>]` share the `RuleSetDef` schema with separate namespaces (`config/rule-set/<name>`, `config/dns-rule-set/<name>`).

### 3.1 `[Rule.sets.<name>]` / `[DNS.sets.<name>]` Parameters

| Field | Req | Default | Notes |
|---|---|---|---|
| `url` / `path` / `entries` | Exactly one | — | Mutually exclusive. `url` is `https://`; `path` is local file (forbidden inside native modules); `entries` is inline TOML array e.g. `[{ domain-suffix = "example.com" }]` |
| `format` | For `url`/`path` | `"toml"` (inline) | One of the 13 `SetFormat` values below (case-insensitive) |
| `update-interval` | No | `86400` | Auto-refresh interval in seconds (`>= 0`) |
| `category` | No | Auto L2–L4 | Canonical slug: `ads` \| `trackers` \| `gambling` \| `security` \| `adult` \| `routing` \| `optimize` \| `compat` \| `other` |

**13 `SetFormat` values**:
- Supports L2 header scan: `surge`, `surge-domain-set`, `shadowrocket`, `loon`, `quantumult-x`, `clash` (`payload:`), `clash-domain` (`+.example.com`), `clash-ipcidr`, `toml` (`entries = [...]`), `hosts` (`0.0.0.0`/`127.0.0.0/8`/`::`/`::1` → exact `DOMAIN`).
- No L2 header scan: `clash-mrs` (zstd), `sing-box` (JSON `{"version": N, "rules": [...]}`), `sing-box-srs` (zlib v1–v3).

### 3.2 `.list` Syntax & L2 Header Declaration

Core scans the first **64 lines** (`#` or `//`, UTF-8 BOM stripped), stopping at the first non-empty non-comment line. Priority:
1. `#!category=<slug>` or `#!meta-category=<slug>` (recommended)
2. `# meta-category: <slug>` (also `=` / `meta_category`)
3. `# category: <slug>` or `# category: <top> / <sub>` (e.g. `services / dev` → `routing`)

Unknown header keys/values are silently ignored.

```text
#!category=trackers
DOMAIN,telemetry.example.com
DOMAIN-SUFFIX,tracker.example.net
DOMAIN-KEYWORD,adservice
DOMAIN-REGEX,^metrics-[0-9]+\.example\.org$
IP-CIDR,198.51.100.0/24,no-resolve
IP-CIDR6,2001:db8:abcd::/48,no-resolve
DEST-PORT,443
PROCESS-NAME,example-agent
```

Ruleset entries must **not** contain policy columns, `FINAL`/`MATCH` fallback lines, or nested `RULE-SET` references.

---

## Part 4 — Node Subscriptions & Native `[Proxy.*]` TOML

Strict decoders with `line:col` errors; a single bad `[Proxy.<name>]` becomes an `Unsupported` placeholder instead of crashing policies.

### 4.1 `[Subscription.<name>]` Parameters

`<name>` cannot be empty, contain `/`, `\`, `:`, control chars, leading/trailing spaces, or equal `.`, `..`, `local`, `modules`.

| Field | Req | Default | Notes |
|---|---|---|---|
| `url` | Yes | — | Must start with `https://` (plaintext `http://` rejected) |
| `format` | Yes | — | List: `clash-provider`, `surge-proxies`, `loon-proxies`, `quantumult-x-servers`, `share-links`, `sip008`, `sing-box-outbounds`; full-config: `clash`, `surge`, `shadowrocket`, `loon`, `quantumult-x`, `sing-box` |
| `update-interval` | No | `86400` | Positive seconds |
| `egress` / `policy` | No | Default | Mutually exclusive (route subscription fetch via egress key or policy/node) |

**Security boundaries**: `Tier::Data` only (never executes commands or imports `cli_template` nodes); `egress_http` enforces HTTPS, `<= 5` redirects, `MAX_CONFIG_LEN = 16 MiB` raw & decoded, 6-header allowlist (`<= 2,048 B` each, `<= 16` total), HTML error-page screening, cycle detection on `policy`, `Secret` masking, and Change Gate (halts update on `> 30%` and `> 50` deletions, `> 300%` growth, or `> 50%` previously healthy nodes lost). Never pass URIs as CLI argv (`rgst node import` reads from `stdin`).

### 4.2 Native `[Proxy.<name>]` Format

Common fields: `type` (required), `server`, `port` (`1..=65535`), `udp` (bool), `detour` (chain target), `interface` (e.g. `en0`).

Supported `type` values & key fields:
- `shadowsocks`: `method` (`aes-128-gcm`, `aes-256-gcm`, `chacha20-ietf-poly1305`, `2022-blake3-{aes-128-gcm,aes-256-gcm,chacha20-poly1305}`), `password`, optional `obfs = { mode="http"|"tls", host, path }`.
- `vless`: `uuid`, `flow` (`"none"`|`"xtls-rprx-vision"`), `encryption`, `udp-nat`, `vision-padding`, `tls` or `reality` (mutually exclusive), `ws` or `xhttp`.
- `trojan`: `password`, `tls`, `ws`, `xhttp`, `shadowsocks`, `mux`.
- `anytls`: `password`, `padding-scheme`, `tls`.
- `hysteria2`: `password`, `salamander`, `hop-ports`, `hop-interval`, `receive-rate`, `tls`.
- `socks5` / `http`: optional `username`, `password` (`http` also supports `headers`, `tls`).
- `naive`: `username`, `password`, `extra-headers`, `quic` (no silent H3→H2 downgrade), `padding`.
- `wireguard`: `private-key`, `address` (CIDR array), `dns`, `mtu`, `[[Proxy.<n>.peer]]` (`public-key`, `endpoint`, `allowed-ips`, `preshared-key`, `keepalive`).
- `tor` / `tailscale`: managed sidecar nodes.
- Sub-tables: `tls` (`server-name`, `sni`, `alpn`, `insecure`, `pin-sha256`, `ca`, `ech`, `client-hello` = `rustls|chrome|safari|firefox`, `compat-fallback`), `reality` (`public-key`, `short-id`, `server-name`, `version`, `mldsa65-verify`, `spider-x`), `ws`, `xhttp`.

```toml
[Proxy.hk-vless-reality]
type = "vless"
server = "hk-edge.example.com"
port = 443
uuid = "00000000-0000-4000-8000-000000000001"
flow = "xtls-rprx-vision"
udp = true

[Proxy.hk-vless-reality.reality]
public-key = "REPLACE_WITH_BASE64URL_X25519_PUBLIC_KEY"
short-id = "0123abcd"
server-name = "www.example.com"
```

Overlays (`<config>/overlays/<subscription>.toml`): `[[node]]` with `node = "<raw-name>"` and either `drop = true` or overrides (`udp`, `detour`, `interface`, `dns`, `server-dns`).
