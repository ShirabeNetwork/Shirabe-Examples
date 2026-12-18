// ==KirikaScript==
// @name         health-ping-cron
// @version      1.0.0
// @type         cron
// @connect      api.example.com:443
// @grant        http-client
// @grant        persistent-store
// @grant        notification
// @timeout      1.5s
// @arg          endpoint url(schemes=https) default=https://api.example.com/health label="Health URL" sync=yes
// @arg          session_cookie cookie label="Session Cookie" tip#level=warning tip#text="Stored encrypted in CredentialVault" sync=no
// ==/KirikaScript==

const ALERT_KEY = 'last_alert_hash';
const headers = { Accept: 'application/json' };

if ($argument.session_cookie) {
  headers['Cookie'] = $argument.session_cookie;
}

$httpClient.get(
  {
    url: $argument.endpoint,
    headers,
    timeout: 3,
    autoRedirect: true,
    autoCookie: true
  },
  (err, resp, data) => {
    if (err || !resp || resp.status >= 400) {
      const reason = String(err || `HTTP ${resp ? resp.status : 'unknown'}`);
      const sig = $crypto.sha256(`${$argument.endpoint}|${reason}`);
      const prev = $persistentStore.read(ALERT_KEY);

      if (prev !== sig) {
        // Note argument order: $persistentStore.write(value, key)
        $persistentStore.write(sig, ALERT_KEY);
        $notification.post('Health Check Failed', $argument.endpoint, reason, {
          openUrl: $argument.endpoint
        });
      }

      console.error(`[${$script.name}] check failed: ${reason}`);
      $done({ ok: false, error: reason, status: resp ? resp.status : null });
      return;
    }

    $persistentStore.remove(ALERT_KEY);
    console.info(`[${$script.name}] healthy (${resp.status}), ${data ? data.length : 0} bytes`);
    $done({ ok: true, status: resp.status, bytes: data ? data.length : 0 });
  }
);

/* ============================================================================
 * Example Notes (placed at the bottom so the top manifest stays intact)
 * ============================================================================
 * [EN] English
 * 1. Purpose
 *    Scheduled cron script that probes an HTTPS health endpoint. On network
 *    error or 4xx/5xx status, it hashes the failure reason and compares it
 *    against persistent storage so a desktop notification is sent only when
 *    the failure state changes; once healthy again, the dedup key is cleared.
 *
 * 2. Host APIs Used
 *    - $httpClient.get(opts, cb)        : Async outbound HTTP within @connect
 *      (supports headers, timeout, autoRedirect, autoCookie)
 *    - $crypto.sha256(str)              : Computes dedup digest (no grant needed)
 *    - $persistentStore.read(key)       : Reads script-private persistent KV
 *    - $persistentStore.write(val, key) : Writes script-private KV (value first)
 *    - $persistentStore.remove(key)     : Deletes a key from script-private KV
 *    - $notification.post(title, subtitle, body, { openUrl }) : Sends OS alert
 *    - $argument.endpoint / .session_cookie : Reads URL and secret cookie args
 *    - $script.name / console.info / console.error : Structured log output
 *    - $done(result)                    : Finishes the async cron invocation
 *
 * 3. Manifest Grants & Constraints
 *    - @type cron                       : Scheduled task (no @match)
 *    - @connect api.example.com:443     : Required allowlist for $httpClient
 *    - @grant http-client / persistent-store / notification : Least-privilege set
 *    - @arg session_cookie cookie sync=no : Secret stored in local CredentialVault
 *
 * [ZH] 中文
 * 1. 用途
 *    定时 `cron` 探测脚本，定期检查 HTTPS 健康接口。发生网络错误或 4xx/5xx 时，
 *    对失败原因计算摘要并与私有持久化存储比对，仅在状态变化时发送系统通知；恢复后
 *    自动清除去重键。注意 `$persistentStore.write(value, key)` 参数顺序为值在前、键在后。
 *
 * 2. 权限与约束
 *    - `@type cron`：定时任务（无需 `@match`）
 *    - `@connect api.example.com:443`：出站 `$httpClient` 必需白名单
 *    - `@grant http-client` / `persistent-store` / `notification`：最小权限集合
 *    - `session_cookie` 声明为 `cookie` 且 `sync=no`，仅加密保存于本机 CredentialVault
 *
 * [DE] Deutsch
 * 1. Zweck
 *    Geplantes `cron`-Skript zur Überprüfung eines HTTPS-Health-Endpunkts. Bei
 *    Netzwerkfehlern oder 4xx/5xx wird die Fehlerursache gehasht und mit dem
 *    persistenten Speicher verglichen, sodass nur bei Zustandsänderung eine
 *    Benachrichtigung gesendet wird; nach Erholung wird der Schlüssel gelöscht.
 *
 * 2. Berechtigungen & Einschränkungen
 *    - `@type cron`: Geplante Aufgabe (ohne `@match`)
 *    - `@connect api.example.com:443`: Erforderliche Allowlist für `$httpClient`
 *    - `@grant http-client` / `persistent-store` / `notification`: Minimale Rechte
 *    - `session_cookie` (`sync=no`) wird verschlüsselt im lokalen CredentialVault gespeichert
 * ========================================================================== */
