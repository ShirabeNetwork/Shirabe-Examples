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
name = "wasm-response-decompress-inspect"
version = "1.0.0"
type = "http-response"
match = ["https://api.example.com/v2/*"]
grant = ["persistent-store"]
max-size = 1048576
timeout = "200ms"
"#;

#[cfg_attr(target_arch = "wasm32", unsafe(link_section = "kirika-manifest"))]
#[used]
static MANIFEST: [u8; MANIFEST_TOML.len()] = to_array(MANIFEST_TOML);

const BUF_HTTP_RESPONSE_BODY: i32 = 1;
const MAP_HTTP_RESPONSE_HEADERS: i32 = 2;
const CODING_GZIP: i32 = 0;
const CODING_DEFLATE: i32 = 1;
const CODING_BROTLI: i32 = 2;
const CODING_ZSTD: i32 = 3;
const HASH_SHA256: i32 = 0;
const LOG_INFO: i32 = 2;
const STATUS_OK: i32 = 0;
const ACTION_CONTINUE: i32 = 0;

#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn proxy_log(level: i32, msg_ptr: i32, msg_len: i32) -> i32;
    fn proxy_get_header_map_value(
        map_type: i32,
        key_ptr: i32,
        key_len: i32,
        out_ptr: i32,
        out_len: i32,
    ) -> i32;
    fn proxy_get_buffer_bytes(
        buf_type: i32,
        start: i32,
        max_size: i32,
        out_ptr: i32,
        out_len: i32,
    ) -> i32;
    fn kirika_decompress(
        coding_id: i32,
        in_ptr: i32,
        in_len: i32,
        out_ptr: i32,
        out_len: i32,
    ) -> i32;
    fn kirika_hash(
        alg_id: i32,
        in_ptr: i32,
        in_len: i32,
        out_ptr: i32,
        out_len: i32,
    ) -> i32;
    fn kirika_kv_get(key_ptr: i32, key_len: i32, out_ptr: i32, out_len: i32) -> i32;
    fn kirika_kv_set(key_ptr: i32, key_len: i32, val_ptr: i32, val_len: i32) -> i32;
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

fn detect_coding(encoding: &[u8]) -> Option<i32> {
    if encoding.eq_ignore_ascii_case(b"gzip") {
        Some(CODING_GZIP)
    } else if encoding.eq_ignore_ascii_case(b"deflate") {
        Some(CODING_DEFLATE)
    } else if encoding.eq_ignore_ascii_case(b"br") {
        Some(CODING_BROTLI)
    } else if encoding.eq_ignore_ascii_case(b"zstd") {
        Some(CODING_ZSTD)
    } else {
        None
    }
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

fn push_bytes(buf: &mut [u8], pos: &mut usize, src: &[u8]) {
    let avail = buf.len().saturating_sub(*pos);
    let n = src.len().min(avail);
    buf[*pos..*pos + n].copy_from_slice(&src[..n]);
    *pos += n;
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
        // 1. Read the buffered response body (read-only inspection; no modify-response grant).
        let mut raw_ptr: u32 = 0;
        let mut raw_len: u32 = 0;
        if proxy_get_buffer_bytes(
            BUF_HTTP_RESPONSE_BODY,
            0,
            body_size,
            core::ptr::addr_of_mut!(raw_ptr) as i32,
            core::ptr::addr_of_mut!(raw_len) as i32,
        ) != STATUS_OK
            || raw_len == 0
        {
            return ACTION_CONTINUE;
        }

        // 2. Check Content-Encoding and decompress via host bomb-capped decoder if compressed.
        let mut plain_ptr = raw_ptr;
        let mut plain_len = raw_len;

        let ce_key = b"content-encoding";
        let mut ce_ptr: u32 = 0;
        let mut ce_len: u32 = 0;
        if proxy_get_header_map_value(
            MAP_HTTP_RESPONSE_HEADERS,
            ce_key.as_ptr() as i32,
            ce_key.len() as i32,
            core::ptr::addr_of_mut!(ce_ptr) as i32,
            core::ptr::addr_of_mut!(ce_len) as i32,
        ) == STATUS_OK
            && ce_len > 0
        {
            let encoding = core::slice::from_raw_parts(ce_ptr as *const u8, ce_len as usize);
            if let Some(coding_id) = detect_coding(encoding) {
                let mut dec_ptr: u32 = 0;
                let mut dec_len: u32 = 0;
                if kirika_decompress(
                    coding_id,
                    raw_ptr as i32,
                    raw_len as i32,
                    core::ptr::addr_of_mut!(dec_ptr) as i32,
                    core::ptr::addr_of_mut!(dec_len) as i32,
                ) == STATUS_OK
                    && dec_len > 0
                {
                    plain_ptr = dec_ptr;
                    plain_len = dec_len;
                }
            }
        }

        // 3. Hash the plaintext response and compare against the last stored digest in KV.
        let mut hash_ptr: u32 = 0;
        let mut hash_len: u32 = 0;
        if kirika_hash(
            HASH_SHA256,
            plain_ptr as i32,
            plain_len as i32,
            core::ptr::addr_of_mut!(hash_ptr) as i32,
            core::ptr::addr_of_mut!(hash_len) as i32,
        ) == STATUS_OK
            && hash_len == 32
        {
            let digest = core::slice::from_raw_parts(hash_ptr as *const u8, 32);
            let mut hex = [0u8; 64];
            hex_encode_32(digest, &mut hex);

            let kv_key = b"last_plain_sha256";
            let mut prev_ptr: u32 = 0;
            let mut prev_len: u32 = 0;
            let changed = if kirika_kv_get(
                kv_key.as_ptr() as i32,
                kv_key.len() as i32,
                core::ptr::addr_of_mut!(prev_ptr) as i32,
                core::ptr::addr_of_mut!(prev_len) as i32,
            ) == STATUS_OK
                && prev_len == 64
            {
                let prev = core::slice::from_raw_parts(prev_ptr as *const u8, 64);
                prev != &hex[..]
            } else {
                true
            };

            if changed {
                kirika_kv_set(
                    kv_key.as_ptr() as i32,
                    kv_key.len() as i32,
                    hex.as_ptr() as i32,
                    hex.len() as i32,
                );
                let mut line = [0u8; 160];
                let mut pos = 0;
                push_bytes(&mut line, &mut pos, b"[wasm-inspect] payload changed sha256=");
                push_bytes(&mut line, &mut pos, &hex[..16]);
                proxy_log(LOG_INFO, line.as_ptr() as i32, pos as i32);
            }
        }
    }

    ACTION_CONTINUE
}

/* ============================================================================
 * Example Notes (safe to keep at the bottom; manifest lives in custom section)
 * ============================================================================
 * [EN] English
 * 1. Purpose
 *    Read-only HTTPS response observer (does NOT declare `modify-response`).
 *    Checks `Content-Encoding`, decompresses gzip/deflate/br/zstd payloads
 *    using the host bomb-protected decoder, hashes the plaintext bytes, and
 *    persists the latest digest in plugin-private KV to log when the response
 *    payload changes across requests.
 *
 * 2. Host Imports & Guest Exports Used
 *    - Exports: `memory`, `proxy_abi_version_0_2_1`, `proxy_on_memory_allocate`,
 *      `proxy_on_response_body`
 *    - Imports (`env`):
 *      * `proxy_get_buffer_bytes` (buf 1 = HTTP_RESPONSE_BODY)
 *      * `proxy_get_header_map_value` (map 2 = HTTP_RESPONSE_HEADERS)
 *      * `kirika_decompress` (Table B: 0=gzip, 1=deflate, 2=br, 3=zstd;
 *        output capped at min(@max-size, 8 MiB))
 *      * `kirika_hash` (Table B: alg 0 = SHA-256)
 *      * `kirika_kv_get` / `kirika_kv_set` (Table B, requires `persistent-store`)
 *      * `proxy_log`
 *
 * 3. Manifest & Build Command
 *    - Embedded `kirika-manifest`: `schema = 1`, `type = "http-response"`,
 *      `grant = ["persistent-store"]`, `max-size = 1048576`.
 *    - Build:
 *      rustc --edition 2024 --target wasm32-unknown-unknown --crate-type cdylib \
 *        -C opt-level=z -C link-arg=--no-entry -C link-arg=--export-memory \
 *        04-response-decompress-and-inspect.rs -o 04-response-decompress-and-inspect.wasm
 *
 * [ZH] 中文
 * 只读 HTTPS 响应观察器（不声明 `modify-response`）。检查 `Content-Encoding`，
 * 调用宿主防炸弹解压器 `kirika_decompress` 解压 gzip/deflate/br/zstd 载荷，计算
 * 明文 SHA-256 摘要并写入插件私有 KV（`persistent-store`），仅在响应内容变更时记录日志。
 *
 * [DE] Deutsch
 * Nur-Lese-HTTPS-Antwortbeobachter (ohne `modify-response`). Prüft `Content-Encoding`,
 * entpackt gzip/deflate/br/zstd über den bombenbegrenzten Host-Decoder
 * `kirika_decompress`, hasht den Klartext und speichert den Digest im privaten
 * KV-Speicher (`persistent-store`), um Inhaltsänderungen zu protokollieren.
 * ========================================================================== */
