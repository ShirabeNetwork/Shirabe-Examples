#![no_std]

use core::sync::atomic::{AtomicUsize, Ordering};

const fn to_array<const N: usize>(bytes: &[u8]) -> [u8; N] {
    let mut out = [0u8; N];
    let mut i = 0;
    while i < N {
        out[i] = bytes[i];
        i += 1;
    }
    out
}

const MANIFEST_TOML: &[u8] = br#"schema = 1
name = "wasm-request-header-trace"
version = "1.0.0"
type = "http-request"
match = ["https://api.example.com/v1/*"]
grant = ["modify-request"]
timeout = "100ms"
"#;

#[cfg_attr(target_arch = "wasm32", unsafe(link_section = "kirika-manifest"))]
#[used]
static MANIFEST: [u8; MANIFEST_TOML.len()] = to_array(MANIFEST_TOML);

const MAP_HTTP_REQUEST_HEADERS: i32 = 0;
const LOG_INFO: i32 = 2;
const STATUS_OK: i32 = 0;
const ACTION_CONTINUE: i32 = 0;

#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn proxy_log(level: i32, msg_ptr: i32, msg_len: i32) -> i32;
    fn proxy_get_property(path_ptr: i32, path_len: i32, out_ptr: i32, out_len: i32) -> i32;
    fn proxy_get_header_map_value(
        map_type: i32,
        key_ptr: i32,
        key_len: i32,
        out_ptr: i32,
        out_len: i32,
    ) -> i32;
    fn proxy_add_header_map_value(
        map_type: i32,
        key_ptr: i32,
        key_len: i32,
        val_ptr: i32,
        val_len: i32,
    ) -> i32;
    fn proxy_replace_header_map_value(
        map_type: i32,
        key_ptr: i32,
        key_len: i32,
        val_ptr: i32,
        val_len: i32,
    ) -> i32;
    fn proxy_remove_header_map_value(map_type: i32, key_ptr: i32, key_len: i32) -> i32;
}

#[cfg(target_arch = "wasm32")]
unsafe extern "C" {
    static __heap_base: u8;
}

static HEAP_PTR: AtomicUsize = AtomicUsize::new(0);

#[cfg(target_arch = "wasm32")]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

#[cfg(not(target_arch = "wasm32"))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn proxy_abi_version_0_2_1() {}

/// Bump allocator invoked by the host before writing return buffers into linear
/// memory. Must never call any host import (re-entrancy traps immediately).
#[unsafe(no_mangle)]
pub extern "C" fn proxy_on_memory_allocate(size: i32) -> i32 {
    if size <= 0 {
        return 0;
    }
    let size = size as usize;
    let mut base = HEAP_PTR.load(Ordering::Relaxed);
    if base == 0 {
        #[cfg(target_arch = "wasm32")]
        {
            base = core::ptr::addr_of!(__heap_base) as usize;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            base = 65_536;
        }
    }
    let ptr = (base + 7) & !7;
    let Some(end) = ptr.checked_add(size) else {
        return 0;
    };

    #[cfg(target_arch = "wasm32")]
    {
        let cur_bytes = core::arch::wasm32::memory_size(0) << 16;
        if end > cur_bytes {
            let need_pages = (end - cur_bytes + 65_535) >> 16;
            if core::arch::wasm32::memory_grow(0, need_pages) == usize::MAX {
                return 0;
            }
        }
    }

    HEAP_PTR.store(end, Ordering::Relaxed);
    ptr as i32
}

unsafe fn read_property(path: &[u8]) -> Option<&'static [u8]> {
    let mut ptr: u32 = 0;
    let mut len: u32 = 0;
    let rc = unsafe {
        proxy_get_property(
            path.as_ptr() as i32,
            path.len() as i32,
            core::ptr::addr_of_mut!(ptr) as i32,
            core::ptr::addr_of_mut!(len) as i32,
        )
    };
    if rc == STATUS_OK && len > 0 {
        Some(unsafe { core::slice::from_raw_parts(ptr as *const u8, len as usize) })
    } else {
        None
    }
}

unsafe fn read_request_header(key: &[u8]) -> Option<&'static [u8]> {
    let mut ptr: u32 = 0;
    let mut len: u32 = 0;
    let rc = unsafe {
        proxy_get_header_map_value(
            MAP_HTTP_REQUEST_HEADERS,
            key.as_ptr() as i32,
            key.len() as i32,
            core::ptr::addr_of_mut!(ptr) as i32,
            core::ptr::addr_of_mut!(len) as i32,
        )
    };
    if rc == STATUS_OK && len > 0 {
        Some(unsafe { core::slice::from_raw_parts(ptr as *const u8, len as usize) })
    } else {
        None
    }
}

fn push_bytes(buf: &mut [u8], pos: &mut usize, src: &[u8]) {
    let avail = buf.len().saturating_sub(*pos);
    let n = src.len().min(avail);
    buf[*pos..*pos + n].copy_from_slice(&src[..n]);
    *pos += n;
}

#[unsafe(no_mangle)]
pub extern "C" fn proxy_on_request_headers(
    _context_id: i32,
    _num_headers: i32,
    _end_of_stream: i32,
) -> i32 {
    unsafe {
        let method = read_property(b"request\0method").unwrap_or(b"?");
        let url = read_property(b"request\0url").unwrap_or(b"?");
        let version = read_property(b"plugin\0version").unwrap_or(b"0.0.0");
        let ua = read_request_header(b"user-agent").unwrap_or(b"none");

        // 1. Add a trace header (preserves any existing headers with the same name).
        let trace_key = b"X-Kirika-Wasm-Trace";
        proxy_add_header_map_value(
            MAP_HTTP_REQUEST_HEADERS,
            trace_key.as_ptr() as i32,
            trace_key.len() as i32,
            version.as_ptr() as i32,
            version.len() as i32,
        );

        // 2. Replace a single-value debug header (inserts if absent).
        let client_key = b"X-Debug-Client";
        let client_val = b"kirika-wasm";
        proxy_replace_header_map_value(
            MAP_HTTP_REQUEST_HEADERS,
            client_key.as_ptr() as i32,
            client_key.len() as i32,
            client_val.as_ptr() as i32,
            client_val.len() as i32,
        );

        // 3. Remove tracking headers before forwarding upstream.
        let strip_key = b"X-Tracking-Id";
        proxy_remove_header_map_value(
            MAP_HTTP_REQUEST_HEADERS,
            strip_key.as_ptr() as i32,
            strip_key.len() as i32,
        );

        // 4. Emit a compact diagnostic log line.
        let mut line = [0u8; 512];
        let mut pos = 0;
        push_bytes(&mut line, &mut pos, b"[wasm-trace] ");
        push_bytes(&mut line, &mut pos, method);
        push_bytes(&mut line, &mut pos, b" ");
        push_bytes(&mut line, &mut pos, url);
        push_bytes(&mut line, &mut pos, b" ua=");
        push_bytes(&mut line, &mut pos, ua);
        proxy_log(LOG_INFO, line.as_ptr() as i32, pos as i32);
    }
    ACTION_CONTINUE
}

/* ============================================================================
 * Example Notes (safe to keep at the bottom; manifest lives in custom section)
 * ============================================================================
 * [EN] English
 * 1. Purpose
 *    Minimal HTTPS request-header inspector and rewriter for Kirika's WASM
 *    engine. Reads request metadata and `User-Agent`, injects
 *    `X-Kirika-Wasm-Trace`, replaces `X-Debug-Client`, removes `X-Tracking-Id`,
 *    and logs a one-line trace summary.
 *
 * 2. Host Imports & Guest Exports Used
 *    - Exports:
 *      * `memory` (via `-C link-arg=--export-memory`)
 *      * `proxy_abi_version_0_2_1`
 *      * `proxy_on_memory_allocate(size) -> ptr`
 *      * `proxy_on_request_headers(ctx, num_headers, eos) -> i32`
 *    - Imports (`env` module, Table A):
 *      * `proxy_get_property` (`request\0method`, `request\0url`, `plugin\0version`)
 *      * `proxy_get_header_map_value` (map 0 = HTTP_REQUEST_HEADERS)
 *      * `proxy_add_header_map_value`
 *      * `proxy_replace_header_map_value`
 *      * `proxy_remove_header_map_value`
 *      * `proxy_log` (level 2 = Info)
 *
 * 3. Manifest & Build Command
 *    - Embedded `kirika-manifest` custom section (`schema = 1`,
 *      `type = "http-request"`, `grant = ["modify-request"]`).
 *    - Build:
 *      rustc --edition 2024 --target wasm32-unknown-unknown --crate-type cdylib \
 *        -C opt-level=z -C link-arg=--no-entry -C link-arg=--export-memory \
 *        01-request-header-trace.rs -o 01-request-header-trace.wasm
 *
 * [ZH] 中文
 * 面向 Kirika WASM 引擎的最小 HTTPS 请求头检查与改写示例。读取请求元数据与
 * `User-Agent`，追加 `X-Kirika-Wasm-Trace`、替换 `X-Debug-Client`、移除
 * `X-Tracking-Id`，并输出单行诊断日志。清单嵌入 `kirika-manifest` 自定义段
 * （`schema = 1`、`type = "http-request"`、`grant = ["modify-request"]`）。
 *
 * [DE] Deutsch
 * Minimaler HTTPS-Request-Header-Inspektor und -Rewriter für Kirikas WASM-Engine.
 * Liest Anfragemetadaten und `User-Agent`, ergänzt `X-Kirika-Wasm-Trace`, ersetzt
 * `X-Debug-Client`, entfernt `X-Tracking-Id` und protokolliert eine Diagnosezeile.
 * Das Manifest liegt in der Custom Section `kirika-manifest` (`schema = 1`).
 * ========================================================================== */
