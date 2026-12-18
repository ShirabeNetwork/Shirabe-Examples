# External CLI Node Template, Themes & Icon Pack Reference

Authoritative reference for External CLI Node Templates (`schema_version = 1`), color themes (`.toml` & `themes.json`, `format = 1`), and icon packs (`manifest.json`, `schema_version = 1`, `.zip`, Qure JSON).

---

## Part 1 — External CLI Node Template (v1)

Declarative unprivileged tunnel integration (`<= 128 KiB` TOML, string values `<= 8,192 B`, zero control chars). Unknown keys fail with `INVALID_SCHEMA`. **Never** executed via a shell; **never** accepted inside external node subscriptions (`EXTERNAL_PROFILE_CLI_NODE_FORBIDDEN`).

Allowed top-level keys only: `schema_version`, `[template]`, `[binary]`, `[capabilities]`, `[runtime]`, `[[params]]`, `[[env_params]]`, `[i18n]`.

### 1.1 `[template]`, `[binary]`, `[capabilities]`, `[i18n.<locale>]`

```toml
schema_version = 1

[template]
id = "ssh-bastion-socks"                 # ^[a-z0-9][a-z0-9._-]{0,63}$
version = "1.0.0"                        # strict SemVer, no leading zeros
display_name = "SSH Bastion SOCKS5"
description = "OpenSSH dynamic SOCKS5 tunnel."
# icon = "icons/ssh.png"                 # PNG only (<= 32 KiB); SVG forbidden (SVG_ICON_FORBIDDEN)
homepage = "https://www.openssh.com"     # optional, https:// only
# docs_url = "https://..."               # optional, https:// only

[i18n.zh-CN]
display_name = "SSH 跳板机 SOCKS5"
description = "通过 OpenSSH 建立动态 SOCKS5 隧道。"

[binary]
executable = "ssh"                       # basename only; no path separators, no shells/interpreters
# version_constraint = ">= 9.0"
# installation_guide = "https://..."     # https:// only; never auto-downloads
# [binary.sha256]                        # if non-empty, missing current <os>-<arch> rejects run
# macos-aarch64 = "<64-hex>"

[capabilities]
listen_proto = "socks5"                  # "socks5" | "http" | "tcp_forward"
ip_stack = "dual"                        # "ipv4" | "ipv6" | "dual"
udp_mode = "unsupported"                 # unsupported|full_cone|restricted_cone|port_restricted_cone|symmetric|unknown
endpoint_mode = "explicit"               # "explicit" | "managed" (managed forbids same-template chaining)
accepts_custom_dns = false
allow_chaining = true                    # false rejects upstream (CHAINING_FORBIDDEN)
no_mitm = true
reroute_system = false
```

- **Executable blacklist**: forbids `sh`, `bash`, `ksh`, `tcsh`, `ash`, `csh`, `dash`, `zsh`, `fish`, `cmd`, `powershell`, `pwsh`, `env`, `busybox`, `wscript`, `cscript`, `.cmd`/`.bat`, and verifies native binary magic (Mach-O / ELF / PE) at runtime.
- `udp_mode` enables UDP only when `listen_proto == "socks5"` and mode is not `unsupported`/`unknown`.
- `tcp_forward` nodes require valid `target_host` (or `hostname`) and `target_port` parameters.

### 1.2 `[runtime]` & `[runtime.keep_alive]`

```toml
[runtime]
start = ["-N", "-D", "127.0.0.1:{{allocated_port}}", "-p", "{{port}}", "{{user}}@{{host}}"]
probe = ["-V"]                           # no { or } placeholders allowed
verify = []                              # optional preflight args; placeholders allowed
readiness = "tcp_port"                   # fixed in v1
stop_strategy = "process_group"          # fixed in v1

[runtime.keep_alive]
backoff_initial_ms = 500                 # 1..=86400000, <= backoff_max_ms
backoff_max_ms = 30000                   # 1..=86400000
circuit_breaker_threshold = 5            # 1..=1000
circuit_breaker_window_secs = 60         # 1..=86400000
health_check_interval_secs = 30          # optional: TCP + socket ownership check
```

- **`start` loopback rule**: length `1..=128`; **must** bind `127.0.0.1` + `{{allocated_port}}`; **forbids** `0.0.0.0`, `[::]`, `::`, `*:{{allocated_port}}`. Single-pass placeholder substitution prevents nested template injection.

### 1.3 `[[params]]` (12 Types, max 128) & `[[env_params]]` (max 128)

Common keys: `name` (`^[A-Za-z_][A-Za-z0-9_]{0,63}$`, cannot be `allocated_port`), `type` or `kind` (not both), `label`, `description`, `required` (default `true`; optional param without `default` must occupy its own `argv` element so it is omitted cleanly), `default` (forbidden on `secret`/`sensitive = true`), `sensitive`, `placeholder`.

| Type | Validation & Type-Specific Keys |
|---|---|
| `enum` | Required non-empty `options = [...]` (`<= 128`) |
| `bool` | `"true"`\|`"false"`; optional `flag_when_true = "-C"` (must start with `-`, exclusive `argv` slot) |
| `hostname` | `<= 253 B`, labels `1..=63` `[A-Za-z0-9-]`, not pure numeric, no `..` |
| `ip` | Valid IPv4 or IPv6 |
| `host_port` | `hostname:port`, `ipv4:port`, or `[ipv6]:port` (`1..=65535`) |
| `port` | Decimal `1..=65535` |
| `int` | Required `min` & `max` (`i64`, `min <= max`) |
| `url` | Required non-empty `allowed_schemes = [...]` (lowercase `[a-z0-9+.-]`) |
| `file_path` | Absolute OS path |
| `dir_path` | Absolute OS path |
| `secret` | No control chars; forces `sensitive = true` (`[REDACTED]` in logs), forbids `default` |
| `string` | No control chars; `allow_leading_dash = false` by default (`LEADING_DASH_FORBIDDEN`) |

- **`[[env_params]]`**: keys `name`, `type`/`kind` (`"string"` only), `label`, `description`, `required`, `default`, `sensitive`. Case-insensitive unique. Dangerous loader/path variables (`LD_PRELOAD`, `DYLD_*`, `PATH`, etc.) fail with `FORBIDDEN_ENV_VAR`.
- **Local `kirika.toml` reference** (6 keys only; all `params`/`env-params` values must be TOML strings):
  `type = "cli_template"`, `template-id`, optional `binary-path`, `params`, `env-params`, `upstream`.

### 1.4 Validation Commands

```sh
rgst --json cli-template validate ./ssh-bastion-socks.toml
rgst cli-template import ./ssh-bastion-socks.toml
rgst cli-template probe ssh-bastion-socks
rgst cli-template evaluate ssh-bastion-socks --param hostname=bastion.example.com --param user=operator --param port=22
```

---

## Part 2 — Themes (`.toml` & `themes.json`, `format = 1`)

Pure colors-only data (`shirabe_theme`: zero I/O, zero code execution). Unknown keys (`font`, `css`, `script`, etc.) are silently ignored into `ignored_keys`. GUI never connects directly; Core proxies Theme Store fetches with SSRF guards and same-origin enforcement.

### 2.1 `.toml` Color Scheme (`<= 64 KiB`, 21 Editable Tokens)

Use 6-digit `#RRGGBB` (required by the 21-color editor and `preview`). Missing `[dark]` or `[light]` falls back to `Graphite & Gold` / `Graphite & Gold Light` with a warning.

`[scheme]` keys: `name` (required, unique ID), `format = 1`, optional `author`, optional `greyscale_charts` (`bool`, default `false`).

**6 Primary tokens**:
`background` (`window_bg`), `card` (`surface`/`card_bg`), `text` (`text_primary`), `accent`, `download`, `upload` (`proxy`).

**15 Extended tokens**:
`rail` (`rail_bg`), `elevated` (`elevated_bg`), `card_hover` (`surface_hover`), `control_active`, `border`, `divider`, `text_secondary`, `text_tertiary`, `accent_foreground` (`accent_fg`), `accent_soft`, `direct`, `status_ok` (`ok`), `status_warn` (`warn`), `pill` (`pill_bg`), `track` (`track_bg`).

- **Locked danger red**: `status_danger` (`safety_red`, `safety_red_locked`) is **permanently locked** to dark `#E5735C` / light `#C93B2B` and always ignored in `.toml`. (`reject`/`blocked` is also locked in the 21-color editor.)
- **WCAG 2.1 AA thresholds**: text & button text **`>= 4.5 : 1`** (`text_primary` on `card_bg`/`window_bg`, `text_secondary`/`text_tertiary` on `card_bg`, `accent_fg` on `accent`); accents & charts **`>= 3.0 : 1`** (`accent`, `download`, `upload` on `card_bg`).

### 2.2 Theme Store Index (`themes.json`, `<= 256 KiB`)

Pure JSON, nesting depth `<= 16`, string `<= 4,096 B`, `<= 500` themes, unique IDs.

- **Top-level**: `format` (`1`, req), `name` (`<= 120` chars, req), `homepage` (opt `https://` `<= 2,048 B`), `updated` / `updated_at` (opt `<= 64`), `themes` (req array).
- **Entry (`themes[i]`)**: `id` (req `^[a-z0-9][a-z0-9_-]{0,63}$`), `title` (req `<= 120`), `subtitle` (`<= 240`), `author` (`<= 100`), `license` (`<= 64`), `avatar` (opt relative `.png`/`.svg`, `<= 256 B`, `<= 64 KiB`), `avatar_kind` (`"theme"`|`"author"`), `variants` (req non-empty subset of `"dark"|"light"|"both"`), `preview` (req **5** `#RRGGBB` in exact order `[window_bg, card_bg, text_primary, accent, proxy]`), `toml` (req same-origin relative `.toml`, `<= 256 B`), `sha256` (opt 64-hex, fail-closed verified by Core).

---

## Part 3 — Icon Packs (`manifest.json`, `.zip`, Qure JSON)

### 3.1 `PackManifestV1` (`manifest.json`, `schema_version = 1`, `<= 8 MiB`)

```json
{
  "schema_version": 1,
  "pack_id": "example-minimal-pack",
  "name": "Example Minimal Icon Pack",
  "version": "1.0.0",
  "style": "dual",
  "icons": [
    {
      "id": "example_globe",
      "name": "Global Exit",
      "category": "flags",
      "name_en": "Global Exit",
      "name_zh": "全球出口",
      "aliases": ["global", "worldwide"],
      "color_svg": "icons/globe-color.svg",
      "mono_png": "icons/globe-mono.png"
    }
  ]
}
```

- **Top-level**: `schema_version` (`1`, req), `pack_id` (req; `shirabe-core-embedded` forbidden, `shirabe-custom-icons` internal only), `name` (req), `version` (default `"1.0.0"`), `style` (`"dual"`|`"color"`|`"mono"`), `icons` (req non-empty array).
- **Entry (`icons[i]`)**: `id` (req; custom single-icon `custom_[a-zA-Z0-9_]+ <= 64 B`), `name` (req; custom `<= 64` chars), `category` (`flags`, `vpn`, `services_global`, `services_cn`, `system_fallback`, `custom`), `iso2`, `iso3`, `name_en`, `name_zh`, `provider_key`, `airport_codes`, `aliases`, `color_svg`, `color_png`, `color_png_sizes` (aliases `png_sizes`/`sizes`), `mono_svg`, `mono_png`, `mono_png_sizes`.
- **Per-slot priority**: SVG without `<mask>` → 3-tier PNG (`16`/`24`/`40`) → single PNG → SVG with `<mask>` (flagged `has_unsupported_svg_mask`) → fallback to other style.

### 3.2 Three PNG Sizes (Single Custom Icon Mode)

Custom Icons import requires: `schema_version = 1`, **exactly 1** entry in `icons`, **zero SVGs** (magic-sniffed), `color_png_sizes` (and `mono_png_sizes` if `mono_png` given) with exact decoded dimensions **`"16"` = `16×16`**, **`"24"` = `24×24`**, **`"40"` = `40×40` px** (`<= 512 KiB` each; source PNG square `40..=4,096 px`, `<= 8 MiB`). Full PNG CRC-32 / `IHDR` / zlib Adler-32 validation; all symlink components rejected.

### 3.3 SVG Sanitization, ZIP Limits & Qure Import

- **SVG sanitization (`sanitize_svg`, `<= 512 KiB`, no NUL, requires `<svg`)**: rejects `<script`, `<foreignObject`, `<!ENTITY`, `javascript:`/`vbscript:`/`data:text/html` (re-scanned after stripping ASCII whitespace/control chars), inline `\bon[a-z]+\s*=`, and external `href`/`xlink:href`/CSS `url(...)` pointing to `http://`, `https://`, `file://`, or `//`.
- **ZIP import limits**: archive & total decompressed `<= 32 MiB`, `<= 2,048` entries, `<= 2 MiB`/file, no symlinks, strict Zip-Slip checks. 3-tier discovery: (1) `manifest.json`, (2) `qure*.json` (`mono`/`black` in filename → mono), (3) directory scan fallback.
- **Qure JSON** (`<= 8 MiB`, `<= 4,096` icons): `{"name", "description?", "icons": [{"name", "url"}]}`. Remote subscription URLs and every icon URL must be public `https://` (`<= 2,048 B`, no credentials, no private/loopback/link-local/metadata/decimal/hex/octal IPs, no IPv6 zone ID).
