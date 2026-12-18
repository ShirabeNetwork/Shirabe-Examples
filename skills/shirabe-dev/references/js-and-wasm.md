# KirikaScript (JS) & WASM Plugin Reference

Authoritative reference for MITM/automation extensions in Kirika Core: sandboxed QuickJS scripts (`// ==KirikaScript==`) and zero-WASI WebAssembly plugins (`proxy-wasm 0.2.1` + `kirika_*`).

---

## Part 1 — KirikaScript (JavaScript Sandbox)

Each execution creates a **fresh QuickJS Context** running precompiled bytecode (no shared JS heap across calls or scripts, no `eval`, no `SharedArrayBuffer`). Capability-gated globals are injected **only** when their `@grant` is declared; otherwise they are `undefined`.

> **Missing globals**: Surge's `$network`, browser `URL`, and `URLSearchParams` are **not** injected. Receive network-change notifications via `@type event` (`$event`), and parse/serialize URLs with `$url.parse()` and `$query.{parse,stringify}()`.

### 1.1 Manifest Header (`// ==KirikaScript==`)

Must start at the **top** of the file. Blank lines and non-comment lines inside the block are forbidden. Legacy `// ==UserScript==` headers and unknown directive keys are rejected (fail-closed).

```js
// ==KirikaScript==
// @name         my-script
// @version      1.0.0
// @type         http-response
// @match        https://api.example.com/v1/*
// @connect      telemetry.example.com:443
// @grant        modify-response
// @grant-reason modify-html-script Needed only if declaring a high-risk grant
// @max-size     4194304
// @timeout      1.5s
// @arg          mode enum(filter|audit) default=filter label="Mode" label:zh="模式" sync=yes
// ==/KirikaScript==
```

| Directive | Required | Repeatable | Constraints |
|---|---|---|---|
| `@name` | Yes | No | `1..=64` ASCII `[A-Za-z0-9._-]`, starts with alphanumeric; sets `$script.id`, `$script.name`, KV namespace |
| `@version` | Yes | No | `1..=64` printable ASCII, no whitespace |
| `@type` | Yes | No | `http-request` \| `http-response` \| `cron` \| `event` |
| `@match` | HTTP only | Yes (`<= 256`) | `<scheme>://<host><path>` (no regex, no port). `cron`/`event` **forbid** `@match`. `scheme`: `*`\|`http`\|`https`; `host`: `*`, exact, `*.domain` (subdomains only), `*domain` (apex + subdomains); `path` starts with `/` |
| `@connect` | For `$httpClient` / cross-origin redirect | Yes (`<= 256`) | `<host>[:<port\|a-b>]`. Single port `1..=65535` or range. Omitting port or `*` allowed **only** in `Notarized`/`LocalDev`. Rejects public-suffix wildcards (e.g. `*.com`). Private/loopback requires explicit IP/CIDR |
| `@grant` | No | Yes (unique) | Closed 8-item enum (below) |
| `@grant-reason` | For high-risk grants | Yes | `<HighRiskGrant> <reason>`, `<= 1,024 B`; forbidden on standard or undeclared grants |
| `@max-size` | No | No | Positive integer (bytes). Enables Body stage; capped to engine `max_body` (default `8 MiB`) |
| `@timeout` | No | No | Integer seconds, decimal seconds (`<= 3` fractional digits), or `ms`, `<= 1 day`; CPU budget capped to `5 s` |
| `@arg` | No | Yes (`<= 64`) | Typed form field (single line `<= 8,192 B`), injected via frozen `$argument` |

### 1.2 The 8 `@grant` Values

| Grant | Risk | Precondition & Boundary |
|---|---|---|
| `modify-request` | Standard | Mutate request URL/method/headers/body or return local Mock/Redirect/Reject |
| `modify-response` | Standard | Mutate response status/headers/non-HTML/JS body |
| `http-client` | Standard | Injects `$httpClient`; requires `@connect` + post-DNS IP SSRF check |
| `persistent-store` | Standard | Injects `$persistentStore` (isolated by source + `@name`) |
| `notification` | Standard | Injects `$notification.post` (non-blocking) |
| `modify-html-script` | **High** | `@grant-reason` + `Notarized`/`LocalDev` only. Required to modify `text/html` or JS response bodies |
| `read-credentials` | **High** | `@grant-reason` + `Notarized`/`LocalDev` only. Unhides `Cookie`, `Set-Cookie`, `Authorization`, `Proxy-Authorization` |
| `http-client-insecure` | **High** | `@grant http-client` + `@grant-reason` + `Notarized`/`LocalDev` only. Allows `insecure: true` in `$httpClient` |

`Community` and `UserSource` tiers can never activate the 3 high-risk grants. Calling `$done()` with no effective change does not trigger `modify-*` checks.

### 1.3 `@arg` Schema (14 Primitives + 3 Flat Containers)

Containers cannot nest (element types must be primitives). `$argument` is `Object.create(null)` and deeply `Object.freeze`d; hidden (`if=`) or unset optional keys are absent.

- **14 primitives**: `string` (`<= 4,096 B`, optional `pattern=`), `int(min..max)` (required closed range in `±(2^53-1)`), `bool`, `enum(a|b|...)` (`<= 64` variants, `1..=64` `[A-Za-z0-9_.-]`), `date` (`YYYY-MM-DD`), `datetime` (RFC 3339 w/ offset), `char` (1 Unicode scalar), `uuid` (lowercase), `locale` (BCP 47 `<= 64 B`), `json_pointer` (RFC 6901 `<= 1,024 B`), `url` / `url(schemes=http|https)` (`<= 2,048 B`), `host`, `policy` (`<= 256 B`), `cookie` (RFC 6265 `<= 16,384 B`, **secret**, stored in `CredentialVault` / masked in UI, never logged).
- **3 containers**: `list<T>` (ordered), `set<T>` (deduped), `map<K,V>` (`K` non-secret string primitive); `max_items <= 1,024`.
- **Modifiers**: `sync=yes|warn|no`, `required`, `default=<val>` (JSON for containers, or `env:locale` / `env:os`), `label="..."` / `label:<bcp47>="..."` (`<= 40` chars, `<= 32` locales), `tip#level=info|warning|danger`, `tip#text="..."` / `tip#text:<bcp47>="..."` (`<= 200` chars), `tip#link="https://..."` (`<= 2,048 B`), `if=<field>:<value>` (`enum`/`bool` controller), `pattern="..."` (source `<= 512 B`, NFA `<= 1 MiB`, nesting `<= 64`), `max_items=<n>`.

### 1.4 The 15 `$` Globals (+ Web/Timer Built-ins)

| # | Global | Grant | Contract & Key Notes |
|---|---|---|---|
| 1 | `$done(val?)` | None (writes need `modify-*`) | `$done()` / `{}` = Continue; HTTP req: `{url, method, headers, headerList, body, bodyBytes, response:{status,headers,headerList,body,bodyBytes,kind}, abort}`; HTTP resp: `{status, headers, headerList, body, bodyBytes, abort}`; cron/event: any JSON value. Idempotent; post-`$done` throws ignored; omitting `$done` defaults to Continue + Warn log. Head stage rejects `body`/`bodyBytes` |
| 2 | `$request` | None | Readonly `{method, url, headers, headerList, body?, bodyBytes?, json()}`. `headers` merges duplicates with `", "`; `headerList` preserves duplicates/order. `body`/`bodyBytes`/`json()` only in `http-request` Body stage |
| 3 | `$response` | None | Readonly `{status, headers, headerList, body?, bodyBytes?, json()}` (`http-response` only; `$request` head fields remain readable) |
| 4 | `$httpClient` | `http-client` | `.{get,post,put,delete,head,options,patch}(url\|opts, (err, resp, data)=>{})`. `opts`: `{url, headers, body, timeout, autoRedirect (default true, max 10 hops), binaryMode, autoCookie (in-memory RFC 6265: 4,096 B/cookie, 50/domain, 300/script), insecure}`. Kebab-case aliases accepted (`auto-redirect`, `binary-mode`, `auto-cookie`). Post-DNS IP SSRF check on every hop |
| 5 | `$persistentStore` | `persistent-store` | `read(key): string\|null`, **`write(value, key): boolean`** (value FIRST, key SECOND!), `remove(key): boolean`. Quotas: `1 MiB`/value, `4 MiB`/namespace; atomic reject returns `false` |
| 6 | `$notification` | `notification` | `post(title, subtitle, body, options?)`. Non-blocking; drops if queue full. `options`: `open-url` / `openUrl` / `url` (`http://` or `https://` only) |
| 7 | `$argument` | None | Deep-frozen `Object.create(null)` parsed from `@arg` |
| 8 | `$script` | None | Readonly `{id, name, version, type, startTime}` (`id === @name`, never leaks paths/fingerprints) |
| 9 | `$environment` | None | Readonly `{engine: "kirika", "kirika-version", system: "macos"\|"linux"\|"windows"}` |
| 10 | `$event` | None | Only in `@type event`: readonly `{name, data}` |
| 11 | `$crypto` | None | `md5`, `sha1`, `sha224`, `sha256(data, enc="hex"\|"base64"\|"bytes")`, `randomBytes(n <= 65536)`, `randomUUID()` |
| 12 | `$base64` | None | `encode(data)`, `decode(str)` (UTF-8, accepts URL-safe), `decodeBytes(str)` |
| 13 | `$url` | None | `parse(url): {scheme, user, host, port, path, query, hash, params} \| null` |
| 14 | `$query` | None | `parse(qs): Record<string,string>`, `stringify(obj): string` |
| 15 | `$utils` | None | `ungzip(bytes)`, `decompress(bytes, "gzip"\|"deflate"\|"br"\|"zstd")`. Anti-zip-bomb limit `min(@max-size, engine.max_body)` |

Built-ins also available: `btoa`, `atob`, `TextEncoder` (UTF-8), `TextDecoder` (UTF-8 only; other labels throw `RangeError`), `console.{log,info,debug,warn,error}` (captured into `HookResult::logs`), `setTimeout`, `clearTimeout` (no `setInterval`).

**Credential redaction**: Without `read-credentials`, `Cookie`, `Set-Cookie`, `Authorization`, and `Proxy-Authorization` are hidden; returning `headers` performs a diff merge preserving hidden headers, while `headerList` replaces the ordered header list.

### 1.5 Zero-Copy Tape JSON (`JsonNode`)

Returned by `$request.json()` and `$response.json()` in Body stage (limits: `2,097,152` nodes, max depth `512`). Unchanged subtrees stream straight through when passed to `$done({ body: root })`.

- Read: `.type` (`object|array|string|number|boolean|null`), `.length`, `.name`, `get(k|i)`, `has(k|i)`, `keys()`, `children()`, `value()`, `toJSON()`, `stringify()`.
- Mutate (overlay): `set(k|i, v)`, `push(v)`, `delete(k|i): bool`, `remove()`, `replace(v)`, `retain(pred): removedCount` (arrays only).
- Pitfalls: `get(i)` addresses original indices; values written via `set`/`replace` become opaque JSON (readable via `value()`, not traversable via `get()`); deleting/replacing an ancestor invalidates child handles.

---

## Part 2 — Kirika WASM Plugin ABI (`proxy-wasm 0.2.1` + `kirika_*`)

Target: `wasm32-unknown-unknown` Core WebAssembly v1 (`\0asm\x01\0\0\0`). **Zero WASI, zero Component Model, no `start` section.** On macOS, Kirika forces zero-JIT **Pulley**; Linux/Windows default to **Cranelift** (fallback `Pulley`).

### 2.1 `kirika-manifest` Custom Section

Exactly **1** custom section named `"kirika-manifest"` (15 bytes ASCII), `1..=65,536 B`, valid UTF-8 TOML, **no BOM, no NUL**, explicit `schema = 1`.

```toml
schema = 1
name = "json-ad-strip"
version = "1.0.0"
type = "http-response"                  # http-request | http-response | cron | event
match = ["https://api.example.com/*"]   # HTTP required; cron/event forbidden
connect = ["collector.example.com:443"] # required non-empty if importing kirika_http_fetch
grant = ["modify-response", "persistent-store"]
max-size = 4194304
timeout = "100ms"                       # WASM default 100ms, max 5s
arg = ['region enum(eu|global) default=eu label="Region" sync=yes']
# [grant-reasons]                       # required only for high-risk grants
# modify-html-script = "reason <= 1024 B"
```

Static guard errors: `WASM_MANIFEST_MISSING`, `WASM_MANIFEST_DUPLICATE`, `WASM_MANIFEST_INVALID`, `WASM_UNSUPPORTED_MANIFEST_SCHEMA`, `WASM_TOO_LARGE`, `WASM_GRANT_MISMATCH`, `WASM_HTTP_FETCH_WITHOUT_CONNECT`.

Limits: standalone `.wasm <= 4 MiB` (module-embedded `<= 2 MiB`); memory `initial <= 256` pages (`16 MiB`), `max <= 1,024` pages (`64 MiB`); stack `512 KiB`; `<= 4` tables / `<= 16,384` elements; `<= 128` imports / exports; epoch default `100 ms` (max `5 s`), wall budget default `5 s` (max `30 s`); input buffer `8 MiB`, output `16 MiB`; logs `256 × 4,096 B`; `<= 16` fetches (`<= 10` redirects, resp `<= 8 MiB`); KV key `<= 1 KiB`, val `<= 1 MiB`, ns `<= 4 MiB`.

### 2.2 Guest Exports & No Re-entrancy

- Required on all plugins: `memory` (single 32-bit non-shared), `proxy_on_memory_allocate(size: i32) -> i32`.
- ABI marker (by `type`): `proxy_abi_version_0_2_1()` (HTTP) or `kirika_abi_version_1()` (`cron`/`event`).
- Callbacks: `proxy_on_request_headers(ctx, n, eos) -> Action` (`0=Continue`, `1=Pause`), optional `proxy_on_request_body(ctx, size, eos) -> Action`, `proxy_on_response_headers`, optional `proxy_on_response_body`, `kirika_on_cron(ctx) -> Status` (`0=Ok`), `kirika_on_event(ctx, ptr, len) -> Status`. Omitting `*_body` keeps body streaming unbuffered.

> **No re-entrancy**: While `proxy_on_memory_allocate` runs (`in_allocator = true`), calling **any** `"env"` import (including `proxy_log`) immediately traps. Returned `[ptr .. ptr+len)` must stay strictly inside linear memory.

### 2.3 Frozen 22 `"env"` Host Imports (all return `i32` status)

**Table A — `proxy-wasm 0.2.1` core subset (14):**

| # | Import | Signature | Grant / Notes |
|---|---|---|---|
| 1 | `proxy_log` | `(i32, i32, i32) -> i32` | None. `level`: `0\|1=Debug, 2=Info, 3=Warn, 4\|5=Error` |
| 2 | `proxy_get_buffer_bytes` | `(i32, i32, i32, i32, i32) -> i32` | None. `buf_type`: `0=ReqBody, 1=RespBody, 2=PluginConfig(@arg JSON), 4=HttpCallRespBody` |
| 3 | `proxy_set_buffer_bytes` | `(i32, i32, i32, i32, i32) -> i32` | `modify-request`/`modify-response` (+`modify-html-script` for HTML/JS). `buf_type` `0\|1`; `size=0` inserts; `<= 16 MiB` |
| 4 | `proxy_get_header_map_pairs` | `(i32, i32, i32) -> i32` | None. `map_type`: `0=ReqHdr, 1=ReqTrl, 2=RespHdr, 3=RespTrl, 6=HttpCallRespHdr` |
| 5 | `proxy_get_header_map_value` | `(i32, i32, i32, i32, i32) -> i32` | None. Case-insensitive; redacted creds return `NOT_FOUND (1)` |
| 6 | `proxy_set_header_map_pairs` | `(i32, i32, i32) -> i32` | `modify-*`. Forbids `Content-Length`/`Transfer-Encoding`; cross-origin `Location`/`Refresh` checked against `@connect` |
| 7 | `proxy_add_header_map_value` | `(i32, i32, i32, i32, i32) -> i32` | `modify-*` |
| 8 | `proxy_replace_header_map_value` | `(i32, i32, i32, i32, i32) -> i32` | `modify-*` |
| 9 | `proxy_remove_header_map_value` | `(i32, i32, i32) -> i32` | `modify-*` |
| 10 | `proxy_send_local_response` | `(i32,i32,i32,i32,i32,i32,i32,i32) -> i32` | `modify-*`. `(status, details_p, details_l, body_p, body_l, hdrs_p, hdrs_l, grpc_status)` |
| 11 | `proxy_continue_stream` | `(i32) -> i32` | None (HTTP). `stream_type`: `0=Req, 1=Resp, 2=Downstream, 3=Upstream` |
| 12 | `proxy_close_stream` | `(i32) -> i32` | None (HTTP). Maps to `Verdict::Abort` |
| 13 | `proxy_get_property` | `(i32, i32, i32, i32) -> i32` | None. Closed 9 NUL-delimited keys only |
| 14 | `proxy_get_current_time_nanoseconds` | `(i32) -> i32` | None. Writes `u64 LE` quantized to whole ms (`ms * 1_000_000`) |

**Table B — `kirika_*` extensions (8):**

| # | Import | Signature | Grant / Notes |
|---|---|---|---|
| 15 | `kirika_kv_get` | `(i32, i32, i32, i32) -> i32` | `persistent-store` |
| 16 | `kirika_kv_set` | `(i32, i32, i32, i32) -> i32` | `persistent-store` (`QUOTA_EXCEEDED` at `1 MiB`/`4 MiB`) |
| 17 | `kirika_kv_delete` | `(i32, i32) -> i32` | `persistent-store` |
| 18 | `kirika_http_fetch` | `(i32, i32, i32, i32) -> i32` | `http-client` + non-empty `connect`. Req JSON `<= 1 MiB` (unknown keys -> `PARSE_FAILURE`); pauses epoch while waiting; caches resp to `buf=4`/`map=6` |
| 19 | `kirika_arg_get` | `(i32, i32, i32, i32) -> i32` | None. Name `<= 128 B`; returns canonical JSON (strings/enums are quoted, e.g. `"\"mock\""`) |
| 20 | `kirika_notify` | `(i32,i32,i32,i32,i32,i32,i32,i32) -> i32` | `notification`. Title/sub `<= 256 B`, body `<= 4 KiB`, `http(s)` URL `<= 2 KiB` |
| 21 | `kirika_decompress` | `(i32, i32, i32, i32, i32) -> i32` | None. `coding_id`: `0=gzip, 1=deflate, 2=br, 3=zstd` |
| 22 | `kirika_hash` | `(i32, i32, i32, i32, i32) -> i32` | None. `alg_id`: `0=SHA-256 (32B), 1=SHA-224 (28B), 2=SHA-1 (20B), 3=MD5 (16B)`; raw digest bytes |

`kirika_http_fetch` request envelope: `{"method","url","headers":[["K","V"]]|{"K":"V"},"body_base64","timeout_ms","auto_redirect","insecure"}`. Response: `{"status","headers","body_base64"}`.

### 2.4 Status Codes, Binary Header Map & 9 Property Keys

- **Status codes (`i32`)**: `0=OK`, `1=NOT_FOUND`, `2=BAD_ARGUMENT`, `3=SERIALIZATION_FAILURE`, `4=PARSE_FAILURE`, `5=BAD_EXPRESSION`, `6=INVALID_MEMORY_ACCESS`, `7=EMPTY`, `8=CAS_MISMATCH`, `9=RESULT_MISMATCH`, `10=INTERNAL_FAILURE`, `11=BROKEN_CONNECTION`; Kirika extensions: `100=PERMISSION_DENIED`, `101=QUOTA_EXCEEDED`, `102=CONNECT_DENIED`, `103=TIMEOUT`.
- **Binary Header Map** (`<= 1,024` pairs, `<= 1 MiB`, strict trailing-byte check):
  `[num_pairs: u32 LE] [k0_len: u32 LE][v0_len: u32 LE]... [k0][0x00][v0][0x00]...`
- **9 NUL-delimited `proxy_get_property` keys** (use `\0`, never `.`):
  `request\0url`, `request\0method`, `request\0scheme`, `request\0host`, `request\0path`, `response\0code` (ASCII decimal e.g. `b"200"`), `plugin\0name`, `plugin\0version`, `kirika\0version`.

### 2.5 `#![no_std]` Rust Build Command

```sh
rustup target add wasm32-unknown-unknown
rustc --edition 2024 --target wasm32-unknown-unknown --crate-type cdylib \
  -C opt-level=z -C link-arg=--no-entry -C link-arg=--export-memory \
  01-request-header-trace.rs -o 01-request-header-trace.wasm
```

Embed manifest with `#[cfg_attr(target_arch = "wasm32", unsafe(link_section = "kirika-manifest"))]`.
