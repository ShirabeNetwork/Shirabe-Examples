---
name: shirabe-dev
description: "Author, validate, and debug Shirabe & Kirika extensions and declarative assets: KirikaScript JS, proxy-wasm 0.2.1 + kirika_* WASM plugins, Guard Charms, declarative package scanners (jaq), native modules (module.toml), HTTP rewrites (http_rewrite), rulesets & ruleset sources, node subscriptions, external CLI node templates, themes, and icon packs. Use whenever the user asks to write, convert, review, or validate any Shirabe/Kirika script, plugin, module, rewrite, ruleset, subscription, scanner, CLI node template, theme, or icon pack."
license: Apache-2.0
compatibility: Works with any Agent Skills compatible coding agent. Optional local validation uses Shirabe's first-party CLI `rgst` (`/Applications/Shirabe.app/Contents/Helpers/rgst` on macOS).
metadata:
  author: ShirabeNetwork
  version: "1.0.0"
  repository: https://github.com/ShirabeNetwork/Shirabe-Examples
  docs: https://docs.shirabe.de/reference
---

# Shirabe & Kirika Extension Development

Progressive-disclosure reference skill for authoring and validating declarative assets and sandboxed extensions for **Shirabe** and **Kirika Core**. Read **only** the reference document matching the artifact you are building or reviewing.

## Reference Routing Table

| Task / Artifact | Read On Demand | Key Formats & Entrypoints |
|---|---|---|
| KirikaScript JS (`http-request`, `http-response`, `cron`, `event`) | [references/js-and-wasm.md](references/js-and-wasm.md) | `// ==KirikaScript==`, 15 `$` globals, `JsonNode` Tape JSON, 8 `@grant`, 14+3 `@arg` |
| WebAssembly MITM plugins (`wasm32-unknown-unknown`) | [references/js-and-wasm.md](references/js-and-wasm.md) | `kirika-manifest` (`schema = 1`), 22 frozen `"env"` imports (14 + 8), `#![no_std]` build |
| Guard Charm offline security plugins (JS / WASM) | [references/guard-charm-and-scanner.md](references/guard-charm-and-scanner.md) | `// ==KirikaCharm==`, `kirika-charm`, `prefilter`, 43 `@input`, 8 KiB Verdict, Table C |
| Declarative package scanners (`jaq`) | [references/guard-charm-and-scanner.md](references/guard-charm-and-scanner.md) | 8 KiB strict JSON, `json`/`toml`/`metadata`/`lines`, `batch`/`per_file`, `{name,version,path}` |
| Native modules (`module.toml`) | [references/module-rewrite-and-rules.md](references/module-rewrite-and-rules.md) | `schema = 1`, `[module]`, `[mitm]`, `[slots]`, `[[scripts]]`, `[[rewrites]]`, `[[rules]]` |
| Declarative HTTP rewrites (`http_rewrite`) | [references/module-rewrite-and-rules.md](references/module-rewrite-and-rules.md) | Zero-regex URL match (`$0`/`$1`), 9 verb families, `body-jq-*`, `# @disabled` |
| Rulesets (`.list`) & ruleset source subscriptions | [references/module-rewrite-and-rules.md](references/module-rewrite-and-rules.md) | `[Rule.sets.*]` / `[DNS.sets.*]`, 13 `SetFormat` values, `#!category=` header |
| Node subscriptions & native `[Proxy.*]` definitions | [references/module-rewrite-and-rules.md](references/module-rewrite-and-rules.md) | `[Subscription.*]`, `outbound_toml`, overlays, HTTPS-only & anti-CLI-injection |
| External CLI node templates (v1) | [references/cli-template-and-appearance.md](references/cli-template-and-appearance.md) | `schema_version = 1`, `[binary]`, `[capabilities]`, `[runtime]`, 12 `[[params]]`, `[[env_params]]` |
| Themes (`.toml` & Theme Store `themes.json`) | [references/cli-template-and-appearance.md](references/cli-template-and-appearance.md) | `format = 1`, 21 color tokens, WCAG 2.1 AA, locked `status_danger` |
| Icon packs (`manifest.json`, `.zip`, Qure JSON) | [references/cli-template-and-appearance.md](references/cli-template-and-appearance.md) | `schema_version = 1`, SVG sanitization, 16/24/40 px PNGs, Qure compatibility |

## Universal Kirika Engineering Invariants

1. **Fail-closed unknown keys**: Unknown keys in `// ==KirikaScript==`, `kirika-manifest`, `// ==KirikaCharm==`, `kirika-charm`, scanner JSON, `module.toml`, `cli_template` v1, `[Subscription.*]`, and `[Proxy.*]` are rejected outright (exceptions: theme `.toml` silently ignores unknown keys into `ignored_keys` and locks danger red).
2. **Zero shell & loopback-only CLI templates**: External CLI node templates exec `argv` directly with no shell, forbid shell/interpreter executables (`sh`, `bash`, `zsh`, `cmd`, `powershell`, `env`, `busybox`, etc.), forbid `0.0.0.0`/`[::]`/`::`/`*`, and must bind `127.0.0.1` with `{{allocated_port}}`. External node subscriptions can never import `cli_template` nodes.
3. **Zero WASI, zero re-entrancy, macOS Pulley**: WASM plugins and Charms forbid WASI and Component Model imports. Inside `proxy_on_memory_allocate`, never call any `"env"` import (immediate Trap). On macOS, Kirika forces zero-JIT `Pulley` execution (same limits and ABI as Linux/Windows `Cranelift`).
4. **No `$network` and no DOM `URL` in JS**: KirikaScript does **not** inject Surge's `$network`, `URL`, or `URLSearchParams`. Use `$event` (`@type event`), `$url.parse()`, and `$query.{parse,stringify}()`.
5. **No `.sgmodule` import**: Only native `module.toml` / `.zip` and line-oriented `http_rewrite` rules are supported. Surge `.sgmodule`, Loon `.plugin`, and Stash `.stoverride` are rejected. Do **not** write `[[Rewrite]]` headers in standalone rewrite files.
6. **Pure valid JSON without comments**: Every `.json` file (scanner rules, `themes.json`, `manifest.json`, verdict examples, Qure JSON) must be strict RFC 8259 JSON with zero comments or trailing commas.
7. **Keep top manifests intact in examples**: Put explanatory notes or multilingual comments at the **bottom** of `.js`, `.toml`, or `.list` files—never above or inside `// ==KirikaScript==` or `// ==KirikaCharm==` header blocks (blank lines and non-comment lines inside headers are rejected).
8. **Offline-first secrets & privacy**: Never hardcode real credentials; mark secrets with `cookie` (`@arg`), `secret` (`[[params]]`), or `sensitive = true` (`[[env_params]]`). Never pass sensitive URIs via argv (`rgst node import` reads from `stdin`).
9. **Honest threat intel & fail-open Charms**: Package scanners report `unknown` whenever local Sterngazer intel is missing/unfresh or does not cover the ecosystem. Guard Charms cannot make network calls, cannot inject `value` into `evidence[]`, and fail open to `Pass` on runtime faults (with health penalty).
10. **Verify exact field names before finalizing**: Never invent fields, grants, imports, or formats outside the tables in `references/*.md` and the official docs.

## Live Validation Commands (`rgst`)

On macOS, `rgst` lives at `/Applications/Shirabe.app/Contents/Helpers/rgst` (or `rgst` if on `PATH`):

```sh
# Declarative package scanner (read-only, zero subprocesses, no OS password)
rgst --json guard scanner validate rule.json
rgst guard scanner preview rule.json --input "$HOME/.cargo/.crates.toml"
rgst guard scanner scan rule.json --input "$HOME/.cargo/.crates.toml" --json

# External CLI node template (offline static validation, no binary executed)
rgst --json cli-template validate ./template.toml
rgst cli-template probe <template-id>
rgst cli-template evaluate <template-id> --param host=bastion.example.com --param port=22

# MITM WASM plugin upload, inspect, approve, enable
rgst script upload ./plugin.wasm
rgst script show <plugin-name> --json
rgst script approve <plugin-name> --file ./plugin.wasm --grant modify-request
rgst script enable <plugin-name>

# Native nodes (dry-run before import; chmod 600 on files containing secrets)
rgst node add --file sample-nodes.toml --dry-run
```

## Official Resources

- Examples repository: <https://github.com/ShirabeNetwork/Shirabe-Examples>
- Technical reference: <https://docs.shirabe.de/reference>
- Documentation home: <https://docs.shirabe.de/>
