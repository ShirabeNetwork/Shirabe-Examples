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
name = "wasm-response-body-hash-rewrite"
version = "1.0.0"
type = "http-response"
match = ["https://api.example.com/v1/export*"]
grant = ["modify-response"]
max-size = 1048576
timeout = "150ms"
"#;

#[cfg_attr(target_arch = "wasm32", unsafe(link_section = "kirika-manifest"))]
#[used]
static MANIFEST: [u8; MANIFEST_TOML.len()] = to_array(MANIFEST_TOML);

const BUF_HTTP_RESPONSE_BODY: i32 = 1;
const MAP_HTTP_RESPONSE_HEADERS: i32 = 2;
const HASH_SHA256: i32 = 0;
const LOG_INFO: i32 = 2;
const STATUS_OK: i32 = 0;
const ACTION_CONTINUE: i32 = 0;

#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn proxy_log(level: i32, msg_ptr: i32, msg_len: i32) -> i32;
    fn proxy_get_property(path_ptr: i32, path_len: i32, out_ptr: i32, out_len: i32) -> i32;
    fn proxy_get_buffer_bytes(
        buf_type: i32,
        start: i32,
        max_size: i32,
        out_ptr: i32,
        out_len: i32,
    ) -> i32;
    fn proxy_set_buffer_bytes(
        buf_type: i32,
        start: i32,
        size: i32,
        buf_ptr: i32,
        buf_len: i32,
    ) -> i32;
    fn proxy_replace_header_map_value(
        map_type: i32,
        key_ptr: i32,
        key_len: i32,
        val_ptr: i32,
        val_len: i32,
    ) -> i32;
    fn kirika_hash(
        alg_id: i32,
        in_ptr: i32,
        in_len: i32,
        out_ptr: i32,
        out_len: i32,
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

fn hex_encode_32(digest: &[u8], out: &mut [u8; 64]) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut i = 0;
    while i < 32 && i < digest.len() {
        let b = digest[i];
        out[i * 2] = HEX[(b >> 4) as usize];
        out[i * 2 + 1] = HEX[(b & 0x0f) as usize];
        i += 1;
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn proxy_on_response_body(
    _context_id: i32,
    body_size: i32,
    end_of_stream: i32,
) -> i32 {
    if end_of_stream == 0 || body_size <= 0 {
        return ACTION_CONTINUE;
    }

    unsafe {
        // 1. Only inspect 200 OK responses.
        let mut code_ptr: u32 = 0;
        let mut code_len: u32 = 0;
        let code_path = b"response\0code";
        let rc = proxy_get_property(
            code_path.as_ptr() as i32,
            code_path.len() as i32,
            core::ptr::addr_of_mut!(code_ptr) as i32,
            core::ptr::addr_of_mut!(code_len) as i32,
        );
        if rc != STATUS_OK {
            return ACTION_CONTINUE;
        }
        let code = core::slice::from_raw_parts(code_ptr as *const u8, code_len as usize);
        if code != b"200" {
            return ACTION_CONTINUE;
        }

        // 2. Read the buffered HTTPS response body into linear memory.
        let mut body_ptr: u32 = 0;
        let mut body_len: u32 = 0;
        let rc = proxy_get_buffer_bytes(
            BUF_HTTP_RESPONSE_BODY,
            0,
            body_size,
            core::ptr::addr_of_mut!(body_ptr) as i32,
            core::ptr::addr_of_mut!(body_len) as i32,
        );
        if rc != STATUS_OK || body_len == 0 {
            return ACTION_CONTINUE;
        }

        // 3. Compute raw 32-byte SHA-256 via host crypto and attach as a header.
        let mut hash_ptr: u32 = 0;
        let mut hash_len: u32 = 0;
        if kirika_hash(
            HASH_SHA256,
            body_ptr as i32,
            body_len as i32,
            core::ptr::addr_of_mut!(hash_ptr) as i32,
            core::ptr::addr_of_mut!(hash_len) as i32,
        ) == STATUS_OK
            && hash_len == 32
        {
            let digest = core::slice::from_raw_parts(hash_ptr as *const u8, 32);
            let mut hex = [0u8; 64];
            hex_encode_32(digest, &mut hex);
            let key = b"X-Kirika-Body-Sha256";
            proxy_replace_header_map_value(
                MAP_HTTP_RESPONSE_HEADERS,
                key.as_ptr() as i32,
                key.len() as i32,
                hex.as_ptr() as i32,
                hex.len() as i32,
            );
        }

        // 4. Prepend a debug comment line at offset 0 (size = 0 inserts without overwriting).
        //    The host updates Content-Length automatically upon commit.
        let prefix = b"# inspected-by: wasm-response-body-hash-rewrite\n";
        proxy_set_buffer_bytes(
            BUF_HTTP_RESPONSE_BODY,
            0,
            0,
            prefix.as_ptr() as i32,
            prefix.len() as i32,
        );

        let msg = b"[wasm-body-hash] hashed response body and prepended debug marker";
        proxy_log(LOG_INFO, msg.as_ptr() as i32, msg.len() as i32);
    }

    ACTION_CONTINUE
}

/* ============================================================================
 * Example Notes (safe to keep at the bottom; manifest lives in custom section)
 * ============================================================================
 * [EN] English
 * 1. Purpose
 *    Runs during the http-response body phase (`max-size = 1048576`) for 200 OK
 *    responses. Reads the buffered response body, computes its SHA-256 digest
 *    via the host crypto helper, writes `X-Kirika-Body-Sha256`, and prepends a
 *    plain-text debug marker line using `proxy_set_buffer_bytes(start=0, size=0)`.
 *
 * 2. Host Imports & Guest Exports Used
 *    - Exports: `memory`, `proxy_abi_version_0_2_1`, `proxy_on_memory_allocate`,
 *      `proxy_on_response_body(ctx, body_size, eos) -> i32`
 *    - Imports (`env`):
 *      * `proxy_get_property` (`response\0code`)
 *      * `proxy_get_buffer_bytes` (buf 1 = HTTP_RESPONSE_BODY)
 *      * `kirika_hash` (alg 0 = SHA-256, returns 32 raw bytes)
 *      * `proxy_replace_header_map_value` (map 2 = HTTP_RESPONSE_HEADERS)
 *      * `proxy_set_buffer_bytes` (in-place range replacement; host fixes Content-Length)
 *      * `proxy_log`
 *
 * 3. Manifest & Build Command
 *    - Embedded `kirika-manifest`: `schema = 1`, `type = "http-response"`,
 *      `grant = ["modify-response"]`, `max-size = 1048576`.
 *      Note: if the target response has an HTML/JS Content-Type, you must also
 *      declare `modify-html-script` and `[grant-reasons]`.
 *    - Build:
 *      rustc --edition 2024 --target wasm32-unknown-unknown --crate-type cdylib \
 *        -C opt-level=z -C link-arg=--no-entry -C link-arg=--export-memory \
 *        03-response-body-hash-and-rewrite.rs -o 03-response-body-hash-and-rewrite.wasm
 *
 * [ZH] 中文
 * 在 `http-response` 响应体阶段（`max-size = 1048576`）检查 200 OK 响应，读取
 * 缓冲响应体后调用 `kirika_hash` 计算 SHA-256 并写入 `X-Kirika-Body-Sha256` 头，
 * 再使用 `proxy_set_buffer_bytes(start=0, size=0)` 在头部插入纯文本调试标记行
 * （宿主会自动更新 `Content-Length`）。若目标为 HTML/JS，须额外声明 `modify-html-script`。
 *
 * [DE] Deutsch
 * Läuft in der `http-response`-Body-Phase (`max-size = 1048576`) für 200-OK-Antworten.
 * Liest den gepufferten Body, berechnet SHA-256 über `kirika_hash`, setzt den Header
 * `X-Kirika-Body-Sha256` und stellt per `proxy_set_buffer_bytes(0, 0)` eine
 * Debug-Zeile voran (der Host aktualisiert `Content-Length` automatisch).
 * ========================================================================== */
