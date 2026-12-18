// ==KirikaCharm==
// @name         beacon-watch
// @version      1.0.0
// @kind         traffic
// @subscribe    connection
// @prefilter    target:unfamiliar
// @prefilter    sender:lolbin
// @input        process.name
// @input        destination.host
// @input        lineage.names
// @category     exfiltration
// @grant        persistent-store
// @timeout      3ms
// @arg          threshold int(1..100) default=5 label="Threshold" sync=no
// ==/KirikaCharm==

const threshold = Number(($argument && $argument.threshold) || 5);

if ($event.kind === "decision") {
  // Handle user decision callback (output is ignored by Core; only own KV may be updated).
  if ($event.decision === "allow" && $event.correlation) {
    $persistentStore.write("0", "count:" + $event.correlation);
  }
  $done();
} else if ($event.kind === "connection") {
  const host = $event.destination && $event.destination.host;
  const procName = $event.process && $event.process.name;
  if (!host || !procName) {
    $done({ verdict: "pass" });
  } else {
    const key = "count:" + procName + ":" + host;
    const prev = Number($persistentStore.read(key) || "0");
    const next = prev + 1;
    $persistentStore.write(String(next), key);

    if (next >= threshold) {
      const evidence = [{ ref: "destination.host" }, { ref: "process.name" }];
      if (Array.isArray($event.lineage) && $event.lineage.length > 1 && $event.lineage[1].name) {
        evidence.push({ ref: "lineage[1].name" });
      }
      $done({
        verdict: "alert",
        alert: {
          category: "exfiltration",
          severity: "warning",
          evidence,
          detail: "Repeated connections to an unfamiliar host reached the configured threshold.",
          correlation: "beacon:" + procName
        }
      });
    } else {
      $done({ verdict: "pass" });
    }
  }
} else {
  $done({ verdict: "pass" });
}

/* ============================================================================
 * Example Notes (placed at the bottom so the top manifest stays intact)
 * ============================================================================
 * [EN] English
 * 1. Purpose
 *    JavaScript traffic Guard Charm (`kind = "traffic"`). Subscribes to
 *    `connection` events narrowed by `@prefilter target:unfamiliar` and
 *    `sender:lolbin` (required for third-party traffic Charms), counts repeated
 *    connections per process/host in isolated persistent KV, and emits an
 *    `exfiltration` alert with evidence references once `threshold` is reached.
 *    Also handles user `decision` callbacks (Core ignores returned verdicts).
 *
 * 2. Contract Highlights
 *    - `decision` is NOT listed in `@subscribe`; Core delivers it automatically.
 *    - Evidence entries contain only `ref` (no `value` and no `line` for non-script refs).
 *    - `$persistentStore.write(value, key)` takes value first, key second.
 *
 * [ZH] 中文
 * 1. 用途
 *    JavaScript 流量类 Guard Charm（`kind = "traffic"`）。订阅 `connection` 事件，
 *    通过 `@prefilter target:unfamiliar` 与 `sender:lolbin` 收窄范围（第三方 traffic
 *    Charm 必填），在隔离持久化存储中按进程与目标主机计数，达到 `threshold` 后发出
 *    带证据引用的 `exfiltration` 告警；同时处理用户 `decision` 回调（Core 忽略其返回值）。
 *
 * 2. 契约要点
 *    - 不在 `@subscribe` 中声明 `decision`；Core 会自动投递用户决策回调。
 *    - 证据项仅含 `ref`（不含 `value`，非脚本文本引用也不带 `line`）。
 *    - `$persistentStore.write(value, key)` 参数顺序为值在前、键在后。
 *
 * [DE] Deutsch
 * 1. Zweck
 *    JavaScript-Traffic-Guard-Charm (`kind = "traffic"`). Abonniert `connection`-
 *    Ereignisse, eingeschränkt durch `@prefilter target:unfamiliar` und `sender:lolbin`
 *    (Pflicht für Drittanbieter-Traffic-Charms), zählt wiederholte Verbindungen pro
 *    Prozess/Host im isolierten KV-Speicher und löst bei Erreichen von `threshold`
 *    einen `exfiltration`-Alarm mit Beweisreferenzen aus. Verarbeitet zudem
 *    `decision`-Rückrufe (Rückgabewert wird vom Core ignoriert).
 *
 * 2. Vertragshinweise
 *    - `decision` gehört NICHT in `@subscribe`.
 *    - Beweiseinträge enthalten nur `ref` (kein `value`, kein `line` außerhalb von Skripten).
 *    - `$persistentStore.write(value, key)` erwartet Wert zuerst, dann Schlüssel.
 * ========================================================================== */
