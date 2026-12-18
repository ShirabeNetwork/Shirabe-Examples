# Kirika WASM HTTPS Debugging Examples / WASM 调试插件示例 / WASM-Beispiele

---

## English (EN)

Standalone `#![no_std]` Rust (`wasm32-unknown-unknown`) plugins targeting Kirika's frozen 22-entry `"env"` host ABI (`proxy-wasm 0.2.1` core subset + `kirika_*` extensions) with embedded `kirika-manifest` UTF-8 TOML custom sections (`schema = 1`).

| File | `type` | Callbacks | Key Host Imports & Capabilities |
| :--- | :--- | :--- | :--- |
| `01-request-header-trace.rs` | `http-request` | `proxy_on_request_headers` | `proxy_get_property`, `proxy_{get,add,replace,remove}_header_map_value`, `proxy_log` (`modify-request`) |
| `02-request-shortcircuit-mock-or-abort.rs` | `http-request` | `proxy_on_request_headers` | `kirika_arg_get`, `proxy_get_current_time_nanoseconds`, `proxy_send_local_response`, `proxy_close_stream` (`modify-request` + `connect`) |
| `03-response-body-hash-and-rewrite.rs` | `http-response` | `proxy_on_response_body` | `proxy_get_property`, `proxy_get_buffer_bytes`, `kirika_hash` (SHA-256), `proxy_replace_header_map_value`, `proxy_set_buffer_bytes` (`modify-response` + `max-size`) |
| `04-response-decompress-and-inspect.rs` | `http-response` | `proxy_on_response_body` | Read-only (no `modify-response`): `proxy_get_buffer_bytes`, `proxy_get_header_map_value`, `kirika_decompress`, `kirika_hash`, `kirika_kv_{get,set}` (`persistent-store`) |
| `05-request-sideband-fetch-and-notify.rs` | `http-request` | `proxy_on_request_headers` | `kirika_http_fetch` (`http-client` + `connect`), `proxy_get_buffer_bytes` (`HTTP_CALL_RESPONSE_BODY`), `proxy_replace_header_map_value`, `kirika_notify` (`notification`) |

### Build Instructions

```bash
rustup target add wasm32-unknown-unknown
rustc --edition 2024 --target wasm32-unknown-unknown --crate-type cdylib \
  -C opt-level=z -C link-arg=--no-entry -C link-arg=--export-memory \
  01-request-header-trace.rs -o 01-request-header-trace.wasm
```

### Runtime Notes
- **Required exports**: `memory`, `proxy_abi_version_0_2_1`, `proxy_on_memory_allocate(size: i32) -> i32`, plus at least one HTTP phase callback matching `type`.
- **No re-entrancy**: `proxy_on_memory_allocate` must never call any `"env"` host import (traps immediately).
- **No WASI / Component Model**: Only Core WebAssembly modules importing solely from `"env"` are accepted.
- **macOS runtime**: Runs via Wasmtime's zero-JIT `Pulley` backend on macOS (Hardened Runtime compatible) and `Cranelift`/`Pulley` on Linux and Windows.

---

## 中文 (ZH)

独立的 `#![no_std]` Rust（`wasm32-unknown-unknown`）WASM 插件示例，面向 Kirika 冻结的 22 项 `"env"` 宿主 ABI（`proxy-wasm 0.2.1` 核心子集 + `kirika_*` 扩展），并通过 `kirika-manifest` 自定义段嵌入 UTF-8 TOML 清单（`schema = 1`）。

| 文件 | `type` | 回调导出 | 主要宿主导入与权限 |
| :--- | :--- | :--- | :--- |
| `01-request-header-trace.rs` | `http-request` | `proxy_on_request_headers` | `proxy_get_property`、`proxy_{get,add,replace,remove}_header_map_value`、`proxy_log`（`modify-request`） |
| `02-request-shortcircuit-mock-or-abort.rs` | `http-request` | `proxy_on_request_headers` | `kirika_arg_get`、`proxy_get_current_time_nanoseconds`、`proxy_send_local_response`、`proxy_close_stream`（`modify-request` + `connect`） |
| `03-response-body-hash-and-rewrite.rs` | `http-response` | `proxy_on_response_body` | `proxy_get_property`、`proxy_get_buffer_bytes`、`kirika_hash`、`proxy_replace_header_map_value`、`proxy_set_buffer_bytes`（`modify-response` + `max-size`） |
| `04-response-decompress-and-inspect.rs` | `http-response` | `proxy_on_response_body` | 只读检查（无 `modify-response`）：`kirika_decompress`（gzip/deflate/br/zstd）、`kirika_hash`、`kirika_kv_{get,set}`（`persistent-store`） |
| `05-request-sideband-fetch-and-notify.rs` | `http-request` | `proxy_on_request_headers` | `kirika_http_fetch`（`http-client` + `connect`）、`proxy_get_buffer_bytes`（buf 4）、`kirika_notify`（`notification`） |

### 运行时注意事项
- **必需导出**：`memory`、`proxy_abi_version_0_2_1`、`proxy_on_memory_allocate(size: i32) -> i32`，以及至少一个与 `type` 匹配的 HTTP 阶段回调。
- **禁止重入**：`proxy_on_memory_allocate` 内严禁调用任何 `"env"` 宿主导入，否则立即 trap。
- **不支持 WASI / Component Model**：仅接受只从 `"env"` 导入的 Core WebAssembly 模块。
- **自定义段名提示**：MITM 调试插件使用 `kirika-manifest`；Guard Charm 请使用 `kirika-charm`（切勿混用）。

---

## Deutsch (DE)

Eigenständige `#![no_std]`-Rust-Plugins (`wasm32-unknown-unknown`) für Kirikas eingefrorene 22-Einträge-`"env"`-Host-ABI (`proxy-wasm 0.2.1` + `kirika_*`-Erweiterungen) mit eingebetteter `kirika-manifest`-Custom-Section (`schema = 1`, UTF-8-TOML).

| Datei | `type` | Callback | Wichtige Host-Importe & Rechte |
| :--- | :--- | :--- | :--- |
| `01-request-header-trace.rs` | `http-request` | `proxy_on_request_headers` | `proxy_get_property`, `proxy_{get,add,replace,remove}_header_map_value`, `proxy_log` (`modify-request`) |
| `02-request-shortcircuit-mock-or-abort.rs` | `http-request` | `proxy_on_request_headers` | `kirika_arg_get`, `proxy_get_current_time_nanoseconds`, `proxy_send_local_response`, `proxy_close_stream` (`modify-request` + `connect`) |
| `03-response-body-hash-and-rewrite.rs` | `http-response` | `proxy_on_response_body` | `proxy_get_property`, `proxy_get_buffer_bytes`, `kirika_hash`, `proxy_replace_header_map_value`, `proxy_set_buffer_bytes` (`modify-response` + `max-size`) |
| `04-response-decompress-and-inspect.rs` | `http-response` | `proxy_on_response_body` | Nur-Lese-Prüfung (ohne `modify-response`): `kirika_decompress`, `kirika_hash`, `kirika_kv_{get,set}` (`persistent-store`) |
| `05-request-sideband-fetch-and-notify.rs` | `http-request` | `proxy_on_request_headers` | `kirika_http_fetch` (`http-client` + `connect`), `proxy_get_buffer_bytes` (buf 4), `kirika_notify` (`notification`) |

### Laufzeithinweise
- **Pflicht-Exporte**: `memory`, `proxy_abi_version_0_2_1`, `proxy_on_memory_allocate(size: i32) -> i32` sowie mindestens ein passender HTTP-Phasen-Callback.
- **Keine Re-Entranz**: `proxy_on_memory_allocate` darf niemals Host-Importe aus `"env"` aufrufen.
- **Kein WASI / Component Model**: Es werden ausschließlich Core-WebAssembly-Module akzeptiert, die nur aus `"env"` importieren.
- **macOS-Laufzeit**: Nutzt Wasmtimes Zero-JIT-`Pulley`-Backend unter macOS (Hardened-Runtime-kompatibel) sowie `Cranelift`/`Pulley` unter Linux und Windows.
