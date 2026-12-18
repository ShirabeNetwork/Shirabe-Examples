// ==KirikaScript==
// @name         event-network-audit-log
// @version      1.0.0
// @type         event
// @grant        persistent-store
// @timeout      500ms
// @arg          max_records int(1..50) default=10 label="History Size" sync=yes
// ==/KirikaScript==

const STORE_KEY = 'recent_events_b64';

function loadHistory() {
  const raw = $persistentStore.read(STORE_KEY);
  if (!raw) {
    return [];
  }
  try {
    const decoded = $base64.decode(raw);
    const parsed = JSON.parse(decoded);
    return Array.isArray(parsed) ? parsed : [];
  } catch (_err) {
    return [];
  }
}

const history = loadHistory();
const entry = {
  id: $crypto.randomUUID(),
  event: $event.name,
  data: $event.data ?? null,
  startedAt: $script.startTime,
  system: $environment.system
};

history.unshift(entry);
if (history.length > $argument.max_records) {
  history.length = $argument.max_records;
}

const encoded = $base64.encode(JSON.stringify(history));
$persistentStore.write(encoded, STORE_KEY);

console.info(
  `[${$script.name}] recorded event=${entry.event} id=${entry.id} total=${history.length}`
);
$done({ recorded: true, event: entry.event, count: history.length });

/* ============================================================================
 * Example Notes (placed at the bottom so the top manifest stays intact)
 * ============================================================================
 * [EN] English
 * 1. Purpose
 *    Event-driven script triggered by Core lifecycle/network events. Appends
 *    the event name, payload, UUID, and timestamp into a bounded ring buffer
 *    encoded as Base64 in the script's private persistent KV store.
 *
 * 2. Host APIs Used
 *    - $event.name / $event.data        : Event identifier and payload string
 *    - $script.name / $script.startTime : Script name and Unix ms start time
 *    - $environment.system              : Current platform identifier
 *    - $argument.max_records            : Bounded int(1..50) ring-buffer size
 *    - $crypto.randomUUID()             : RFC 4122 v4 UUID generator
 *    - $base64.encode / $base64.decode  : Base64 serialization helpers
 *    - $persistentStore.read / .write   : Script-private KV (write takes value, key)
 *    - console.info(...) / $done(result): Logging and invocation completion
 *
 * 3. Manifest Grants & Constraints
 *    - @type event             : Event handler (no @match, no network access)
 *    - @grant persistent-store : Only requests isolated KV storage
 *    - @timeout 500ms          : Caps execution time per event
 *
 * [ZH] 中文
 * 1. 用途
 *    事件驱动脚本，由 Core 生命周期或网络事件触发。将事件名称、载荷、UUID 与
 *    时间戳按有界环形缓冲（上限 `max_records`）以 Base64 编码存入脚本私有 KV 存储。
 *
 * 2. 权限与约束
 *    - `@type event`：事件处理器（无需 `@match`，无网络访问权限）
 *    - `@grant persistent-store`：仅申请隔离的持久化键值存储
 *    - `@timeout 500ms`：限制单次事件执行时长
 *
 * [DE] Deutsch
 * 1. Zweck
 *    Ereignisgesteuertes Skript für Core-Lebenszyklus- und Netzwerkereignisse.
 *    Speichert Ereignisname, Nutzdaten, UUID und Zeitstempel Base64-kodiert in
 *    einem begrenzten Ringpuffer (`max_records`) im privaten KV-Speicher.
 *
 * 2. Berechtigungen & Einschränkungen
 *    - `@type event`: Ereignis-Handler (kein `@match`, kein Netzwerkzugriff)
 *    - `@grant persistent-store`: Fordert nur isolierten KV-Speicher an
 *    - `@timeout 500ms`: Begrenzt die Laufzeit pro Ereignis
 * ========================================================================== */
