// ==KirikaScript==
// @name         response-html-banner-and-bytes
// @version      1.0.0
// @type         http-response
// @match        https://docs.example.com/*
// @grant        modify-response
// @grant        modify-html-script
// @grant-reason modify-html-script Injects a read-only local debug banner into HTML pages during HTTPS inspection
// @max-size     1048576
// @timeout      400ms
// @arg          banner_text string default="Kirika HTTPS Debug Active" label="Banner Text" sync=yes
// ==/KirikaScript==

function getHeaderCI(headers, name) {
  const lower = name.toLowerCase();
  for (const key of Object.keys(headers)) {
    if (key.toLowerCase() === lower) {
      return headers[key];
    }
  }
  return '';
}

function escapeHtml(text) {
  return String(text)
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
    .replaceAll("'", '&#39;');
}

const contentType = getHeaderCI($response.headers, 'content-type').toLowerCase();
if ($response.status !== 200 || !contentType.includes('text/html')) {
  $done();
} else {
  // $response.bodyBytes is a zero-copy immutable ArrayBuffer view of raw bytes.
  const rawView = new Uint8Array($response.bodyBytes);
  const sha = $crypto.sha256(rawView);
  const html = new TextDecoder('utf-8').decode(rawView);

  const banner = `<div data-kirika-debug="1" style="padding:6px 12px;background:#111;color:#f5c542;font:12px/1.4 monospace">${escapeHtml($argument.banner_text)} (${rawView.byteLength} B)</div>`;
  const updatedHtml = /<body\b[^>]*>/i.test(html)
    ? html.replace(/<body\b[^>]*>/i, (match) => `${match}${banner}`)
    : `${banner}${html}`;

  const outBytes = new TextEncoder().encode(updatedHtml);
  const headers = $response.headers;
  headers['X-Kirika-Orig-Sha256'] = sha;

  console.info(
    `[${$script.name}] injected debug banner into ${$request.url} (${rawView.byteLength} -> ${outBytes.byteLength} bytes)`
  );
  $done({ headers, bodyBytes: outBytes });
}

/* ============================================================================
 * Example Notes (placed at the bottom so the top manifest stays intact)
 * ============================================================================
 * [EN] English
 * 1. Purpose
 *    Demonstrates rewriting a `text/html` HTTPS response using raw byte APIs
 *    (`$response.bodyBytes` + `$done({ bodyBytes })`) together with the
 *    high-risk `modify-html-script` grant and its mandatory `@grant-reason`.
 *    Hashes the original response bytes, safely HTML-escapes the configured
 *    banner label, injects a read-only debug bar right after `<body>`, and
 *    returns UTF-8 encoded `Uint8Array` bytes.
 *
 * 2. Host APIs Used
 *    - $response.status / $response.headers : Inspects status and Content-Type
 *    - $response.bodyBytes                  : Zero-copy immutable ArrayBuffer
 *    - $crypto.sha256(Uint8Array)           : Hashes raw response bytes
 *    - TextDecoder / TextEncoder            : Decodes/encodes UTF-8 byte arrays
 *    - $argument.banner_text                : Typed string configuration arg
 *    - $request.url / $script.name / console.info : Logging context
 *    - $done() / $done({ headers, bodyBytes }) : Passthrough or binary rewrite
 *
 * 3. Manifest Grants & Constraints
 *    - @type http-response + @match : Scoped to https://docs.example.com/*
 *    - @grant modify-response       : Required for response header/body edits
 *    - @grant modify-html-script    : Required whenever rewriting text/html or JS
 *    - @grant-reason modify-html-script ... : Mandatory explanation for high-risk grant
 *    - @max-size 1048576 / @timeout 400ms   : Body buffering & execution caps
 *
 * [ZH] 中文
 * 1. 用途
 *    演示使用原始字节 API（`$response.bodyBytes` 与 `$done({ bodyBytes })`）改写
 *    `text/html` HTTPS 响应，同时展示高危权限 `modify-html-script` 及其必填的
 *    `@grant-reason`。脚本对原始字节计算 SHA-256，对横幅文本做 HTML 转义后注入
 *    `<body>` 之后，并以 UTF-8 `Uint8Array` 返回。
 *
 * 2. 权限与约束
 *    - `@grant modify-html-script` 属于高危权限，必须声明 `@grant-reason`，且仅在
 *      官方公证或本机 LocalDev 会话中允许启用
 *    - `@max-size 1048576` / `@timeout 400ms`：缓冲上限 1 MiB 与执行超时限制
 *
 * [DE] Deutsch
 * 1. Zweck
 *    Demonstriert das Umschreiben von `text/html`-HTTPS-Antworten über Raw-Byte-APIs
 *    (`$response.bodyBytes` und `$done({ bodyBytes })`) zusammen mit der
 *    Hochrisiko-Berechtigung `modify-html-script` und dem Pflichtfeld `@grant-reason`.
 *    Hasht die Originalbytes, escaped den Bannertext sicher für HTML, fügt eine
 *    Nur-Lese-Debugleiste nach `<body>` ein und gibt UTF-8-Bytes zurück.
 *
 * 2. Berechtigungen & Einschränkungen
 *    - `@grant modify-html-script` erfordert `@grant-reason` und ist nur für
 *      offiziell beglaubigte oder lokale LocalDev-Skripte freigegeben
 *    - `@max-size 1048576` / `@timeout 400ms`: Pufferlimit (1 MiB) und Zeitbudget
 * ========================================================================== */
