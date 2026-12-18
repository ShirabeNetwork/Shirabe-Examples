# Profiles, Sync, Redaction & Dainsleif Examples / 配置、同步、脱敏与 Dainsleif 示例 / Beispiele für Profile, Sync, Schwärzung & Dainsleif

> Languages: [English](#english) · [中文](#中文) · [Deutsch](#deutsch)

---

## English

Configuration examples covering `kirika.toml` profiles, `device.toml` cloud-sync snippets, `[Redaction]` rules for capture export, and Dainsleif Android SSL-unpinning `config.json` templates. Every `.json` file is 100% pure JSON with no comments.

### Files

| File | Target File / Mode | Description |
|---|---|---|
| `minimal-personal.toml` | `kirika.toml` | Minimal personal profile: DoH DNS, Shadowsocks 2022, Tor/Tailscale sidecars, manual `Select` policy, LAN direct rules, and mandatory `final = true` |
| `developer-split-route.toml` | `kirika.toml` | Developer multi-protocol profile: sniffing, `reject-upgrade`, `DeviceGroups`, split DNS, VLESS-REALITY / Hysteria2 / WireGuard / Tor / Tailscale, dynamic `sources`, compound `and`/`not` rules, rule sets, and `[Redaction]` |
| `sync-webdav.toml` | `device.toml` | HTTPS WebDAV `[Sync]` snippet with client-side encryption (`encrypt = true`). **Never** place secrets in TOML (`SecretInConfig`); save credentials in Shirabe GUI (`Profiles › Sync`) |
| `sync-s3-r2.toml` | `device.toml` | `[Sync]` / `[Sync.s3]` snippets for Cloudflare R2 (Option A, active) and generic S3 / LAN MinIO (Option B, commented). Store `secret-access-key` via GUI only |
| `redaction-api-secrets.toml` | `kirika.toml` (`[Redaction]`) | Capture-export redaction rules: preset overrides, `+.` host scoping, HMAC path tokens, JSONPath masking, `keep`, `truncate`, `unredactable`, and disabled rules |
| `non-root-embedded-lab.config.json` | Dainsleif (`non_root_embedded`) | Least-privilege single-app config for `dainsleif_patcher.py` + `libdainsleif_embedded.so` (Tier 2 adapters disabled) |
| `root-zygisk-staging.config.json` | Dainsleif (`root_zygisk`) | Root staging config (KernelSU + ZygiskNext / Magisk + Zygisk) with native TLS hooks, ART hooks, Tier 2 adapters, `trusted_cas`, and optional `allowed_spki_sha256` |

### Important Usage Notes

- **Profile vs. Device isolation**: Keep machine-local sections (`[Tun]`, `[SystemDns]`, `[KillSwitch]`, `[Sync]`, `[Firewall]`) inside `device.toml`, never inside `kirika.toml`.
- **Replace all placeholders**: Hostnames, UUIDs, passwords, keys, access keys, package names, and CA/SPKI fingerprints are placeholders — replace them with your own authorized values before deploying.
- **Quick syntax checks**:
  ```sh
  # TOML syntax check
  python3 -c 'import tomllib, sys; [tomllib.load(open(p, "rb")) for p in sys.argv[1:]]' *.toml

  # JSON syntax check
  node -e 'const fs = require("fs"); for (const f of process.argv.slice(1)) JSON.parse(fs.readFileSync(f, "utf8"));' *.json

  # Incremental node import dry-run (Kirika Core)
  sudo /Applications/Shirabe.app/Contents/Helpers/rgst node add --file ./minimal-personal.toml --dry-run

  # Redaction rule dry-run
  /Applications/Shirabe.app/Contents/Helpers/rgst set --dry-run redaction.rule[session-path-hmac].action hmac

  # Dainsleif config validation (requires Dainsleif repo)
  python3 /path/to/Dainsleif/packaging/apk_patcher/dainsleif_patcher.py validate-config non-root-embedded-lab.config.json
  python3 /path/to/Dainsleif/packaging/apk_patcher/dainsleif_patcher.py validate-config root-zygisk-staging.config.json
  ```

### Documentation

- Documentation: [https://docs.shirabe.de/](https://docs.shirabe.de/)
- Reference: [https://docs.shirabe.de/reference](https://docs.shirabe.de/reference)

---

## 中文

本目录收录 `kirika.toml` 配置文件、`device.toml` 云同步片段、`[Redaction]` 抓包脱敏规则以及 Dainsleif Android 测试环境 `config.json` 模板。所有 `.json` 文件均为 100% 纯合法 JSON（不含任何注释）。

### 文件清单

| 文件 | 目标位置 / 模式 | 说明 |
|---|---|---|
| `minimal-personal.toml` | `kirika.toml` | 个人最小可用配置：DoH DNS、Shadowsocks 2022、Tor/Tailscale、手动选择策略、内网直连与必填 `final = true` 兜底规则 |
| `developer-split-route.toml` | `kirika.toml` | 开发者多协议分流配置：流量嗅探、`reject-upgrade`、设备分组、Split-DNS、VLESS-REALITY / Hysteria2 / WireGuard / Tor / Tailscale、动态 `sources`、`and`/`not` 复合规则、规则集与 `[Redaction]` |
| `sync-webdav.toml` | `device.toml` | 标准 HTTPS WebDAV `[Sync]` 片段，开启客户端加密（`encrypt = true`）。**严禁**在 TOML 中写入密码/令牌（Core 会报 `SecretInConfig`），请在 Shirabe 界面（`Profiles › Sync`）保存凭据 |
| `sync-s3-r2.toml` | `device.toml` | `[Sync]` / `[Sync.s3]` 片段：方案 A（启用）为 Cloudflare R2，方案 B（注释）为通用 S3 / 局域网 MinIO。`secret-access-key` 仅通过 GUI 安全保存 |
| `redaction-api-secrets.toml` | `kirika.toml`（`[Redaction]`） | 抓包导出脱敏规则：预设覆写、`+.` 域名限定、HMAC 路径替换、JSONPath 脱敏、`keep`、`truncate`、`unredactable` 与停用规则 |
| `non-root-embedded-lab.config.json` | Dainsleif（`non_root_embedded`） | 免 Root（`dainsleif_patcher.py` + `libdainsleif_embedded.so`）单应用最小权限配置（默认关闭 Tier 2 适配器） |
| `root-zygisk-staging.config.json` | Dainsleif（`root_zygisk`） | Root 环境（KernelSU + ZygiskNext / Magisk + Zygisk）授权测试应用配置，含原生 TLS Hook、ART Hook、Tier 2、`trusted_cas` 与可选 `allowed_spki_sha256` |

### 使用与校验提示

- **双文件隔离**：`[Tun]`、`[SystemDns]`、`[KillSwitch]`、`[Sync]`、`[Firewall]` 等本机专属区段必须写入 `device.toml`，切勿放入 `kirika.toml`。
- **替换占位值**：示例中的域名、UUID、密码、密钥、包名与测试 CA/SPKI 指纹均为占位符，部署前请替换为自有或已获书面授权的值。
- **快速校验命令**：
  ```sh
  # TOML 语法检查
  python3 -c 'import tomllib, sys; [tomllib.load(open(p, "rb")) for p in sys.argv[1:]]' *.toml

  # JSON 语法检查
  node -e 'const fs = require("fs"); for (const f of process.argv.slice(1)) JSON.parse(fs.readFileSync(f, "utf8"));' *.json

  # 增量导入节点试校验（Kirika Core）
  sudo /Applications/Shirabe.app/Contents/Helpers/rgst node add --file ./minimal-personal.toml --dry-run

  # 脱敏规则键值试校验
  /Applications/Shirabe.app/Contents/Helpers/rgst set --dry-run redaction.rule[session-path-hmac].action hmac

  # Dainsleif 配置校验（需本地 Dainsleif 仓库）
  python3 /path/to/Dainsleif/packaging/apk_patcher/dainsleif_patcher.py validate-config non-root-embedded-lab.config.json
  python3 /path/to/Dainsleif/packaging/apk_patcher/dainsleif_patcher.py validate-config root-zygisk-staging.config.json
  ```

### 文档链接

- 文档首页：[https://docs.shirabe.de/](https://docs.shirabe.de/)
- 参考手册：[https://docs.shirabe.de/reference](https://docs.shirabe.de/reference)

---

## Deutsch

Konfigurationsbeispiele für `kirika.toml`-Profile, `device.toml`-Cloud-Sync-Ausschnitte, `[Redaction]`-Regeln für den Capture-Export sowie Dainsleif-Android-`config.json`-Vorlagen. Alle `.json`-Dateien sind reines, gültiges JSON ohne Kommentare.

### Dateien

| Datei | Zieldatei / Modus | Beschreibung |
|---|---|---|
| `minimal-personal.toml` | `kirika.toml` | Minimales persönliches Profil: DoH-DNS, Shadowsocks 2022, Tor/Tailscale, manuelle Select-Richtlinie, LAN-Direktregeln und Pflichtregel `final = true` |
| `developer-split-route.toml` | `kirika.toml` | Entwickler-Multi-Protokoll-Profil: Sniffing, `reject-upgrade`, `DeviceGroups`, Split-DNS, VLESS-REALITY / Hysteria2 / WireGuard / Tor / Tailscale, dynamische `sources`, `and`/`not`-Regeln, Regelsätze und `[Redaction]` |
| `sync-webdav.toml` | `device.toml` | HTTPS-WebDAV-`[Sync]`-Ausschnitt mit clientseitiger Verschlüsselung (`encrypt = true`). **Niemals** Geheimnisse in TOML speichern (`SecretInConfig`); Zugangsdaten über Shirabe (`Profiles › Sync`) hinterlegen |
| `sync-s3-r2.toml` | `device.toml` | `[Sync]`- / `[Sync.s3]`-Ausschnitte für Cloudflare R2 (Option A, aktiv) und generisches S3 / LAN-MinIO (Option B, auskommentiert). `secret-access-key` ausschließlich über die GUI sichern |
| `redaction-api-secrets.toml` | `kirika.toml` (`[Redaction]`) | Schwärzungsregeln für den Export: Preset-Überschreibungen, `+.`-Host-Begrenzung, HMAC-Pfadtoken, JSONPath-Maskierung, `keep`, `truncate`, `unredactable` und deaktivierte Regeln |
| `non-root-embedded-lab.config.json` | Dainsleif (`non_root_embedded`) | Minimalrechte-Konfiguration für `dainsleif_patcher.py` + `libdainsleif_embedded.so` (Tier-2-Adapter deaktiviert) |
| `root-zygisk-staging.config.json` | Dainsleif (`root_zygisk`) | Root-Staging-Konfiguration (KernelSU + ZygiskNext / Magisk + Zygisk) mit nativen TLS-Hooks, ART-Hooks, Tier-2-Adaptern, `trusted_cas` und optionalem `allowed_spki_sha256` |

### Hinweise & Prüfung

- **Trennung von Profil und Gerät**: Gerätespezifische Abschnitte (`[Tun]`, `[SystemDns]`, `[KillSwitch]`, `[Sync]`, `[Firewall]`) gehören ausschließlich in `device.toml`, nicht in `kirika.toml`.
- **Platzhalter ersetzen**: Hostnamen, UUIDs, Passwörter, Schlüssel, Paketnamen und CA-/SPKI-Fingerabdrücke sind Platzhalter und müssen vor dem Einsatz durch eigene, autorisierte Werte ersetzt werden.
- **Schnelle Syntax- & Vorabprüfungen**:
  ```sh
  # TOML-Syntax prüfen
  python3 -c 'import tomllib, sys; [tomllib.load(open(p, "rb")) for p in sys.argv[1:]]' *.toml

  # JSON-Syntax prüfen
  node -e 'const fs = require("fs"); for (const f of process.argv.slice(1)) JSON.parse(fs.readFileSync(f, "utf8"));' *.json

  # Inkrementellen Node-Import testen (Kirika Core)
  sudo /Applications/Shirabe.app/Contents/Helpers/rgst node add --file ./minimal-personal.toml --dry-run

  # Schwärzungsregel im Trockenlauf prüfen
  /Applications/Shirabe.app/Contents/Helpers/rgst set --dry-run redaction.rule[session-path-hmac].action hmac

  # Dainsleif-Konfiguration validieren (Dainsleif-Repository erforderlich)
  python3 /path/to/Dainsleif/packaging/apk_patcher/dainsleif_patcher.py validate-config non-root-embedded-lab.config.json
  python3 /path/to/Dainsleif/packaging/apk_patcher/dainsleif_patcher.py validate-config root-zygisk-staging.config.json
  ```

### Dokumentation

- Dokumentation: [https://docs.shirabe.de/](https://docs.shirabe.de/)
- Referenz: [https://docs.shirabe.de/reference](https://docs.shirabe.de/reference)
