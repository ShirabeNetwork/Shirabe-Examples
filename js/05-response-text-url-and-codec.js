// ==KirikaScript==
// @name         response-text-url-and-codec
// @version      1.0.0
// @type         http-response
// @match        https://api.example.com/v2/export*
// @grant        modify-response
// @max-size     1048576
// @timeout      500ms
// @arg          strip_watermark bool default=true label="Strip Watermark Line" sync=yes
// @arg          tag_header string default=verified label="Verification Header Tag" sync=yes
// ==/KirikaScript==

const reqUrl = new URL($request.url);
const format = reqUrl.searchParams.get('format') || 'text';

if ($response.status !== 200 || format !== 'text') {
  $done();
} else {
  const original = $response.body || '';
  const processed = $argument.strip_watermark
    ? original
        .split('\n')
        .filter((line) => !line.startsWith('# watermark:'))
        .join('\n')
    : original;

  const encoder = new TextEncoder();
  const decoder = new TextDecoder('utf-8');
  const utf8Bytes = encoder.encode(processed);
  const digest = $crypto.sha256(processed);
  const previewB64 = $base64.encode(decoder.decode(utf8Bytes.slice(0, 64)));

  const headers = $response.headers;
  headers['X-Kirika-Tag'] = $argument.tag_header;
  headers['X-Kirika-Sha256'] = digest;
  headers['X-Kirika-Preview-B64'] = previewB64;

  console.debug(
    `[${$script.name}] processed ${utf8Bytes.length} bytes from ${reqUrl.pathname} (sha256=${digest.slice(0, 12)})`
  );
  $done({ headers, body: processed });
}

/* ============================================================================
 * Example Notes (placed at the bottom so the top manifest stays intact)
 * ============================================================================
 * [EN] English
 * 1. Purpose
 *    Runs during the http-response body phase for text export endpoints. Checks
 *    the `format=text` query parameter, optionally strips `# watermark:` lines,
 *    computes the UTF-8 byte length, SHA-256 digest, and a Base64 preview of
 *    the first 64 bytes, and attaches them as response headers.
 *
 * 2. Host APIs Used
 *    - URL / URLSearchParams           : Parses $request.url pathname & query
 *    - $request.url                    : Read-only request URL in response phase
 *    - $response.status / .headers / .body : Response status, headers, lazy body
 *    - TextEncoder / TextDecoder       : Standard UTF-8 codec (no grant needed)
 *    - $crypto.sha256(str)             : SHA-256 hex digest (no grant needed)
 *    - $base64.encode(str)             : Base64 encoding (no grant needed)
 *    - $argument.strip_watermark / .tag_header : Typed bool & string arguments
 *    - $script.name / console.debug    : Debug log output
 *    - $done() / $done({ headers, body }) : Passthrough or combined rewrite
 *
 * 3. Manifest Grants & Constraints
 *    - @type http-response + @match : Scoped to https://api.example.com/v2/export*
 *    - @grant modify-response       : Required to edit headers and response body
 *    - @max-size 1048576            : Enables response body buffering up to 1 MiB
 *    - @timeout 500ms               : Caps per-invocation execution budget
 *
 * [ZH] 中文
 * 1. 用途
 *    在文本导出接口的 `http-response` 响应体阶段运行。检查 `format=text` 查询参数，
 *    按配置移除 `# watermark:` 行，计算 UTF-8 字节长度、SHA-256 摘要以及前 64 字节
 *    的 Base64 预览，并写入自定义响应头。
 *
 * 2. 权限与约束
 *    - `@type http-response` + `@match`：仅作用于 `https://api.example.com/v2/export*`
 *    - `@grant modify-response`：修改响应头与响应体所需
 *    - `@max-size 1048576` / `@timeout 500ms`：缓冲上限 1 MiB 与超时限制
 *
 * [DE] Deutsch
 * 1. Zweck
 *    Läuft in der `http-response`-Phase für Text-Export-Endpunkte. Prüft
 *    `format=text`, entfernt optional `# watermark:`-Zeilen, berechnet UTF-8-Länge,
 *    SHA-256-Hash und eine Base64-Vorschau der ersten 64 Bytes und ergänzt
 *    entsprechende Antwort-Header.
 *
 * 2. Berechtigungen & Einschränkungen
 *    - `@type http-response` + `@match`: Begrenzt auf `https://api.example.com/v2/export*`
 *    - `@grant modify-response`: Erforderlich für Header- und Body-Änderungen
 *    - `@max-size 1048576` / `@timeout 500ms`: Pufferlimit (1 MiB) und Zeitbudget
 * ========================================================================== */
