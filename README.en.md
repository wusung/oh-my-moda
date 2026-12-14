# oh-my-moda (ommd)

[繁體中文](README.md) | **English**

oh-my-moda (ommd) is a CLI for the AI compute platform of Taiwan's Administration for Digital Industries, Ministry of Digital Affairs (moda). It works the same way as Claude Code, uses the models moda provides directly, and gets coding tasks done in your terminal.

> **Unofficial**: ommd is an unofficial project. It is not an official product of the Ministry of Digital Affairs, the Administration for Digital Industries, or Anthropic.

## Why ommd

- **Plugs straight into the moda AI compute platform** — Runs on moda's existing platform and credentials. Once installed, you can call moda's models without wiring up any third-party service. Verified: `ommd --print "Answer with a number only: 1+1=?"` prints `2`.
- **Pick any model moda provides** — `ommd --list-models` lists the models currently available (NVIDIA-Nemotron-3-Super-120B-A12B, gpt-oss-120b, Mistral-Large-3-675B-Instruct-2512, gemma-4-31B-it). Switch at any time with `--model <name>`; verified that `--model gemma-4-31B-it --print` replies normally.
- **A familiar workflow** — Product principle: Claude Code is the reference, and wherever ommd differs, Claude Code's behavior wins. Interactive chat, slash commands, and one-shot `--print` work the way Claude Code users expect.

## Status

In development. Available today: one-shot `--print` (BOOT-1 accepted), interactive chat with `--interactive`, and model selection with `--model` / `--list-models`. The tool loop and more features are in progress.

## How it is built: bootstrapped on the moda API

This project bootstraps itself on the moda API: ommd is built by a team of AI agents, and every agent except the main one calls its model through the moda API — the moda platform is used to build ommd itself.

- **Main agent**: Claude Opus 5.5.
- **Other agents**: handled by the NVIDIA-Nemotron-3-Super-120B-A12B model provided by the moda API.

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

## Settings file lookup order

Settings use single-file semantics: the first readable file in the order below takes effect; permission rules from the managed layer are merged with priority.

1. **managed settings**: `$OMMD_MANAGED_SETTINGS_FILE`; if unset, `/etc/oh-my-moda/managed-settings.json` (if it exists)
2. **`$OMMD_SETTINGS_FILE`**: highest priority when an explicit path is given
3. `./ommd.json` / `./ommd.yaml` / `./ommd.yml`
4. `./.claude/settings.json` (or yaml / yml)
5. `~/.ommd/settings.json` (or yaml / yml): user-level settings file
6. `~/.claude/settings.json` (or yaml / yml)

API key resolution order: settings `model.api_key` → `OMMD_AUTH_TOKEN` / `OMMD_API_KEY` (environment variable, or the `env` block of `~/.claude/settings.json`) → `MODA_API_KEY`.

## Roadmap

- **Desktop apps for each platform**
- **Web version**: use it in the browser
- **Desktop use (computer control)**: let the agent operate the desktop environment

## License

This project is released under the [MIT License](LICENSE).

## Trademarks and disclaimer

- Claude and Claude Code are trademarks of Anthropic. This project only follows their way of working; it is not affiliated with, endorsed by, or supported by Anthropic.
- This project is not affiliated with, endorsed by, or supported by the Ministry of Digital Affairs or the Administration for Digital Industries. moda's official announcements govern the platform's terms of service, available models, and quotas.
- Use at your own risk. Please report problems in this repo's Issues, not to moda or Anthropic support.
