# Shirabe Examples

> Languages: [English](#english) · [中文](#中文) · [Deutsch](#deutsch)  
> Documentation: [https://docs.shirabe.de/](https://docs.shirabe.de/) · Reference: [https://docs.shirabe.de/reference](https://docs.shirabe.de/reference)

---

## English

Official example templates, scripts, rulesets, profiles, themes, icon packs, and security scanner rules for **Shirabe** and **Kirika Core**. Every `.json` file is pure valid JSON (no comments), and every `.toml` file passes strict TOML parsing and applicable `rgst` validators.

### Directory Index

| Folder | Contents |
|---|---|
| [`js/`](js/) | JavaScript scripting examples |
| [`wasm/`](wasm/) | WebAssembly extension / script examples |
| [`guard-charm/`](guard-charm/) | Supply-Chain Guard charm examples |
| [`module-and-rewrite/`](module-and-rewrite/) | Module and HTTP rewrite examples |
| [`ruleset/`](ruleset/) | Rule set examples |
| [`ruleset-source/`](ruleset-source/) | Rule set source definitions and build inputs |
| [`subscription/`](subscription/) | Subscription examples |
| [`scanner/`](scanner/) | Pure-JSON declarative custom package-manager scanner rules (`metadata`, `toml`, `json`, `lines`) with `rgst guard scanner validate` commands |
| [`custom-external-nodes/`](custom-external-nodes/) | Declarative external CLI node templates (`ssh`, `cloudflared`) validated via `rgst cli-template validate` |
| [`themes/`](themes/) | Dual-variant colors-only theme (`slate-amber.toml`, WCAG 2.1 AA) and Theme Store index (`themes.json`) |
| [`icon-pack/`](icon-pack/) | Minimal dual-style icon pack (`manifest.json`, SVG, 40×40 RGBA PNG) |
| [`profiles/`](profiles/) | `kirika.toml` profiles, `device.toml` cloud-sync snippets, `[Redaction]` rules, and Dainsleif Android SSL-unpinning configs |
| [`skills/shirabe-dev/`](skills/shirabe-dev/) | Open-standard AI Agent Skill (`npx skills add`) covering all Shirabe/Kirika extension & declarative authoring formats |

### AI Agent Skill (`npx`)

Install the developer skill for Claude Code, Codex, Cursor, Antigravity, or any Agent Skills compatible coding agent:

```bash
npx skills add ShirabeNetwork/Shirabe-Examples --skill shirabe-dev
```

### Links

- Official Docs: [https://docs.shirabe.de/](https://docs.shirabe.de/)
- Technical Reference: [https://docs.shirabe.de/reference](https://docs.shirabe.de/reference)
- Agent Skill Guide: [https://docs.shirabe.de/reference/agent-skill](https://docs.shirabe.de/reference/agent-skill)
- License: [LICENSE](LICENSE)

---

## 中文

**Shirabe** 与 **Kirika Core** 官方示例仓库，收录脚本、规则集、配置文件、主题方案、图标包、外部 CLI 节点模板与供应链扫描规则。所有 `.json` 文件均为纯合法 JSON（不含注释），所有 `.toml` 文件均通过标准 TOML 解析与对应 `rgst` 校验器验证。

### 目录索引

| 目录 | 说明 |
|---|---|
| [`js/`](js/) | JavaScript 脚本示例 |
| [`wasm/`](wasm/) | WebAssembly 扩展示例 |
| [`guard-charm/`](guard-charm/) | Supply-Chain Guard Charm 示例 |
| [`module-and-rewrite/`](module-and-rewrite/) | 模块与 HTTP 重写示例 |
| [`ruleset/`](ruleset/) | 规则集示例 |
| [`ruleset-source/`](ruleset-source/) | 规则集源定义与构建示例 |
| [`subscription/`](subscription/) | 订阅示例 |
| [`scanner/`](scanner/) | 纯 JSON 声明式自定义包管理器扫描规则（`metadata` / `toml` / `json` / `lines`）及 `rgst guard scanner validate` 校验命令 |
| [`custom-external-nodes/`](custom-external-nodes/) | 声明式外部 CLI 节点模板（`ssh`、`cloudflared`），附 `rgst cli-template validate` 离线校验命令 |
| [`themes/`](themes/) | 深浅双变体纯颜色主题（`slate-amber.toml`，通过 WCAG 2.1 AA）与主题市场索引（`themes.json`） |
| [`icon-pack/`](icon-pack/) | 最小双风格图标包示例（`manifest.json`、SVG、40×40 透明 RGBA PNG） |
| [`profiles/`](profiles/) | `kirika.toml` 配置示例、`device.toml` 云同步片段、`[Redaction]` 脱敏规则与 Dainsleif Android 配置模板 |
| [`skills/shirabe-dev/`](skills/shirabe-dev/) | 支持 `npx skills add` 一键安装的 AI Agent 开发技能包，覆盖全部 Shirabe / Kirika 扩展与声明式格式 |

### AI Agent 开发技能包（`npx` 一键安装）

为 Claude Code、Codex、Cursor、Antigravity 等支持 Agent Skills 开放标准的编程助手安装开发规范：

```bash
npx skills add ShirabeNetwork/Shirabe-Examples --skill shirabe-dev
```

### 相关链接

- 官方文档：[https://docs.shirabe.de/zh](https://docs.shirabe.de/zh)
- 参考手册：[https://docs.shirabe.de/zh/reference](https://docs.shirabe.de/zh/reference)
- Agent Skill 说明：[https://docs.shirabe.de/zh/reference/agent-skill](https://docs.shirabe.de/zh/reference/agent-skill)
- 许可证：[LICENSE](LICENSE)

---

## Deutsch

Offizielle Beispielsammlung für **Shirabe** und **Kirika Core** mit Skripten, Regelsätzen, Profilen, Themes, Icon-Packs, externen CLI-Node-Vorlagen und Scanner-Regeln. Alle `.json`-Dateien sind reines, gültiges JSON (ohne Kommentare), und alle `.toml`-Dateien bestehen standardkonformes TOML-Parsing sowie die zugehörigen `rgst`-Prüfungen.

### Verzeichnisübersicht

| Ordner | Inhalt |
|---|---|
| [`js/`](js/) | JavaScript-Skriptbeispiele |
| [`wasm/`](wasm/) | WebAssembly-Erweiterungsbeispiele |
| [`guard-charm/`](guard-charm/) | Supply-Chain-Guard-Charm-Beispiele |
| [`module-and-rewrite/`](module-and-rewrite/) | Modul- und HTTP-Rewrite-Beispiele |
| [`ruleset/`](ruleset/) | Regelsatz-Beispiele |
| [`ruleset-source/`](ruleset-source/) | Regelsatz-Quellen und Build-Eingaben |
| [`subscription/`](subscription/) | Abonnement-Beispiele |
| [`scanner/`](scanner/) | Rein JSON-konforme deklarative Scanner-Regeln (`metadata`, `toml`, `json`, `lines`) mit `rgst guard scanner validate`-Befehlen |
| [`custom-external-nodes/`](custom-external-nodes/) | Deklarative externe CLI-Node-Vorlagen (`ssh`, `cloudflared`), geprüft mit `rgst cli-template validate` |
| [`themes/`](themes/) | Reines Farb-Theme mit Dunkel-/Hell-Variante (`slate-amber.toml`, WCAG 2.1 AA) und Theme-Store-Index (`themes.json`) |
| [`icon-pack/`](icon-pack/) | Minimales Dual-Style-Icon-Pack (`manifest.json`, SVG, 40×40 RGBA-PNG) |
| [`profiles/`](profiles/) | `kirika.toml`-Profile, `device.toml`-Cloud-Sync-Ausschnitte, `[Redaction]`-Regeln und Dainsleif-Android-Konfigurationen |
| [`skills/shirabe-dev/`](skills/shirabe-dev/) | Offenes AI-Agent-Skill (`npx skills add`) für alle Shirabe-/Kirika-Erweiterungen und deklarativen Formate |

### AI Agent Skill (`npx`)

Installieren Sie das Entwickler-Skill für Claude Code, Codex, Cursor, Antigravity oder kompatible Coding-Agents:

```bash
npx skills add ShirabeNetwork/Shirabe-Examples --skill shirabe-dev
```

### Links

- Offizielle Dokumentation: [https://docs.shirabe.de/de](https://docs.shirabe.de/de)
- Technische Referenz: [https://docs.shirabe.de/de/reference](https://docs.shirabe.de/de/reference)
- Agent-Skill-Anleitung: [https://docs.shirabe.de/de/reference/agent-skill](https://docs.shirabe.de/de/reference/agent-skill)
- Lizenz: [LICENSE](LICENSE)
