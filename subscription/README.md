# Outbound Node Subscription Examples / 节点配置示例 / Knoten-Beispiele

---

## English (EN)

`sample-nodes.toml` provides sanitized native `[Proxy.*]` outbound node definitions verified against Kirika Core's `outbound_toml` decoder (`crates/config/native/outbound_toml/src/{lib.rs, decode.rs}`):

- **`hk-vless-reality`**: VLESS + REALITY + `xtls-rprx-vision`
- **`jp-ss2022`**: Shadowsocks-2022 (`2022-blake3-aes-128-gcm`)
- **`sg-hysteria2`**: Hysteria2 with UDP port hopping (`hop-ports`, `hop-interval`) and `client-hello = "chrome"`
- **`eu-wireguard`**: Userspace WireGuard with dual-stack addresses and `[[Proxy.eu-wireguard.peer]]`
- **`relay-trojan`**: Trojan chained over `hk-vless-reality` via `detour`

### Validate & Import
1. Replace all `*.example.com` hosts and `REPLACE_WITH_*` / `00000000-...` placeholders, then restrict permissions (`chmod 600 sample-nodes.toml`).
2. Dry-run validation (does not modify config):
   ```sh
   sudo rgst node add --file /path/to/sample-nodes.toml --dry-run
   ```
3. Merge & import:
   ```sh
   sudo rgst node add --file /path/to/sample-nodes.toml
   rgst node list
   ```
   Or import directly via the **Nodes** view in Shirabe desktop.

---

## 中文 (ZH)

`sample-nodes.toml` 提供严格对照 Kirika Core `outbound_toml` 解码器（`crates/config/native/outbound_toml/src/{lib.rs, decode.rs}`）编写的原生 `[Proxy.*]` 节点示例（所有地址与密钥均为脱敏占位值）：

- **`hk-vless-reality`**：VLESS REALITY Vision
- **`jp-ss2022`**：Shadowsocks-2022（`2022-blake3-aes-128-gcm`）
- **`sg-hysteria2`**：Hysteria2（含端口跳跃 `hop-ports` 与浏览器 TLS 指纹）
- **`eu-wireguard`**：纯用户态 WireGuard（双栈地址 + `[[Proxy.eu-wireguard.peer]]`）
- **`relay-trojan`**：经 `detour` 实现链式代理的 Trojan 节点

### 校验与导入
1. 将所有 `*.example.com` 与 `REPLACE_WITH_*` / `00000000-...` 替换为真实参数，并执行 `chmod 600 sample-nodes.toml`。
2. 干跑校验（不写入配置）：
   ```sh
   sudo rgst node add --file /path/to/sample-nodes.toml --dry-run
   ```
3. 正式合并导入：
   ```sh
   sudo rgst node add --file /path/to/sample-nodes.toml
   rgst node list
   ```
   也可在 Shirabe 桌面端 **Nodes** 页面直接导入。

---

## Deutsch (DE)

`sample-nodes.toml` enthält bereinigte native `[Proxy.*]`-Definitionen passend zum Kirika-Core-Decoder `outbound_toml` (`crates/config/native/outbound_toml/src/{lib.rs, decode.rs}`):

- **`hk-vless-reality`**: VLESS + REALITY + `xtls-rprx-vision`
- **`jp-ss2022`**: Shadowsocks-2022 (`2022-blake3-aes-128-gcm`)
- **`sg-hysteria2`**: Hysteria2 mit Port-Hopping und `client-hello = "chrome"`
- **`eu-wireguard`**: Userspace-WireGuard mit Dual-Stack-Adressen und `[[Proxy.eu-wireguard.peer]]`
- **`relay-trojan`**: Trojan mit Proxy-Kette über `detour = "hk-vless-reality"`

### Validieren & Importieren
1. Alle Platzhalter ersetzen und Dateirechte auf `chmod 600` setzen.
2. Trockenlauf ohne Schreibvorgang:
   ```sh
   sudo rgst node add --file /path/to/sample-nodes.toml --dry-run
   ```
3. Importieren und prüfen:
   ```sh
   sudo rgst node add --file /path/to/sample-nodes.toml
   rgst node list
   ```
   Alternativ direkt über die Ansicht **Nodes** in Shirabe importieren.
