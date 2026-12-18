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
name = "wasm-request-shortcircuit"
version = "1.0.0"
type = "http-request"
match = ["https://api.example.com/v1/debug/*"]
connect = ["status.example.com:443"]
grant = ["modify-request"]
timeout = "100ms"
arg = [
  'mode enum(pass|mock|redirect|abort) default=mock label="Action Mode" sync=yes',
]
"#;

#[cfg_attr(target_arch = "wasm32", unsafe(link_section = "kirika-manifest"))]
#[used]
static MANIFEST: [u8; MANIFEST_TOML.len()] = to_array(MANIFEST_TOML);

const STREAM_HTTP_REQUEST: i32 = 0;
const LOG_INFO: i32 = 2;
const LOG_WARN: i32 = 3;
const STATUS_OK: i32 = 0;
const ACTION_CONTINUE: i32 = 0;

#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn proxy_log(level: i32, msg_ptr: i32, msg_len: i32) -> i32;
    fn proxy_get_current_time_nanoseconds(out_ptr: i32) -> i32;
    fn proxy_send_local_response(
        status_code: i32,
        details_ptr: i32,
        details_len: i32,
        body_ptr: i32,
        body_len: i32,
        hdrs_ptr: i32,
        hdrs_len: i32,
        grpc_status: i32,
    ) -> i32;
    fn proxy_close_stream(stream_type: i32) -> i32;
    fn kirika_arg_get(name_ptr: i32, name_len: i32, out_ptr: i32, out_len: i32) -> i32;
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

/// Encodes one `(key, value)` pair into the proxy-wasm 0.2.1 binary header map:
/// `num_pairs(u32 LE) | key_len(u32 LE) | val_len(u32 LE) | key | 0x00 | val | 0x00`.
fn encode_single_header(buf: &mut [u8], key: &[u8], val: &[u8]) -> usize {
    let needed = 4 + 8 + key.len() + 1 + val.len() + 1;
    if needed > buf.len() {
        return 0;
    }
    buf[0..4].copy_from_slice(&1u32.to_le_bytes());
    buf[4..8].copy_from_slice(&(key.len() as u32).to_le_bytes());
    buf[8..12].copy_from_slice(&(val.len() as u32).to_le_bytes());
    let mut pos = 12;
    buf[pos..pos + key.len()].copy_from_slice(key);
    pos += key.len();
    buf[pos] = 0;
    pos += 1;
    buf[pos..pos + val.len()].copy_from_slice(val);
    pos += val.len();
    buf[pos] = 0;
    pos += 1;
    pos
}

fn write_u64_decimal(buf: &mut [u8], mut n: u64) -> usize {
    let mut tmp = [0u8; 20];
    let mut len = 0;
    if n == 0 {
        tmp[0] = b'0';
        len = 1;
    } else {
        while n > 0 {
            tmp[len] = b'0' + (n % 10) as u8;
            n /= 10;
            len += 1;
        }
    }
    let count = len.min(buf.len());
    let mut i = 0;
    while i < count {
        buf[i] = tmp[len - 1 - i];
        i += 1;
    }
    count
}

fn push_bytes(buf: &mut [u8], pos: &mut usize, src: &[u8]) {
    let avail = buf.len().saturating_sub(*pos);
    let n = src.len().min(avail);
    buf[*pos..*pos + n].copy_from_slice(&src[..n]);
    *pos += n;
}

unsafe fn read_arg(name: &[u8]) -> Option<&'static [u8]> {
    let mut ptr: u32 = 0;
    let mut len: u32 = 0;
    let rc = unsafe {
        kirika_arg_get(
            name.as_ptr() as i32,
            name.len() as i32,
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

#[unsafe(no_mangle)]
pub extern "C" fn proxy_on_request_headers(
    _context_id: i32,
    _num_headers: i32,
    _end_of_stream: i32,
) -> i32 {
    unsafe {
        // kirika_arg_get returns canonical arg_schema JSON (strings/enums are quoted).
        let mode = read_arg(b"mode").unwrap_or(b"\"mock\"");

        if mode == b"\"abort\"" {
            let msg = b"[wasm-shortcircuit] aborting request stream";
            proxy_log(LOG_WARN, msg.as_ptr() as i32, msg.len() as i32);
            proxy_close_stream(STREAM_HTTP_REQUEST);
            return ACTION_CONTINUE;
        }

        if mode == b"\"redirect\"" {
            let mut hdr_buf = [0u8; 128];
            let hdr_len = encode_single_header(
                &mut hdr_buf,
                b"Location",
                b"https://status.example.com/ok",
            );
            let details = b"redirect-by-wasm";
            proxy_send_local_response(
                302,
                details.as_ptr() as i32,
                details.len() as i32,
                0,
                0,
                hdr_buf.as_ptr() as i32,
                hdr_len as i32,
                -1,
            );
            return ACTION_CONTINUE;
        }

        if mode == b"\"mock\"" {
            // Host quantizes current time to whole milliseconds (anti-Spectre).
            let mut now_ns: u64 = 0;
            proxy_get_current_time_nanoseconds(core::ptr::addr_of_mut!(now_ns) as i32);
            let now_ms = now_ns / 1_000_000;

            let mut ts = [0u8; 20];
            let ts_len = write_u64_decimal(&mut ts, now_ms);

            let mut body = [0u8; 128];
            let mut bpos = 0;
            push_bytes(&mut body, &mut bpos, b"{\"ok\":true,\"source\":\"kirika-wasm\",\"ts_ms\":");
            push_bytes(&mut body, &mut bpos, &ts[..ts_len]);
            push_bytes(&mut body, &mut bpos, b"}");

            let mut hdr_buf = [0u8; 128];
            let hdr_len = encode_single_header(
                &mut hdr_buf,
                b"Content-Type",
                b"application/json; charset=utf-8",
            );
            let details = b"mock-by-wasm";
            proxy_send_local_response(
                200,
                details.as_ptr() as i32,
                details.len() as i32,
                body.as_ptr() as i32,
                bpos as i32,
                hdr_buf.as_ptr() as i32,
                hdr_len as i32,
                -1,
            );
            let msg = b"[wasm-shortcircuit] served local 200 mock response";
            proxy_log(LOG_INFO, msg.as_ptr() as i32, msg.len() as i32);
        }
    }
    ACTION_CONTINUE
}

/* ============================================================================
 * Example Notes (safe to keep at the bottom; manifest lives in custom section)
 * ============================================================================
 * [EN] English
 * 1. Purpose
 *    Demonstrates HTTPS request short-circuiting controlled by a typed enum
 *    `@arg` (`mode = pass | mock | redirect | abort`):
 *      - mock     : Returns a local 200 JSON response with a quantized timestamp
 *      - redirect : Returns a 302 redirect (Location verified against `connect`)
 *      - abort    : Aborts the HTTP request stream via `proxy_close_stream`
 *      - pass     : Continues upstream untouched
 *
 * 2. Host Imports & Guest Exports Used
 *    - Exports: `memory`, `proxy_abi_version_0_2_1`, `proxy_on_memory_allocate`,
 *      `proxy_on_request_headers`
 *    - Imports (`env`):
 *      * `kirika_arg_get` (Table B) — reads canonical JSON of `@arg mode`
 *      * `proxy_get_current_time_nanoseconds` (Table A) — ms-quantized clock
 *      * `proxy_send_local_response` (Table A) — binary header map + body reply
 *      * `proxy_close_stream` (Table A, stream 0 = HTTP_REQUEST) — aborts flow
 *      * `proxy_log` (Table A) — Info / Warn logs
 *
 * 3. Manifest & Build Command
 *    - Embedded `kirika-manifest`: `schema = 1`, `type = "http-request"`,
 *      `grant = ["modify-request"]`, `connect = ["status.example.com:443"]`,
 *      typed `arg` array.
 *    - Build:
 *      rustc --edition 2024 --target wasm32-unknown-unknown --crate-type cdylib \
 *        -C opt-level=z -C link-arg=--no-entry -C link-arg=--export-memory \
 *        02-request-shortcircuit-mock-or-abort.rs -o 02-request-shortcircuit-mock-or-abort.wasm
 *
 * [ZH] 中文
 * 演示受强类型枚举参数 `mode`（`pass | mock | redirect | abort`）控制的 HTTPS 请求短路：
 * `mock` 返回带毫秒量化时间戳的本地 200 JSON 响应；`redirect` 返回经 `connect`
 * 校验的 302 重定向；`abort` 通过 `proxy_close_stream` 中止请求流；`pass` 原样放行。
 *
 * [DE] Deutsch
 * Zeigt HTTPS-Anfrage-Kurzschlusssteuerung über das typisierte Enum-Argument `mode`
 * (`pass | mock | redirect | abort`): `mock` liefert eine lokale 200-JSON-Antwort
 * mit ms-quantisiertem Zeitstempel; `redirect` sendet 302 (geprüft gegen `connect`);
 * `abort` beendet den Stream via `proxy_close_stream`; `pass` leitet unverändert weiter.
 * ========================================================================== */
