# oh my jet (ommd)

[繁體中文](README.md) | **English**

oh my jet (command: `ommd`) is a terminal coding agent written in Rust. It aims to be **a drop-in alternative to Claude Code: the same way of working, lighter on resources, with the model of your choice**.

- **Works the way you already do**: command-line options, slash commands, permission modes, `-p`, and settings files follow Claude Code. Any difference in behavior is treated as a defect.
- **Lighter and faster**: less than half the startup time, about a third of the memory, and a first request about a quarter of the size.
- **Not tied to one model**: connects to Anthropic-compatible endpoints, with more providers on the way.

> **Unofficial**: this project is not affiliated with, endorsed by, or supported by Anthropic. It is still in development and does not cover every Claude Code feature yet; see [Differences from Claude Code](#differences-from-claude-code).

## Efficiency

| Measure | oh my jet | Claude Code | Difference |
|---|---|---|---|
| Launch to first request sent | **0.23 s** | 0.53 s | 57% less |
| 30 tool steps in a row | **2.18 s** | 3.12 s | 30% less |
| Peak memory | **48 MB** | 140 MB | 66% less |
| Size of the first request | **13 KB** | 50 KB | 74% less |

How it was measured: on 2026-12-27, on one Linux machine, both ran the same read, edit, and Bash steps with `-p`. Figures are medians of 7 runs. Claude Code was 2.1.358; oh my jet was commit `14de914c0`. The model was replaced by a local test server that answers immediately, so only the program's own time is measured.

- Real work is mostly spent waiting for the model. With the same model, **the difference in total task time is much smaller than in this table**.
- Part of the smaller request size comes from having fewer built-in tools today.
- The memory savings matter most when you run several agents at once.

## Quick start

No install package has been released yet. Install from source with the [development and build guide](docs/development.md) (Traditional Chinese), then set a model source:

```bash
export OMMD_BASE_URL=<URL of an Anthropic-compatible endpoint>
export OMMD_API_KEY=<API key>
export OMMD_MODEL=<model name>
```

Then use it as you would Claude Code:

```bash
ommd                              # interactive mode; /exit to leave
ommd "Explain this project"       # interactive mode with a first question
ommd -p "Answer with a number only: 1+1=?"   # one-shot: exits after answering
ommd -p "List the TODOs" --output-format json
ommd -c                           # continue the latest conversation in this folder
ommd --list-models                # list the models the endpoint provides
ommd --help
```

## Moving from Claude Code

| What you have | In oh my jet |
|---|---|
| `~/.claude/settings.json`, `.claude/settings.json`, `.claude/settings.local.json` | Read as is; keys that are not supported yet have no effect |
| `.claude/skills/`, `~/.claude/skills/` | Read as is; the model decides when to use them |
| `.mcp.json` | Local (stdio) servers work, after you approve them once |
| `CLAUDE.md` | **Not read**; put its content in `AGENTS.md` |
| `ANTHROPIC_*` environment variables | Use the matching `OMMD_*` variables |

## Differences from Claude Code

| Feature | Status |
|---|---|
| Reading and writing files, searching, running commands | ✅ Available |
| Interactive mode, `-p`, JSON output, continuing conversations | ✅ Available |
| Code review with `/code-review` | ✅ Available |
| Permission modes and rules, sandbox | 🟡 Available, with known gaps |
| Subagents, skills, MCP, plugins, background sessions | 🟡 Partial |
| Hooks | 🟡 `PreToolUse`, `Stop`, and `Interrupt` only |
| Cursor movement, input history, multi-line input, `/` menu | ⏳ In progress or planned |
| `@file`, custom commands in `.claude/commands`, remote MCP | ⏳ Planned |
| Background commands, web search, image and PDF input | ⏳ Planned |

Changes and known limitations for each version are in the [changelog](docs/changelog.md) (Traditional Chinese).

**Security note**: do not treat permission rules and the sandbox as your only protection. Run ommd in a container or virtual machine when working on projects you do not trust.

## Model sources

| Model source | Status | Notes |
|---|---|---|
| Anthropic-compatible endpoints | ✅ Available | Set with `OMMD_BASE_URL`; not every endpoint has been verified |
| OpenAI-compatible endpoints (API key) | ⏳ Planned | Coming first. OpenAI, Google Gemini, xAI, Groq, Mistral, DeepSeek, and gateways such as OpenRouter and LiteLLM |
| Local models | ⏳ Planned | Ollama, LM Studio, vLLM; no API key needed |
| OpenAI (ChatGPT subscription) | ⏳ Planned | Sign in with a ChatGPT account |
| Anthropic's own API (API key) | ⏳ Planned | Signing in with a Claude subscription is not supported |
| Azure, Amazon Bedrock, Google Vertex | ⏳ Planned | API keys first for Azure and Bedrock; Vertex requires cloud identity sign-in |
| GitHub Copilot | ⏳ Under evaluation | Support is not confirmed yet |
| Claude subscriptions, Google AI Ultra, SuperGrok, GitLab Duo | ➖ Not supported | The terms do not allow it, or the provider offers no supported way for third-party CLIs |

Some providers' coding plans restrict which tools may use them or forbid automation; check the terms before use.

The codex / gemini / cursor sources of `ommd import` **import settings**; they do not give access to those providers' models.

## Settings

Settings files are **merged**: for the same key, the higher-precedence file wins, while permission rules from all files are combined. From highest to lowest:

1. Managed (organization) settings
2. The file named by `$OMMD_SETTINGS_FILE`
3. `./.claude/settings.local.json`
4. `./ommd.json`
5. `./.claude/settings.json`
6. `~/.ommd/settings.json`
7. `~/.claude/settings.json`

Items 4 to 7 also accept yaml / yml. A few settings are not merged or are accepted only from certain files; the managed settings path and API key order are in the [usage guide](docs/usage.md) (Traditional Chinese). `ommd auth status` shows which key source is in use.

**Conversations are kept for 30 days by default**: at startup, conversations and plan files unused for longer than that are deleted automatically and can no longer be continued. To keep them longer, raise this value (an integer of 1 or more):

```json
{ "cleanupPeriodDays": 3650 }
```

## How it is built

oh my jet is built by a team of AI agents. The main agent uses Claude; the others mainly use NVIDIA Nemotron models. ommd has also started fixing its own code, and its work must pass the same automated tests and review before it is merged.

Longer-term goals include desktop apps, a web version, cloud execution, and desktop use (operating the desktop environment). IDE extensions are not planned.

## License

This project is released under the [MIT License](LICENSE).

## Trademarks and disclaimer

- Claude and Claude Code are trademarks of Anthropic. This project only follows their way of working; it is not affiliated with, endorsed by, or supported by Anthropic.
- Other product and company names are trademarks of their respective owners, mentioned only to describe planned support or import sources; this project is not affiliated with them.
- Use at your own risk. Please report problems in this repo's Issues, not to Anthropic support.
