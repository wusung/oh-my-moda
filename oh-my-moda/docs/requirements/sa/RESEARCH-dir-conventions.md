# Directory Conventions Research: opencode, oh-my-pi, pi-mono

## 1. Directory Trees & File Structure

### opencode (sst/opencode)
```
nix/
packages/
  ai/
  app/
  cli/
    bin/
    dev/
    script/
    src/
      commands/
        handlers/  # Individual command implementations
        commands.ts  # Command registry
    config/
  client/
  core/
    src/
      automation.ts  # Automation/scheduler system
      agent.ts       # Agent service
      session.ts     # Session management
  plugin/
    src/
      effect/        # Plugin effects (tools, models, etc.)
  tui/
    src/
      app.tsx        # Main TUI application
      index.tsx      # TUI entry point
      component/
        command-palette.tsx  # Command palette implementation
  data/
```

Top 20 source files by line count:
1. `packages/cli-rs/crates/api-types/src/types.rs` (15505 lines)
2. `packages/plugins/figma/skills/figma-use/references/plugin-api-standalone.d.ts` (10191 lines)
3. `packages/core/test/session-runner.test.ts` (8466 lines)
4. `packages/cli-rs/crates/plugin/src/script/opencode-plugin.d.ts` (6102 lines)
5. `packages/client/src/promise/generated/types.ts` (5882 lines)

### oh-my-pi (can1357/oh-my-pi)
```
.omp/
  commands/
  skills/
crates/
  builtins/
  natives/
packages/
  agent/
  ai/
  catalog/
  coding-agent/     # Primary focus
    src/
      cli.ts                    # CLI entry point
      cli-commands.ts           # Command registry
      modes/
        interactive-mode.ts     # Interactive mode implementation
      slash-commands/           # Slash command system
      capability/
        hook.ts                 # Hook capability
      session/
        agent-session.ts        # Agent session management
      config.ts                 # Configuration
  tui/
  natives/
  utils/
```

Top 20 source files by line count:
1. `packages/coding-agent/src/session/agent-session.ts` (18829 lines)
2. `crates/builtins/src/sed.rs` (11644 lines)
3. `crates/natives/src/desktop/macos/input.rs` (10685 lines)
4. `crates/builtins/src/perl/rx/ucd_data.rs` (10111 lines)
5. `packages/catalog/src/discovery/cursor-proto.ts` (8821 lines)

### pi-mono (badlogic/pi-mono)
```
apps/
  p2/                 # Plugin system
    src/
      tui/
        core-commands.ts  # Command palette implementation
  p4/
packages/
  agent/
  ai/
    catalog/
    scripts/
    src/
      providers/      # Model providers
  coding-agent/
    src/
      main.ts         # Entry point
      cli-commands.ts # Command definitions
  durable/
    src/
      harness/        # Workflow system
```

## 2. Feature Mapping Table

| Feature              | opencode                                    | oh-my-pi                                     | pi-mono                                      |
|----------------------|---------------------------------------------|----------------------------------------------|----------------------------------------------|
| **Tools**            | `packages/core/src/tool.ts`                 | `packages/coding-agent/src/tools/`           | `packages/ai/src/providers/`                 |
| **CLI Subcommands**  | `packages/cli/src/commands/commands.ts`     | `packages/coding-agent/src/cli-commands.ts`  | `packages/coding-agent/src/cli-commands.ts`  |
| **Slash Commands**   | `packages/tui/src/component/command-palette.tsx` | `packages/coding-agent/src/slash-commands/` | `apps/p2/src/tui/core-commands.ts`           |
| **Model Provider**   | `packages/ai/src/providers/` (30+ providers)| `packages/ai/src/providers/`                 | `packages/ai/src/providers/`                 |
| **Plugin/Extension** | `packages/plugin/`                          | `omp plugin` commands                        | `apps/p2/` (plugin system)                   |
| **Settings**         | `packages/*/src/config/`                    | `packages/coding-agent/src/config.ts`        | `packages/coding-agent/src/config.ts`        |
| **Hooks**            | `packages/core/src/plugin/hooks.ts`         | `packages/coding-agent/src/capability/hook.ts` | `apps/p2/docs/plugin-hooks.md`               |
| **Session/Agent Loop**| `packages/core/src/session.ts`              | `packages/coding-agent/src/session/`         | `packages/durable/src/harness/`              |
| **TUI - Welcome**    | `packages/tui/src/app.tsx`                  | `packages/tui/src/app.tsx`                   | `apps/p2/src/tui/`                           |
| **TUI - Input Box**  | `packages/tui/src/` (prompt system)         | `packages/coding-agent/src/modes/interactive-mode.ts` | `apps/p2/src/tui/`                    |
| **TUI - Bottom Bar** | `packages/tui/src/app.tsx`                  | `packages/tui/src/app.tsx`                   | `apps/p2/src/tui/`                           |
| **TUI - Tool Call Rendering** | `packages/tui/src/component/`         | `packages/coding-agent/src/modes/`           | `packages/chord/src/react/hooks.ts`          |
| **Tests**            | `packages/*/test/`                          | `packages/*/test/`                           | `packages/*/test/`, `apps/*/test/`           |

## 3. Directory/File Size Rules

### opencode
- **AGENTS.md** (multiple locations):
  - Root `/AGENTS.md`: Contains development rules including:
    - "Keep things in one function unless composable or reusable" (line 59)
    - "Validate unknown values once at the boundary that owns them" (line 60)
    - "Prefer functional array methods (flatMap, filter, map) over for loops" (line 67)
  - `/packages/cli/AGENTS.md`: CLI-specific guidelines
  - `/packages/core/AGENTS.md`: Core system guidelines

- **CONTRIBUTING.md**:
  - Development process: "bun install" then "bun dev [directory]"
  - Testing: "Run typechecks, and tests where defined, from the affected package"
  - PR requirements: "Must include at least one sentence written by you in your own words"

### oh-my-pi
- **AGENTS.md**:
  - Primary focus: "`packages/coding-agent/` is the primary focus"
  - Package structure table (lines 11-23)
  - Code quality rules:
    - "No `any` unless absolutely necessary" (line 45)
    - "**NEVER use inline imports**" (line 47)
    - "Barrel exports: prefer `export * from "./module""` (line 49)
    - "**Prompts**: never build prompts in code" (line 52)

- **CONTRIBUTING.md**:
  - PR requirements: "Every pull request body MUST include at least one sentence written by you"
  - Verification: "You MUST verify that the change works as intended"
  - "Keep each pull request to one logical change"

### pi-mono
- **AGENTS.md**:
  - Conversational style: "Keep answers short and concise", "No emojis in commits"
  - Code quality:
    - "No `any` unless absolutely necessary" (line 19)
    - "Never tell the members of a typed union apart with `in`" (line 20)
    - "**No inline imports** (`await import()`, `import("pkg").Type`, dynamic type imports)" (line 25)
  - Chord v2 Code Style (lines 34-46): Detailed formatting rules

- **CONTRIBUTING.md**:
  - "The One Rule": "You must understand your code"
  - Contribution Gate: Auto-closing of issues/PRs from new contributors
  - Before submitting PR: "npm run check && ./test.sh" must both pass

## 4. Synthesis & Recommendations for ommd

Based on the analysis of all three projects, here are the recommended directory conventions for ommd's Rust workspace:

### Recommended Directory Structure
```
oh-my-moda/
  crates/
    oh-my-moda-cli/       # CLI application (primary focus)
      src/
        commands/         # CLI command implementations
        mod.rs            # Entry point
        config.rs         # Configuration
        session/          # Session management
        agent/            # Agent system
        tools/            # Tool implementations
    oh-my-moda-agent/     # Agent runtime
    oh-my-moda-config/    # Configuration system
    oh-my-moda-hooks/     # Hook system
    oh-my-moda-model/     # Model provider abstraction
    oh-my-moda-skills/    # Skill/plugin system
    oh-my-moda-ui/        # TUI components
      welcome_screen.rs   # Welcome screen implementation
      input_box.rs        # Input box component
      bottom_bar.rs       # Bottom bar component
      tool_rendering.rs   # Tool call rendering
  src/                    # Binary entry point (optional)
```

### Key Conventions to Adopt
1. **Modular Structure**: Follow opencode's package-based organization but adapted for Rust crates
2. **CLI Command Registration**: Similar to oh-my-pi's `cli-commands.ts` pattern
3. **Slash Command System**: Implement as seen in oh-my-pi's slash-commands directory
4. **Plugin System**: Follow pi-mono's apps/p2/ plugin model with clear documentation
5. **Configuration**: Centralized config module like in all three projects
6. **Hook System**: Capability-based hooks similar to oh-my-pi's approach
7. **Session Management**: Durable session concept from opencode with state persistence
8. **TUI Components**: Separate modules for welcome screen, input, bottom bar, tool rendering
9. **Testing**: Keep tests close to implementation (`*/test/` directories)

### TypeScript-specific/N/A for Rust
- Dynamic import registries: N/A for Rust (static linking)
- NPM/Yarn workspace equivalents: Rust workspace/Cargo.toml
- TypeScript path aliases: Rust module system with `mod` and `use`
- JS-specific barrel exports: Rust re-exports with `pub use`

This structure directly maps the common patterns observed across all three reference implementations while adapting them to ommd's Rust-based architecture.