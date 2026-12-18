# Guard Charm & Declarative Package Scanner Reference

Authoritative reference for offline read-only security verdict plugins (`kirika-charm`) and zero-subprocess declarative package scanners (`jaq`).

---

## Part 1 — Guard Charm (`// ==KirikaCharm==` / `kirika-charm`)

Guard Charms are **offline, read-only verdict plugins** isolated from MITM scripts. They have zero network access, cannot alter traffic, cannot forge UI evidence values, and fail open to `Pass` on runtime faults (incurring a health penalty). Third-party `verdict: "block"` downgrades to `Alert` and `severity: "critical"` caps at `"warning"`.

### 1.1 Manifest Fields (`CharmManifest`)

JS files use `// ==KirikaCharm== ... // ==/KirikaCharm==` (cannot coexist with `==KirikaScript==` or a second `==KirikaCharm==`). WASM Charms embed **exactly 1** `kirika-charm` custom section (UTF-8 TOML `<= 64 KiB`, **must** start with `schema = 1`, and must **never** include `kirika-manifest` — rejected with `charm.manifest.mitm_section`).

| Key (TOML / JS `@key`) | Req | Constraints |
|---|---|---|
| `schema` (TOML only) | WASM | Must be integer `1` (`charm.manifest.schema`) |
| `name` / `@name` | Yes | `1..=64 B`, `^[a-z0-9][a-z0-9._-]{0,63}$` |
| `version` / `@version` | Yes | `1..=64 B`, starts alphanumeric, `[0-9A-Za-z.+_-]` |
| `kind` / `@kind` | Yes | `"traffic"` \| `"guard"` \| `"ssh_audit"` |
| `subscribe` / `@subscribe` | Yes | Bound to `kind`: `traffic`→`connection`; `guard`→`package_request`, `package_scan`; `ssh_audit`→`ssh_operation` (`decision` is auto-dispatched, never subscribed) |
| `category` / `@category` | Yes | Closed 6 values: `malware`, `phishing`, `typosquat`, `exfiltration`, `suspicious_script`, `policy`. `script_message` is **forbidden** (`charm.manifest.reserved_category`) |
| `prefilter` / `@prefilter` | 3rd-party `traffic` | `traffic`/`ssh_audit` only (`guard` forbids). `<= 64` items, `<= 255 B` each, unique |
| `input` / `@input` | No | `<= 64` items from the 43-field catalog below, matching subscribed events |
| `grant` / `@grant` | No | **Only** `"persistent-store"` is allowed; everything else raises `charm.manifest.capability_forbidden` |
| `ecosystems` / `@ecosystem(s)` | No | `guard` only (empty = all ecosystems). `1..=32 B` `^[a-z0-9][a-z0-9._-]{0,31}$` |
| `timeout` / `@timeout` | No | Seconds / `1.5s` / `500ms`; may only **lower** the event class cap |
| `arg` / `@arg` | No | Reuses `arg_schema` (`int` requires bounds; `sync=yes\|no` required) |

### 1.2 `prefilter` Atoms & Third-Party Admission

Evaluated outside the sandbox: **AND across dimensions, OR within a dimension**.

| Prefix | Values | `kind` | Counts as narrowing? |
|---|---|---|---|
| `target:` | `unfamiliar`, `bare_ip`, `high_risk_tld`, `typosquat`, `dev_infra` | `traffic` | **Yes** |
| `sender:` | `lolbin`, `ai-agent`, `script-tool` | `traffic`, `ssh_audit` | **Yes** (OR'd with `process:`) |
| `process:` | executable name (`<= 255 B`, no `/`, `\`, whitespace) | `traffic`, `ssh_audit` | **Yes** |
| `host:` | lowercase suffix (`<= 253 B`, `>= 2` labels) | `traffic`, `ssh_audit` | **Yes** |
| `port:` | `<n>` or `<lo>-<hi>` (`1..=65535`, `lo < hi`, no leading `0`) | `traffic`, `ssh_audit` | No (auxiliary) |
| `origin:` | `system`, `third_party` | `traffic`, `ssh_audit` | No (auxiliary) |
| `ssh_op:` | `exec`, `shell`, `shell_line`, `subsystem`, `sftp`, `scp`, `env`, `direct_tcpip`, `remote_forward`, `session`, `agent_forward`, `x11` | `ssh_audit` | Exempt |

Third-party `traffic` Charms **must** declare at least one `target:`, `sender:`, `process:`, or `host:` atom (`charm.manifest.prefilter_required`). Unnarrowed `traffic` Charms are `Notarized`-only.

### 1.3 Complete 43-Field `@input` Catalog

All events automatically include `kind`, `event_id`, and `now_ms` (quantized to whole seconds). Undeclared fields are omitted. Keys are sorted lexicographically in canonical JSON. Third-party Charms receive `~`-folded local paths; **sensitive** fields are off by default for third-party Charms and require per-item OS password consent.

| Events | Non-sensitive fields | Sensitive fields |
|---|---|---|
| `connection`, `package_request`, `ssh_operation` | `process.name`, `process.path`, `process.bundle_id`, `process.origin`, `process.signing` (5); `lineage.names`, `lineage.paths`, `lineage.agent_ancestor` (3) | `process.command_line`, `process.user` (2); `lineage.command_lines` (1) |
| `connection`, `ssh_operation` | `destination.host`, `destination.ip`, `destination.port` (3) | — |
| `connection` only | `destination.etld1`, `destination.sni`, `destination.protocol`, `destination.flags`, `destination.typosquat_of` (5) | — |
| `package_request`, `package_scan` | `package.ecosystem`, `package.name`, `package.version` (3) | — |
| `package_request` only | `url.scheme`, `url.host`, `url.path` (3; `userinfo` never exposed) | `url.query` (1) |
| `package_scan` only | `artifact.sha256`, `scripts.paths`, `scripts.sha256s`, `scripts.texts`, `source` (`mitm_text`\|`disk`) (5) | — |
| `ssh_operation` only | `ssh.op`, `ssh.target`, `ssh.session`, `ssh.sftp`, `ssh.subsystem`, `ssh.forward` (6) | `ssh.user`, `ssh.command`, `ssh.git`, `ssh.shell_input` (omitted when `secret_suspected`), `ssh.sftp_path` (no `~` fold), `ssh.env` (6) |

`decision` callback (no `@input` needed): `{alert_id, correlation?, decision: "block_once"|"always_block"|"allow"|"timeout_allow", via: "prompt"|"history"|"rgst", decided_at, alert_charm_version}`.

### 1.4 Verdict JSON Schema (`<= 8 KiB`)

Empty output or `{}` = `Pass`. Duplicate/unknown keys rejected.

```json
{
  "verdict": "alert",
  "alert": {
    "category": "exfiltration",
    "severity": "warning",
    "evidence": [{ "ref": "destination.host" }, { "ref": "lineage[1].name" }],
    "detail": "Repeated connections to an unfamiliar host.",
    "correlation": "beacon:curl"
  }
}
```

- `verdict`: `"pass"` | `"alert"` | `"block"` (`pass` + `alert` -> `charm.protocol.pass_with_alert`; `alert`/`block` without `alert` -> `charm.protocol.missing_alert`).
- `alert.category`: must be declared in manifest `category`.
- `alert.severity`: `"info"` | `"warning"` (default) | `"critical"` (third-party capped to `"warning"`).
- `alert.evidence`: `<= 8` items. Each object allows **only** `ref` (leaf field path, **never** a `value` field!) and optional `line` (1-based positive int, **only and required** for `scripts[i]` / `scripts[i].text`). Core reads actual display values from the event snapshot.
- `alert.detail`: `<= 512 B` and `<= 8` lines (`\n` only); control/bidi/zero-width chars escaped as `⟨U+XXXX⟩`.
- `alert.correlation`: `1..=64 B` printable ASCII (`0x20..=0x7E`).

### 1.5 Charm JS Runtime & WASM Table C (12 + 1 Imports)

**JS surface (pure synchronous, no `Promise`/`Date`/`setTimeout`)**:
- Allowed: `$event`, `$done`, `$argument`, `$persistentStore` (requires `@grant persistent-store`; on `connection` hot path uses bounded write-back `<= 16` writes / `<= 64 KiB`), `$crypto`, `$base64`, `console`, `TextEncoder`/`TextDecoder`.
- Absent: `$httpClient`, `$notification`, `$request`, `$response`, `fetch`, `XMLHttpRequest`, `WebSocket`, `$script`, `$environment`.

**WASM exports (`<= 2 MiB`, `kirika-charm <= 64 KiB`, `Community` requires `charm-repro.shirabe.de/v1` dual-build attestation)**:
- Required: `memory` (single 32-bit non-shared), `kirika_charm_abi_v1()`, `charm_on_event() -> i32`.
- Optional: `charm_on_decision() -> i32`, `proxy_on_memory_allocate(i32) -> i32` (needed for KV/arg/hash/host data returns).

**Table C `"env"` imports (12 + 1 conditional)**:
1. `guard_read_input(ptr, cap) -> i32`
2. `guard_write_output(ptr, len) -> i32`
3. `guard_log_debug(ptr, len) -> i32` (`32 × 256 B`)
4. `guard_abort(ptr, len) -> ()` (`Pass` + penalty)
5. `guard_sha256(in_p, in_l, out_p) -> i32`
6. `guard_entropy(in_p, in_l) -> f64` (Shannon entropy)
7. `kirika_kv_get(k_p, k_l, out_p, out_l) -> i32` (`persistent-store`)
8. `kirika_kv_set(k_p, k_l, v_p, v_l) -> i32` (`persistent-store`)
9. `kirika_kv_delete(k_p, k_l) -> i32` (`persistent-store`)
10. `kirika_arg_get(n_p, n_l, out_p, out_l) -> i32`
11. `kirika_hash(alg_id, in_p, in_l, out_p, out_l) -> i32` (verify `alg_id` table against target `charm_contract`: Charm docs list `0..=3` SHA-256/SHA-1/MD5/SHA-224 and `K-CHARM2` `4=blake3`, `5=xxh3_64`, `6=xxh64`, `7=crc32`; `1 fuel` per `16 B`)
12. `kirika_random_bytes(out_p, len) -> i32` (`<= 1 KiB`/call, `<= 16 KiB`/run)
13. *(Conditional)* `charm_input_field(i32, i32, i32, i32) -> i32` (reserved if template falls back to host-parsed JSON)

`charm-repro` forbids `build.rs`, custom `proc-macro` (except pinned whitelisted `serde_derive`), workspace extras, `[patch]`/`[replace]`, git/path deps, `.cargo/`, symlinks, files `> 1 MiB`, source bundles `> 8 MiB`.

### 1.6 Budgets, Rate Limits & Error Namespaces

| Class | Fuel | Wall / JS | Memory | Input cap |
|---|---|---|---|---|
| `Connection` | `500,000` | `5 ms` (stage `15 ms`) | `8 MiB` | `16 KiB` |
| `PackageRequest` | `2,000,000` | `20 ms` | `16 MiB` | `16 KiB` |
| `PackageScanMitmText` | `5,000,000` | `40 ms` (total `50 ms`) | `16 MiB` | `256 KiB` |
| `PackageScanDisk` | `5,000,000` (cap `50M`) | `2,000 ms` | `16 MiB` | `2 MiB` |
| `Decision` | `1,000,000` | `50 ms` | `8 MiB` | `4 KiB` |
| `SshOperation` | `1,000,000` | `10 ms` (stage `25 ms`) | `8 MiB` | `16 KiB` (cmd/line `8 KiB`) |

- Health circuit breaker: `3` penalties in `10 m` → pause `5 m` (doubles to `1 h`); `5` pauses in `24 h` → auto-disable. Alert rate limit: `<= 3 / 10 m`, `<= 20 / 24 h` (mute `1 h` doubling to `24 h`). `charm.skip.*` does **not** penalize health.
- Error namespaces: `charm.manifest.*` (install reject), `charm.protocol.*` (`Pass` + penalty), `charm.fault.*` (`Pass` + penalty), `charm.skip.*` (`Pass`, no penalty), `charm.attestation.*`, `charm.revocation.*`.

---

## Part 2 — Declarative Package Scanner Schema (`jaq`)

Zero subprocesses, zero network, zero OS password, read-only (no `pkg_ledger_*` writes).

### 2.1 Strict 8 KiB JSON Rule Schema (`deny_unknown_fields`)

```json
{
  "match": "METADATA",
  "format": "metadata",
  "mode": "per_file",
  "argv0": "uv",
  "ecosystem": "pypi",
  "name": "uv Tools",
  "icon": "package",
  "jq": "[.[] | {name: .data.name, version: .data.version, path: .path}]"
}
```

| Field | Req | Constraints | Sent in `rule_json` |
|---|---|---|---|
| `match` | Yes | `1..=128 B` filename pattern, `<= 1` `*`, forbids `/`, `\`, `:`, `.`, `..` | Yes |
| `format` | Yes | `"json"` \| `"toml"` \| `"metadata"` \| `"lines"` | Yes |
| `jq` | Yes | `1..=2,048 B` halting `jaq` expression | Yes |
| `mode` | No | `"batch"` (default) \| `"per_file"` | Yes |
| `argv0` | Cond. | `1..=64 B` display label, starts ASCII letter, `[A-Za-z0-9_-]`; rejects shells/interpreters/dangerous tools (`sh`, `bash`, `python3`, `curl`, `rm`, etc.). Omit only with CLI `--argv0` | No (RPC field) |
| `ecosystem` | Cond. | `1..=64 B` (Core `1..=32 B`) slug `[A-Za-z0-9._-]`. Omit only with CLI `--ecosystem` | No (RPC field) |
| `name` / `icon` | No | `1..=64 B`, no control chars or `://` (`icon` also forbids `/`, `\`, `..`) | No (local UI) |

Forbidden keys (exit code `2`): `exec`, `command`, `cmd`, `shell`, `args`, `argv`, `remote`, `url`, `uri`, `endpoint`, `profile`, `path`, `dir`, `root`, `glob`, `file`, `script`, etc.

### 2.2 Input Parsers (`format`) & Modes (`mode`)

Root input `.` passed to `jq` is always `Array<{ path: string, data: unknown }>`:

- `json`: `serde_json` root value as-is.
- `toml`: `toml_edit` (max depth `32`, rejects non-finite floats); tables→objects, datetimes→strings.
- `metadata`: RFC 822 headers before first blank line (`Key: Value`, **keys lowercased**, continuation lines ignored, duplicate keys keep first value, body discarded).
- `lines`: `str::lines()` → `string[]`.
- `batch` (default): single evaluation over all selected files (`1..=128`).
- `per_file`: evaluates one 1-element array per file, concatenating outputs; errors report 1-based `file: N`.

### 2.3 Strict Output Contract & Halting `jaq` Subset

- Must produce **exactly 1 JSON array** (`<= 128` rows, `<= 512 KiB`).
- Each element must have **exactly 3 string keys**:
  - `name`: `1..=256 B`, passes ecosystem normalization
  - `version`: `1..=128 B`, passes ecosystem normalization
  - `path`: `1..=1,024 B`, safe `$HOME`-relative POSIX path (no leading `/` or `~`, no `:`/`\`/`..`, no protected privacy dirs)
- **Limits**: rule `<= 8 KiB`, `<= 128` input files, input/serialized JSON `<= 512 KiB`, output `<= 512 KiB`, nesting `<= 32`, static build cap `128 MiB`, session CPU budget **`100 ms`**.
- **Forbidden `jaq` constructs** (`jq_forbidden_function`): `def`, `include`, `import`, `while`, `until`, `repeat`, custom `recurse/1,2`, `env`, `$ENV`, `$__loc__`, `input`, `inputs`, `debug`, `stderr`, `halt`, `halt_error`, `now`/date funcs, `combinations`, `transpose`, non-literal string repeat. `range` requires integer literals (`<= 10,000`); `reduce`/`foreach` forbid nesting and quadratic accumulators; regex uses linear `regex-automata` with literal pattern/flags.
- **Intel honesty**: `preview` always returns `risk: "unknown"`; `scan` returns explicit risk only when `intel.state == "loaded"` **and** `ecosystem_covered == true`.
- **Error codes (`rgst` exit `7`)**: `package_rule`, `metadata_pattern`, `metadata_format`, `metadata_files`, `metadata_path`, `metadata_{json,toml,header,depth}`, `jq_syntax_error` (`error_line`/`error_column`), `jq_forbidden_function`, `jq_complexity_exceeded`, `jq_input_too_large`, `jq_output_too_large`, `jq_mapping_failed`, `invalid_package_record`.

### 2.4 Validation Commands

```sh
rgst --json guard scanner validate uv-tools.json
rgst guard scanner preview cargo-installed-binaries.json --input "$HOME/.cargo/.crates.toml"
rgst guard scanner scan cargo-installed-binaries.json --input "$HOME/.cargo/.crates.toml" --json
```
