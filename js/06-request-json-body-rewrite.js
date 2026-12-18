// ==KirikaScript==
// @name         request-json-body-sanitize
// @version      1.0.0
// @type         http-request
// @match        https://api.example.com/v1/telemetry*
// @grant        modify-request
// @max-size     262144
// @timeout      400ms
// @arg          drop_fields set<string> default="[\"device_id\",\"advertising_id\"]" label="Fields to Strip" sync=yes
// @arg          strip_query_utm bool default=true label="Strip utm_* Query Params" sync=yes
// ==/KirikaScript==

let nextUrl = null;
const parsedUrl = new URL($request.url);
if ($argument.strip_query_utm) {
  let removedParam = false;
  for (const key of [...parsedUrl.searchParams.keys()]) {
    if (key.startsWith('utm_')) {
      parsedUrl.searchParams.delete(key);
      removedParam = true;
    }
  }
  if (removedParam) {
    nextUrl = parsedUrl.toString();
  }
}

let modifiedBody = false;
let root = null;
if ($request.method === 'POST' || $request.method === 'PUT') {
  try {
    root = $request.json();
    if (root && root.type === 'object') {
      for (const field of $argument.drop_fields) {
        if (root.has(field)) {
          root.delete(field);
          modifiedBody = true;
        }
      }
      if (modifiedBody) {
        root.set('sanitized_by', $script.name);
      }
    }
  } catch (err) {
    console.debug(`[${$script.name}] non-JSON body skipped: ${err}`);
  }
}

if (!nextUrl && !modifiedBody) {
  $done();
} else {
  const out = {};
  if (nextUrl) {
    out.url = nextUrl;
  }
  if (modifiedBody && root) {
    out.body = root;
  }
  console.info(
    `[${$script.name}] sanitized request urlChanged=${Boolean(nextUrl)} bodyChanged=${modifiedBody}`
  );
  $done(out);
}

/* ============================================================================
 * Example Notes (placed at the bottom so the top manifest stays intact)
 * ============================================================================
 * [EN] English
 * 1. Purpose
 *    Runs during the http-request body phase before forwarding upstream. Strips
 *    `utm_*` tracking query parameters from the request URL and uses zero-copy
 *    Tape JSON to delete configured identifier fields from POST/PUT JSON bodies,
 *    tagging modified payloads with `sanitized_by`. Passes through untouched
 *    via `$done()` when neither the URL nor the body changes.
 *
 * 2. Host APIs Used
 *    - URL / URLSearchParams           : Parses and removes utm_* query params
 *    - $request.method / $request.url  : Reads HTTP method and full URL
 *    - $request.json()                 : Lazily parses request body as Tape JSON
 *    - JsonNode.type / .has / .delete / .set : In-place JSON field mutations
 *    - $argument.drop_fields / .strip_query_utm : Typed set<string> & bool args
 *    - $script.name / console.debug / console.info : Logging
 *    - $done() / $done({ url, body })  : Passthrough or URL + Tape body rewrite
 *
 * 3. Manifest Grants & Constraints
 *    - @type http-request + @match : Scoped to https://api.example.com/v1/telemetry*
 *    - @grant modify-request       : Required to rewrite request URL and body
 *    - @max-size 262144            : Enables request body buffering up to 256 KiB
 *    - @timeout 400ms              : Caps per-invocation execution budget
 *
 * [ZH] 中文
 * 1. 用途
 *    在 `http-request` 请求体阶段运行。移除 URL 中的 `utm_*` 追踪查询参数，并使用
 *    零拷贝 Tape JSON 删除 POST/PUT JSON 请求体中配置的标识符字段，同时写入
 *    `sanitized_by` 标记；若 URL 与请求体均未变化则调用 `$done()` 原样直通。
 *
 * 2. 权限与约束
 *    - `@type http-request` + `@match`：仅作用于 `https://api.example.com/v1/telemetry*`
 *    - `@grant modify-request`：改写请求 URL 与请求体所需
 *    - `@max-size 262144` / `@timeout 400ms`：缓冲上限 256 KiB 与超时限制
 *
 * [DE] Deutsch
 * 1. Zweck
 *    Läuft in der `http-request`-Body-Phase vor dem Versand. Entfernt `utm_*`-
 *    Tracking-Parameter aus der URL und löscht konfigurierte Kennungsfelder aus
 *    POST/PUT-JSON-Bodys per Zero-Copy-Tape-JSON (setzt `sanitized_by`). Ohne
 *    Änderungen erfolgt ein direkter Durchlauf über `$done()`.
 *
 * 2. Berechtigungen & Einschränkungen
 *    - `@type http-request` + `@match`: Begrenzt auf `https://api.example.com/v1/telemetry*`
 *    - `@grant modify-request`: Erforderlich für URL- und Body-Änderungen
 *    - `@max-size 262144` / `@timeout 400ms`: Pufferlimit (256 KiB) und Zeitbudget
 * ========================================================================== */
