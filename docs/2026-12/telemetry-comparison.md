# Telemetry in other developer tools

Checked on 2026-12-16, for issue #597 ("why does my formatter send telemetry data?").
"Default" is what happens with no user setting.

## Formatters and linters

| Tool | Default | What it sends | Source |
| --- | --- | --- | --- |
| Prettier | No telemetry | Nothing. A search of the source for "telemetry" finds only a TypeScript type name. | [prettier/prettier](https://github.com/prettier/prettier) (code search) |
| Black | No telemetry | Nothing. A code search for "telemetry" finds no hit. | [psf/black](https://github.com/psf/black) (code search) |
| rustfmt | No telemetry | Nothing. A code search for "telemetry" finds no hit. | [rust-lang/rustfmt](https://github.com/rust-lang/rustfmt) (code search) |
| Ruff | No telemetry in the formatter or linter | Nothing. The only hits are about the `ty` checker docs, not data collection. | [astral-sh/ruff](https://github.com/astral-sh/ruff) (code search) |
| gofmt | Local counters only. Upload is off. | Part of the Go toolchain: counters stay on the computer unless the user runs `go telemetry on`. | [go.dev/doc/telemetry](https://go.dev/doc/telemetry) |

## Other popular tools

| Tool | Default | What it sends | Opt out | Source |
| --- | --- | --- | --- | --- |
| npm | No telemetry found | Nothing. A code search of the CLI finds only unrelated docs text. | not needed | [npm/cli](https://github.com/npm/cli) (code search) |
| Go toolchain | Local only. Upload is opt-in. | With `go telemetry on`: an approved subset of counters. | `go telemetry off` | [go.dev/doc/telemetry](https://go.dev/doc/telemetry) |
| Angular CLI | Opt-in. Nothing is collected without consent. | Usage statistics, only after consent. | `ng analytics disable` | [angular.dev/cli/analytics](https://angular.dev/cli/analytics) |
| Nuxt | Asks on first run | Command, Nuxt and Node versions, general machine information. | `nuxt telemetry disable`, `NUXT_TELEMETRY_DISABLED=1` | [nuxt/telemetry](https://github.com/nuxt/telemetry) |
| Homebrew | On, after a notice is shown | Anonymous aggregate analytics (command and option names, install options). | `brew analytics off`, `HOMEBREW_NO_ANALYTICS=1` | [docs.brew.sh/Analytics](https://docs.brew.sh/Analytics) |
| Next.js | On (opt-out) | Anonymous usage data (commands, versions, OS). | `next telemetry disable`, `NEXT_TELEMETRY_DISABLED=1` | [nextjs.org/telemetry](https://nextjs.org/telemetry) |
| .NET SDK / CLI | On (opt-out) | Usage data and exception information. | `DOTNET_CLI_TELEMETRY_OPTOUT=1` | [learn.microsoft.com](https://learn.microsoft.com/dotnet/core/tools/telemetry) |
| Turborepo | On (opt-out) | Machine information (CPUs, OS, CI or not) and workspace count. | `turbo telemetry disable`, `TURBO_TELEMETRY_DISABLED=1`, `DO_NOT_TRACK=1` | [turborepo.dev/docs/telemetry](https://turborepo.dev/docs/telemetry) |
| Astro | On (opt-out) | Anonymous usage data. | `astro telemetry disable`, `ASTRO_TELEMETRY_DISABLED=1` | [astro.build/telemetry](https://astro.build/telemetry/) |
| VS Code | On (opt-out), level `all` | Usage data, errors and crashes. | `telemetry.telemetryLevel: off` | [code.visualstudio.com](https://code.visualstudio.com/docs/configure/telemetry) |

## What this shows

- No major formatter checked here sends telemetry by default.
  Prettier, Black, rustfmt and Ruff have none. gofmt only counts locally.
- Opt-out telemetry is common in frameworks, package managers (Homebrew) and IDEs.
- Go and Angular, tools from large vendors, chose opt-in.
  Go first proposed opt-out, then changed to opt-in after public feedback
  ([discussion](https://github.com/golang/go/discussions/58409)).

## Limits of this check

- "No telemetry" for Prettier, Black, rustfmt, Ruff and npm comes from GitHub code search, not from a policy page.
  Code search can miss a differently named feature.
- The VS Code default level `all` is from third-party reports. The official page lists the levels but its text that I read does not state the default.
- Yarn, Gatsby and Capacitor were not verified.
