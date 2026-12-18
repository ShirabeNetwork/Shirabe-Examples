// ==KirikaScript==
// @name         api-header-and-shortcircuit
// @version      1.0.0
// @type         http-request
// @match        https://api.example.com/v1/*
// @connect      status.example.com:443
// @grant        modify-request
// @arg          mode enum(rewrite|mock|redirect|abort) default=rewrite label="Behavior" sync=yes
// @arg          redirect_url url(schemes=https) default=https://status.example.com/ok if=mode:redirect sync=yes
// ==/KirikaScript==

const mode = $argument.mode;

if (mode === 'abort') {
  console.warn(`[${$script.name}] aborting ${$request.method} ${$request.url}`);
  $done({ abort: 'blocked-by-policy' });
} else if (mode === 'mock') {
  $done({
    response: {
      status: 200,
      headers: { 'Content-Type': 'application/json; charset=utf-8' },
      body: JSON.stringify({
        ok: true,
        engine: $environment.engine,
        system: $environment.system,
        script: $script.id,
        url: $request.url
      }),
      kind: 'mock'
    }
  });
} else if (mode === 'redirect') {
  // Cross-origin Location targets are checked against the @connect allowlist.
  $done({
    response: {
      status: 302,
      headers: { Location: $argument.redirect_url }
    }
  });
} else {
  const headers = $request.headers;
  headers['X-Client-Tag'] = `kirika/${$script.version}`;
  delete headers['X-Tracking-Id'];
  $done({ headers });
}

/* ============================================================================
 * Example Notes (placed at the bottom so the top manifest stays intact)
 * ============================================================================
 * [EN] English
 * 1. Purpose
 *    Runs during the http-request phase before forwarding to the upstream
 *    server and demonstrates four request-handling modes controlled by `mode`:
 *      - rewrite  : Injects X-Client-Tag and strips X-Tracking-Id
 *      - mock     : Returns a local synthetic JSON response immediately
 *      - redirect : Returns a 302 redirect (cross-origin Location requires @connect)
 *      - abort    : Aborts the exchange immediately
 *
 * 2. Host APIs Used
 *    - $request.method / $request.url / $request.headers : Inspect & edit headers
 *    - $argument.mode / $argument.redirect_url           : Typed read-only args
 *    - $script.id / $script.name / $script.version       : Script metadata
 *    - $environment.engine / $environment.system         : Runtime metadata
 *    - console.warn(...)                                 : Warning log output
 *    - $done({ headers })                                : Commit header edits
 *    - $done({ response: { status, headers, body, kind } }) : Local short-circuit
 *    - $done({ abort })                                  : Abort the request
 *
 * 3. Manifest Grants & Constraints
 *    - @type http-request + @match : Scoped to https://api.example.com/v1/*
 *    - @grant modify-request       : Required for header edits & local responses
 *    - @connect status.example.com:443 : Allows cross-origin redirect target
 *    - @arg enum / url(schemes=https) + if=mode:redirect : Conditional typed args
 *
 * [ZH] 中文
 * 1. 用途
 *    在 `http-request` 阶段（转发至上游服务器前）运行，通过 `mode` 参数演示四种请求处理模式：
 *      - rewrite  ：注入 `X-Client-Tag` 请求头并移除 `X-Tracking-Id`
 *      - mock     ：直接返回本地构造的 JSON 响应
 *      - redirect ：返回 302 重定向（跨域 `Location` 须在 `@connect` 白名单内）
 *      - abort    ：立即中止当前请求
 *
 * 2. 权限与约束
 *    - `@type http-request` + `@match`：仅作用于 `https://api.example.com/v1/*`
 *    - `@grant modify-request`：修改请求头及返回本地响应所需
 *    - `@connect status.example.com:443`：放行跨域重定向目标
 *
 * [DE] Deutsch
 * 1. Zweck
 *    Läuft in der `http-request`-Phase vor der Weiterleitung an den Upstream-Server
 *    und zeigt vier über `mode` gesteuerte Verarbeitungsmodi:
 *      - rewrite  : Setzt `X-Client-Tag` und entfernt `X-Tracking-Id`
 *      - mock     : Gibt sofort eine lokale synthetische JSON-Antwort zurück
 *      - redirect : Sendet eine 302-Weiterleitung (Cross-Origin-Ziel über `@connect`)
 *      - abort    : Bricht die Anfrage sofort ab
 *
 * 2. Berechtigungen & Einschränkungen
 *    - `@type http-request` + `@match`: Begrenzt auf `https://api.example.com/v1/*`
 *    - `@grant modify-request`: Erforderlich für Header-Änderungen und lokale Antworten
 *    - `@connect status.example.com:443`: Erlaubt das Cross-Origin-Weiterleitungsziel
 * ========================================================================== */
