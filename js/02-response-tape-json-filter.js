// ==KirikaScript==
// @name         feed-tape-json-filter
// @version      1.2.0
// @type         http-response
// @match        https://api.example.com/v1/feed*
// @grant        modify-response
// @max-size     2097152
// @timeout      400ms
// @arg          drop_types set<string> default="[\"ad\",\"promoted\"]" label="Filtered Types" sync=yes
// @arg          min_items int(0..500) default=0 label="Minimum Retained" sync=yes
// ==/KirikaScript==

const blocked = new Set($argument.drop_types);
const root = $response.json();
const items = root.get('data')?.get('items');

if (!items || items.type !== 'array') {
  // Pass through untouched with zero copies when the expected structure is absent.
  $done();
} else {
  const removed = items.retain((item) => {
    const kind = item.get('type')?.value();
    return !blocked.has(kind);
  });

  if (removed === 0 || items.length < $argument.min_items) {
    $done();
  } else {
    const meta = root.get('meta');
    if (meta && meta.type === 'object') {
      meta.set('filtered_count', removed);
    }
    console.info(`[${$script.name}] filtered ${removed} items, kept ${items.length}`);
    // Passing the Tape root directly avoids materializing the whole JSON tree in JS.
    $done({ body: root });
  }
}

/* ============================================================================
 * Example Notes (placed at the bottom so the top manifest stays intact)
 * ============================================================================
 * [EN] English
 * 1. Purpose
 *    Runs during the http-response body phase and uses Kirika's zero-copy Tape
 *    JSON API to filter entries in `data.items` whose `type` is in `drop_types`.
 *    Passes through unchanged if nothing was removed or fewer than `min_items`
 *    remain; otherwise records `meta.filtered_count` and writes back the body.
 *
 * 2. Host APIs Used
 *    - $response.json()             : Lazily parses response body as Tape JsonNode
 *    - JsonNode.get(key)            : Navigates child nodes without full decoding
 *    - JsonNode.type / .length      : Inspects JSON type and live container count
 *    - JsonNode.value()             : Materializes a scalar leaf into a JS value
 *    - JsonNode.retain(predicate)   : Filters an array in place, returning count removed
 *    - JsonNode.set(key, value)     : Sets an object property in place
 *    - $argument.drop_types / .min_items : Reads set<string> and int(0..500) args
 *    - $script.name / console.info  : Emits structured summary log
 *    - $done() / $done({ body: root }) : Zero-copy passthrough or Tape serialization
 *
 * 3. Manifest Grants & Constraints
 *    - @type http-response + @match : Scoped to https://api.example.com/v1/feed*
 *    - @grant modify-response       : Required to rewrite the response body
 *    - @max-size 2097152            : Enables body buffering up to 2 MiB
 *    - @timeout 400ms               : Caps per-invocation execution budget
 *
 * [ZH] 中文
 * 1. 用途
 *    在 `http-response` 响应体阶段运行，使用 Kirika 零拷贝 Tape JSON API 原地过滤
 *    `data.items` 中 `type` 属于 `drop_types` 的条目。若无移除项或剩余条数低于
 *    `min_items` 则零拷贝直通；否则写入 `meta.filtered_count` 并回写响应体。
 *
 * 2. 权限与约束
 *    - `@type http-response` + `@match`：仅作用于 `https://api.example.com/v1/feed*`
 *    - `@grant modify-response`：改写响应体所需
 *    - `@max-size 2097152` / `@timeout 400ms`：限制最大缓冲体积（2 MiB）与单次超时
 *
 * [DE] Deutsch
 * 1. Zweck
 *    Läuft in der `http-response`-Body-Phase und filtert Einträge in `data.items`,
 *    deren `type` in `drop_types` liegt, über Kirikas Zero-Copy-Tape-JSON-API.
 *    Bleibt unverändert, wenn nichts entfernt wurde oder weniger als `min_items`
 *    übrig bleiben; sonst wird `meta.filtered_count` gesetzt und zurückgeschrieben.
 *
 * 2. Berechtigungen & Einschränkungen
 *    - `@type http-response` + `@match`: Begrenzt auf `https://api.example.com/v1/feed*`
 *    - `@grant modify-response`: Erforderlich zum Ändern des Antwort-Bodys
 *    - `@max-size 2097152` / `@timeout 400ms`: Pufferlimit (2 MiB) und Zeitbudget
 * ========================================================================== */
