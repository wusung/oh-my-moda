# oh-my-moda (ommd)

[繁體中文](README.md) | **English**

oh-my-moda (ommd) is a terminal coding-agent CLI. Its goal is to **match Claude Code's features and interface, and let you use that interface with models from different sources** (moda, OpenAI Codex, GitHub Copilot, and others).

> **Unofficial**: ommd is an unofficial project. It is not an official product of Anthropic, OpenAI, GitHub, the Ministry of Digital Affairs, or the Administration for Digital Industries.

## Goals

1. **Feature and interface parity with Claude Code** — Command-line options, interactive screen, slash commands, `-p` semantics, and settings locations follow Claude Code; any difference is treated as a defect. Claude Code users can start right away.
2. **Swappable models** — One interface, with models from whichever provider you need, without switching tools.

## Model sources

| Model source | Status | Notes |
|---|---|---|
| moda AI compute platform | ✅ Available | Default source; `ommd --list-models` lists the models |
| OpenAI-compatible endpoints (API key) | ⏳ Planned | Coming first. OpenAI, Google Gemini, xAI, Groq, Mistral, DeepSeek, and gateways such as OpenRouter and LiteLLM |
| Local models | ⏳ Planned | Ollama, LM Studio, vLLM; no API key needed |
| OpenAI (ChatGPT subscription) | ⏳ Planned | Sign in with a ChatGPT account; cannot log in or call it yet |
| Anthropic (API key) | ⏳ Planned | Signing in with a Claude subscription is not supported |
| Azure, Amazon Bedrock | ⏳ Planned | API keys first; cloud identity sign-in is planned separately |
| Google Vertex | ⏳ Planned | Requires cloud identity sign-in |
| GitHub Copilot | ⏳ Under evaluation | Support is not confirmed yet |
| Google AI Ultra, SuperGrok, GitLab Duo, Claude subscriptions | ➖ Not supported | The terms do not allow it, or the provider offers no supported way for third-party CLIs |

Some providers' coding plans restrict which tools may use them or forbid automation; check the terms before use.

`ommd auth login` currently offers `moda` only. `OMMD_BASE_URL` can point to another Anthropic-compatible endpoint, but this project has not verified them one by one. Each provider is integrated only through authentication its terms allow; for example, Claude models require an Anthropic API key, and using Claude subscription OAuth credentials with ommd is not supported.

The codex / gemini / cursor sources of `ommd import` **import settings**; they do not give access to those providers' models.

## Status

In development. Usable today: interactive mode, one-shot `--print`, model selection, tool calls, permission rules, hooks, MCP, plugins, background sessions, and sandboxing. Parity with Claude Code is still being verified feature by feature, so rely on actual behavior. Known limitations and security notes for each version are in the [changelog](docs/changelog.md) (Traditional Chinese).

Permission rules and the sandbox still have known gaps, so do not treat them as your only protection. Run ommd in a container or virtual machine when working on projects you do not trust.

## How it is built

ommd is built by a team of AI agents. The main agent uses Claude; the others mainly use NVIDIA Nemotron models, at first through the moda API and, since 2026-12-12, through NVIDIA NIM.

## Installation

No public install package has been released yet. To install from source, see the [development and build guide](docs/development.md) (Traditional Chinese).

## Basic usage

```bash
# Show help
ommd --help

# Show version
ommd --version

# One-shot question: exits after answering
ommd --print "Answer with a number only: 1+1=?"

# Interactive mode (exit with /exit)
ommd --interactive

# List the models moda provides
ommd --list-models

# Choose a model
ommd --model <model-name> --print "Hello"
```

## Settings file precedence

Since v0.10.0, settings files are **merged**: for the same key, the higher-precedence file wins, while permission rules from all files are combined. v0.9.0 and earlier use only the first file found. From highest to lowest:

1. **managed (organization)**: `/etc/oh-my-moda/managed-settings.json`; `$OMMD_MANAGED_SETTINGS_FILE` can name another file, which from v0.11.0 is used only when the first does not exist
2. The file named by `$OMMD_SETTINGS_FILE`
3. `./.claude/settings.local.json`
4. `./ommd.json` (or yaml / yml)
5. `./.claude/settings.json` (or yaml / yml)
6. `~/.ommd/settings.json` (or yaml / yml)
7. `~/.claude/settings.json` (or yaml / yml)

A few settings are not merged, or are accepted only from certain files; see the [usage guide](docs/usage.md) (Traditional Chinese).

API key order: `providers.<id>.apiKey` or `model.api_key` in settings → credentials saved by `ommd auth login` → the environment variables `OMMD_AUTH_TOKEN`, `OMMD_API_KEY`, `MODA_API_KEY`. `ommd auth status` shows which source is in use.

### Session retention (`cleanupPeriodDays`)

At startup, ommd deletes session transcripts and plan files older than the retention period in the background, without asking. The default is **30 days**; deleted sessions no longer appear in `--resume` or `--continue`. To keep them longer, set a larger value:

```json
{ "cleanupPeriodDays": 3650 }
```

The value must be an integer of 1 or more; anything else stops ommd from starting.

## Roadmap

Besides the model sources above: desktop apps for each platform, a web version, cloud execution (the agent runs in a remote isolated environment), and desktop use (operating the desktop environment). IDE extensions are not planned.

## License

This project is released under the [MIT License](LICENSE).

## Trademarks and disclaimer

- Claude and Claude Code are trademarks of Anthropic. This project only follows their way of working; it is not affiliated with, endorsed by, or supported by Anthropic.
- OpenAI Codex, GitHub Copilot, GitLab, xAI, Gemini, and Cursor are trademarks of their respective owners, mentioned only to describe planned support or import sources; this project is not affiliated with them.
- This project is not affiliated with, endorsed by, or supported by the Ministry of Digital Affairs or the Administration for Digital Industries. moda's official announcements govern the platform's terms of service, available models, and quotas.
- Use at your own risk. Please report problems in this repo's Issues, not to moda or Anthropic support.
