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
name = "wasm-request-sideband-probe"
version = "1.0.0"
type = "http-request"
match = ["https://api.example.com/v1/critical/*"]
connect = ["collector.example.com:443"]
grant = ["http-client", "notification", "modify-request"]
timeout = "1s"
"#;

#[cfg_attr(target_arch = "wasm32", unsafe(link_section = "kirika-manifest"))]
#[used]
static MANIFEST: [u8; MANIFEST_TOML.len()] = to_array(MANIFEST_TOML);

const MAP_HTTP_REQUEST_HEADERS: i32 = 0;
const BUF_HTTP_CALL_RESPONSE_BODY: i32 = 4;
const LOG_INFO: i32 = 2;
const LOG_WARN: i32 = 3;
const STATUS_OK: i32 = 0;
const ACTION_CONTINUE: i32 = 0;

#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn proxy_log(level: i32, msg_ptr: i32, msg_len: i32) -> i32;
    fn proxy_get_buffer_bytes(
        buf_type: i32,
        start: i32,
        max_size: i32,
        out_ptr: i32,
        out_len: i32,
    ) -> i32;
    fn proxy_replace_header_map_value(
        map_type: i32,
        key_ptr: i32,
        key_len: i32,
        val_ptr: i32,
        val_len: i32,
    ) -> i32;
    fn kirika_http_fetch(
        req_ptr: i32,
        req_len: i32,
        out_ptr: i32,
        out_len: i32,
    ) -> i32;
    fn kirika_notify(
        title_ptr: i32,
        title_len: i32,
        sub_ptr: i32,
        sub_len: i32,
        body_ptr: i32,
        body_len: i32,
        url_ptr: i32,
        url_len: i32,
    ) -> i32;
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

fn contains_subslice(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || needle.len() > haystack.len() {
        return false;
    }
    let mut i = 0;
    while i + needle.len() <= haystack.len() {
        if &haystack[i..i + needle.len()] == needle {
            return true;
        }
        i += 1;
    }
    false
}

#[unsafe(no_mangle)]
pub extern "C" fn proxy_on_request_headers(
    _context_id: i32,
    _num_headers: i32,
    _end_of_stream: i32,
) -> i32 {
    unsafe {
        // 1. Issue a synchronous sideband HTTP request allowed by `connect`.
        //    Unknown JSON keys fail closed with PARSE_FAILURE (4).
        let fetch_req = br#"{"method":"GET","url":"https://collector.example.com/health","headers":[["Accept","application/json"]],"timeout_ms":800,"auto_redirect":false}"#;
        let mut resp_ptr: u32 = 0;
        let mut resp_len: u32 = 0;
        let rc = kirika_http_fetch(
            fetch_req.as_ptr() as i32,
            fetch_req.len() as i32,
            core::ptr::addr_of_mut!(resp_ptr) as i32,
            core::ptr::addr_of_mut!(resp_len) as i32,
        );

        let healthy = if rc == STATUS_OK && resp_len > 0 {
            let envelope = core::slice::from_raw_parts(resp_ptr as *const u8, resp_len as usize);
            // Response envelope JSON contains `"status":200` (and caches raw body in buf 4).
            contains_subslice(envelope, b"\"status\":200")
        } else {
            false
        };

        // 2. Optionally inspect the cached HTTP_CALL_RESPONSE_BODY (buf_type = 4).
        let mut body_ptr: u32 = 0;
        let mut body_len: u32 = 0;
        let _ = proxy_get_buffer_bytes(
            BUF_HTTP_CALL_RESPONSE_BODY,
            0,
            1024,
            core::ptr::addr_of_mut!(body_ptr) as i32,
            core::ptr::addr_of_mut!(body_len) as i32,
        );

        // 3. Tag the outgoing HTTPS request and notify on probe failure.
        let hdr_key = b"X-Sideband-Health";
        if healthy {
            let val = b"ok";
            proxy_replace_header_map_value(
                MAP_HTTP_REQUEST_HEADERS,
                hdr_key.as_ptr() as i32,
                hdr_key.len() as i32,
                val.as_ptr() as i32,
                val.len() as i32,
            );
            let msg = b"[wasm-sideband] collector healthy; tagged request";
            proxy_log(LOG_INFO, msg.as_ptr() as i32, msg.len() as i32);
        } else {
            let val = b"degraded";
            proxy_replace_header_map_value(
                MAP_HTTP_REQUEST_HEADERS,
                hdr_key.as_ptr() as i32,
                hdr_key.len() as i32,
                val.as_ptr() as i32,
                val.len() as i32,
            );
            let title = b"Sideband Probe Degraded";
            let sub = b"collector.example.com";
            let body = b"Health probe returned non-200 or timed out during HTTPS debug";
            let url = b"https://collector.example.com/health";
            kirika_notify(
                title.as_ptr() as i32,
                title.len() as i32,
                sub.as_ptr() as i32,
                sub.len() as i32,
                body.as_ptr() as i32,
                body.len() as i32,
                url.as_ptr() as i32,
                url.len() as i32,
            );
            let msg = b"[wasm-sideband] collector degraded; sent OS notification";
            proxy_log(LOG_WARN, msg.as_ptr() as i32, msg.len() as i32);
        }
    }

    ACTION_CONTINUE
}

/* ============================================================================
 * Example Notes (safe to keep at the bottom; manifest lives in custom section)
 * ============================================================================
 * [EN] English
 * 1. Purpose
 *    Demonstrates synchronous sideband HTTP probing (`kirika_http_fetch`) from
 *    an HTTPS request hook, reading the cached call response buffer, tagging
 *    the original request with `X-Sideband-Health`, and emitting an OS desktop
 *    notification (`kirika_notify`) if the sideband collector is unhealthy.
 *
 * 2. Host Imports & Guest Exports Used
 *    - Exports: `memory`, `proxy_abi_version_0_2_1`, `proxy_on_memory_allocate`,
 *      `proxy_on_request_headers`
 *    - Imports (`env`):
 *      * `kirika_http_fetch` (Table B: requires `http-client` + non-empty `connect`;
 *        CPU timer pauses while waiting on network I/O; wall budget still applies)
 *      * `proxy_get_buffer_bytes` (Table A: buf 4 = HTTP_CALL_RESPONSE_BODY)
 *      * `proxy_replace_header_map_value` (Table A: map 0 = HTTP_REQUEST_HEADERS)
 *      * `kirika_notify` (Table B: requires `notification`, http(s) URL only)
 *      * `proxy_log`
 *
 * 3. Manifest & Build Command
 *    - Embedded `kirika-manifest`: `schema = 1`, `type = "http-request"`,
 *      `connect = ["collector.example.com:443"]`,
 *      `grant = ["http-client", "notification", "modify-request"]`.
 *    - Build:
 *      rustc --edition 2024 --target wasm32-unknown-unknown --crate-type cdylib \
 *        -C opt-level=z -C link-arg=--no-entry -C link-arg=--export-memory \
 *        05-request-sideband-fetch-and-notify.rs -o 05-request-sideband-fetch-and-notify.wasm
 *
 * [ZH] 中文
 * 演示在 HTTPS 请求钩子中发起同步旁路 HTTP 探测（`kirika_http_fetch`，需
 * `http-client` 与非空 `connect` 白名单），读取缓存的响应体缓冲（buf 4），
 * 为原请求打上 `X-Sideband-Health` 标签，并在探测失败时调用 `kirika_notify` 发送系统通知。
 *
 * [DE] Deutsch
 * Demonstriert synchrone Sideband-HTTP-Abfragen (`kirika_http_fetch`, erfordert
 * `http-client` und `connect`-Allowlist) aus einem HTTPS-Request-Hook. Liest den
 * zwischengespeicherten Antwortpuffer (buf 4), markiert die Anfrage mit
 * `X-Sideband-Health` und sendet bei Fehlern eine Systembenachrichtigung (`kirika_notify`).
 * ========================================================================== */
