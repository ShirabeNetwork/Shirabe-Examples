# Rule Set `.list` Examples / 规则集 `.list` 示例 / Regelset-Beispiele (`.list`)

---

## English (EN)

Two Surge-compatible `.list` (`format = "surge"`) rule sets verified against Kirika Core (`rule_ir::category`, `surge::rule`, and `repository_security::gate`):

| File | Header Declaration | Resolved Meta Category | Description |
| :--- | :--- | :--- | :--- |
| `privacy-trackers.list` | `#!category=trackers` | `trackers` (`L2 Declared`) | Telemetry/tracker blocking rules using `DOMAIN`, `DOMAIN-SUFFIX`, `DOMAIN-KEYWORD`, and Broad-Guard-compliant `IP-CIDR`/`IP-CIDR6` (`no-resolve`). |
| `developer-tools.list` | `#!category=routing` + `# category: services / dev` | `routing` (`L2 Declared`) | Developer tools & package registries. Kirika's 9 canonical Meta Category slugs are `ads`/`trackers`/`gambling`/`security`/`adult`/`routing`/`optimize`/`compat`/`other` (there is no `dev` slug; `services / dev` maps to `routing`). |

### Usage in `kirika.toml`

```toml
[Rule]
rules = [
  { rule-set = "demo-trackers", policy = "REJECT" },
  { rule-set = "demo-dev", policy = "Proxy" },
  { final = true, policy = "DIRECT" },
]

[Rule.sets.demo-trackers]
path = "rules/privacy-trackers.list"
format = "surge"

[Rule.sets.demo-dev]
path = "rules/developer-tools.list"
format = "surge"
```

Verify after reload:
```sh
rgst rules list --table routing --category trackers
rgst rules list --table routing --category routing
```

---

## 中文 (ZH)

两份经 Kirika Core 源码（`rule_ir::category`、`surge::rule`、`repository_security::gate`）核验的标准 `.list`（`format = "surge"`）规则集示例：

| 文件 | 头部声明 | 实际解析 Meta Category | 说明 |
| :--- | :--- | :--- | :--- |
| `privacy-trackers.list` | `#!category=trackers` | `trackers`（`L2 Declared`） | 演示隐私追踪/遥测拦截，包含 `DOMAIN`、`DOMAIN-SUFFIX`、`DOMAIN-KEYWORD` 与符合 `/8`·`/16` 安全闸门的 `IP-CIDR`/`IP-CIDR6`（`no-resolve`）。 |
| `developer-tools.list` | `#!category=routing` + `# category: services / dev` | `routing`（`L2 Declared`） | 演示开发者工具与包仓库分流。Kirika 9 类规范 Meta Category 无 `dev` slug，`services / dev` 统一映射为 **`routing`**。 |

### 在 `kirika.toml` 中引用

将 `.list` 文件放入 `<config>/rules/` 后按上方 `[Rule]` / `[Rule.sets.*]` 示例配置，重载后运行 `rgst rules list --table routing --category trackers` 验证解析结果。注意声明头必须位于文件开头前 64 行注释内。

---

## Deutsch (DE)

Zwei gegen Kirika Core (`rule_ir::category`, `surge::rule`, `repository_security::gate`) geprüfte `.list`-Regelsets (`format = "surge"`):

| Datei | Kopfzeile | Aufgelöste Meta-Kategorie | Beschreibung |
| :--- | :--- | :--- | :--- |
| `privacy-trackers.list` | `#!category=trackers` | `trackers` (`L2 Declared`) | Tracking-/Telemetrie-Filter mit `DOMAIN`, `DOMAIN-SUFFIX`, `DOMAIN-KEYWORD` und Broad-Guard-konformen `IP-CIDR`/`IP-CIDR6` (`no-resolve`). |
| `developer-tools.list` | `#!category=routing` + `# category: services / dev` | `routing` (`L2 Declared`) | Entwicklertools & Paket-Registries. Die 9 kanonischen Slugs enthalten kein `dev`; `services / dev` wird auf **`routing`** abgebildet. |

### Einbindung in `kirika.toml`
Legen Sie die `.list`-Dateien unter `<config>/rules/` ab und referenzieren Sie sie über `[Rule.sets.*]` (siehe TOML-Beispiel oben). Prüfen Sie die Auflösung mit `rgst rules list --table routing --category trackers`.
