# Custom External CLI Node Templates / 外部 CLI 节点模板示例 / Vorlagen für externe CLI-Nodes

> Languages: [English](#english) · [中文](#中文) · [Deutsch](#deutsch)

---

## English

Ready-to-validate declarative CLI node templates (`schema_version = 1`) for Kirika Core.

### Files

| File | Binary | `listen_proto` | `endpoint_mode` | Highlights |
|---|---|---|---|---|
| `ssh-bastion-socks.toml` | `ssh` | `socks5` | `explicit` | Dynamic SOCKS5 tunnel over an SSH bastion using `hostname`, `port`, `string`, bounded `int`, `bool` (`flag_when_true`), and `[i18n.zh-CN]` metadata |
| `corp-tcp-forward.toml` | `cloudflared` | `tcp_forward` | `managed` | Single-target TCP port forwarder demonstrating `enum` options and required `hostname` / `target_port` parameters |

### Offline Validation (no external binary executed)

Run `rgst cli-template validate` to check schema compliance and security invariants purely statically:

```sh
/Applications/Shirabe.app/Contents/Helpers/rgst --json cli-template validate ./ssh-bastion-socks.toml
/Applications/Shirabe.app/Contents/Helpers/rgst --json cli-template validate ./corp-tcp-forward.toml
```

Exit code `0` with a populated `"detail"` object and no error-level `"diagnostics"` confirms the template is valid.

### Import & Usage

1. Import a local template (requires OS password confirmation):
   ```sh
   /Applications/Shirabe.app/Contents/Helpers/rgst cli-template import ./ssh-bastion-socks.toml
   ```
2. Optionally probe the local binary and dry-run argument evaluation:
   ```sh
   /Applications/Shirabe.app/Contents/Helpers/rgst cli-template probe ssh-bastion-socks
   /Applications/Shirabe.app/Contents/Helpers/rgst cli-template evaluate ssh-bastion-socks \
     --param hostname=bastion.example.com \
     --param user=operator \
     --param port=22
   ```
3. Declare the node inside your local `kirika.toml` (`cli_template` entries are rejected inside external subscriptions):
   ```toml
   [Proxy.Bastion]
   type = "cli_template"
   template-id = "ssh-bastion-socks"
   params = { hostname = "bastion.example.com", user = "operator", port = "22" }
   env-params = {}
   upstream = "DIRECT"
   ```

### Documentation

- Documentation: [https://docs.shirabe.de/](https://docs.shirabe.de/)
- Reference: [https://docs.shirabe.de/reference](https://docs.shirabe.de/reference)

---

## 中文

本目录收录可直接通过 Kirika Core 校验器的声明式外部 CLI 节点模板 v1（`schema_version = 1`）示例。

### 文件清单

| 文件 | 可执行程序 | `listen_proto` | `endpoint_mode` | 演示特性 |
|---|---|---|---|---|
| `ssh-bastion-socks.toml` | `ssh` | `socks5` | `explicit` | 基于 SSH 堡垒机的动态 SOCKS5 隧道，演示 `hostname`、`port`、`string`、带上下界的 `int`、`bool`（`flag_when_true`）及 `[i18n.zh-CN]` 本地化字段 |
| `corp-tcp-forward.toml` | `cloudflared` | `tcp_forward` | `managed` | 单目标 TCP 端口转发器，演示 `enum` 下拉选项以及 `tcp_forward` 必填 `hostname` / `target_port` 约束 |

### 本地离线校验（不执行外部程序）

在导入前执行纯静态 Schema 与安全约束校验：

```sh
/Applications/Shirabe.app/Contents/Helpers/rgst --json cli-template validate ./ssh-bastion-socks.toml
/Applications/Shirabe.app/Contents/Helpers/rgst --json cli-template validate ./corp-tcp-forward.toml
```

当命令退出码为 `0`、返回 JSON 包含完整 `"detail"` 对象且无错误级 `"diagnostics"` 时，说明模板已通过全部校验。

### 导入与使用流程

1. 导入本地模板（需 OS 密码确认）：
   ```sh
   /Applications/Shirabe.app/Contents/Helpers/rgst cli-template import ./ssh-bastion-socks.toml
   ```
2. 可选：探测本机可执行文件并试算参数展开：
   ```sh
   /Applications/Shirabe.app/Contents/Helpers/rgst cli-template probe ssh-bastion-socks
   /Applications/Shirabe.app/Contents/Helpers/rgst cli-template evaluate ssh-bastion-socks \
     --param hostname=bastion.example.com \
     --param user=operator \
     --param port=22
   ```
3. 在本地 `kirika.toml` 中声明节点（外部订阅中的 `cli_template` 节点会被自动拒绝）：
   ```toml
   [Proxy.Bastion]
   type = "cli_template"
   template-id = "ssh-bastion-socks"
   params = { hostname = "bastion.example.com", user = "operator", port = "22" }
   env-params = {}
   upstream = "DIRECT"
   ```

### 文档链接

- 文档首页：[https://docs.shirabe.de/](https://docs.shirabe.de/)
- 参考手册：[https://docs.shirabe.de/reference](https://docs.shirabe.de/reference)

---

## Deutsch

Direkt prüfbare deklarative CLI-Node-Vorlagen (`schema_version = 1`) für Kirika Core.

### Dateien

| Datei | Programm | `listen_proto` | `endpoint_mode` | Schwerpunkte |
|---|---|---|---|---|
| `ssh-bastion-socks.toml` | `ssh` | `socks5` | `explicit` | Dynamischer SOCKS5-Tunnel über einen SSH-Bastion-Host mit `hostname`, `port`, `string`, begrenztem `int`, `bool` (`flag_when_true`) und `[i18n.zh-CN]`-Metadaten |
| `corp-tcp-forward.toml` | `cloudflared` | `tcp_forward` | `managed` | Einzelziel-TCP-Weiterleitung mit `enum`-Auswahl sowie den Pflichtparametern `hostname` / `target_port` |

### Offline-Validierung (ohne Ausführung externer Programme)

Führe vor dem Import eine rein statische Schema- und Sicherheitsprüfung durch:

```sh
/Applications/Shirabe.app/Contents/Helpers/rgst --json cli-template validate ./ssh-bastion-socks.toml
/Applications/Shirabe.app/Contents/Helpers/rgst --json cli-template validate ./corp-tcp-forward.toml
```

Exit-Code `0`, ein vollständiges `"detail"`-Objekt und keine Fehler-`"diagnostics"` bestätigen eine gültige Vorlage.

### Import & Verwendung

1. Lokale Vorlage importieren (OS-Passwortbestätigung erforderlich):
   ```sh
   /Applications/Shirabe.app/Contents/Helpers/rgst cli-template import ./ssh-bastion-socks.toml
   ```
2. Optional: Lokales Binary prüfen und Parameterauflösung testen:
   ```sh
   /Applications/Shirabe.app/Contents/Helpers/rgst cli-template probe ssh-bastion-socks
   /Applications/Shirabe.app/Contents/Helpers/rgst cli-template evaluate ssh-bastion-socks \
     --param hostname=bastion.example.com \
     --param user=operator \
     --param port=22
   ```
3. Node in der lokalen `kirika.toml` deklarieren (`cli_template` wird in externen Abonnements automatisch abgelehnt):
   ```toml
   [Proxy.Bastion]
   type = "cli_template"
   template-id = "ssh-bastion-socks"
   params = { hostname = "bastion.example.com", user = "operator", port = "22" }
   env-params = {}
   upstream = "DIRECT"
   ```

### Dokumentation

- Dokumentation: [https://docs.shirabe.de/](https://docs.shirabe.de/)
- Referenz: [https://docs.shirabe.de/reference](https://docs.shirabe.de/reference)
