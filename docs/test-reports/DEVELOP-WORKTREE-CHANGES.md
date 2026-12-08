# DEVELOP-WORKTREE-CHANGES 測試報告

## 測試結果
- cargo test --workspace --no-fail-fast: 全部通過

## 詳細輸出
warning: virtual workspace defaulting to `resolver = "1"` despite one or more workspace members being on edition 2024 which implies `resolver = "3"`
  |
  = note: to keep the current resolver, specify `workspace.resolver = "1"` in the workspace root's manifest
  = note: to use the edition 2024 resolver, specify `workspace.resolver = "3"` in the workspace root's manifest
  = note: for more details see https://doc.rust-lang.org/cargo/reference/resolver.html#resolver-versions
warning: unused import: `std::collections::HashMap`
 --> crates/oh-my-moda-agent/src/tool/sendmessage.rs:4:5
  |
4 | use std::collections::HashMap;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: unused import: `IsolationMode`
 --> crates/oh-my-moda-agent/src/tool/sendmessage.rs:7:40
  |
7 | use crate::subagent::{SubagentManager, IsolationMode};
  |                                        ^^^^^^^^^^^^^

warning: unused import: `std::sync::OnceLock`
  --> crates/oh-my-moda-agent/src/tool_render.rs:16:5
   |
16 | use std::sync::OnceLock;
   |     ^^^^^^^^^^^^^^^^^^^

warning: unused variable: `hook_cwd`
   --> crates/oh-my-moda-agent/src/loop_.rs:811:17
    |
811 |             let hook_cwd = std::env::current_dir()
    |                 ^^^^^^^^ help: if this is intentional, prefix it with an underscore: `_hook_cwd`
    |
    = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

warning: unused variable: `tool_call_id`
   --> crates/oh-my-moda-agent/src/loop_.rs:462:9
    |
462 |         tool_call_id: &str,
    |         ^^^^^^^^^^^^ help: if this is intentional, prefix it with an underscore: `_tool_call_id`

warning: unused variable: `hook_cwd`
   --> crates/oh-my-moda-agent/src/loop_.rs:463:9
    |
463 |         hook_cwd: &str,
    |         ^^^^^^^^ help: if this is intentional, prefix it with an underscore: `_hook_cwd`

warning: unused variable: `agent`
   --> crates/oh-my-moda-agent/src/slash_commands.rs:424:66
    |
424 |     async fn handle_teleport_subcommand(&self, parts: Vec<&str>, agent: &mut Agent) -> anyhow::Result<Option<String>> {
    |                                                                  ^^^^^ help: if this is intentional, prefix it with an underscore: `_agent`

warning: variable does not need to be mutable
   --> crates/oh-my-moda-agent/src/tool_render.rs:196:13
    |
196 |         let mut chars = sanitized_name.chars();
    |             ----^^^^^
    |             |
    |             help: remove this `mut`
    |
    = note: `#[warn(unused_mut)]` (part of `#[warn(unused)]`) on by default

warning: unused variable: `status`
   --> crates/oh-my-moda-agent/src/tool_render.rs:221:25
    |
221 |             if let Some(status) = map.get("status").and_then(Value::as_i64) {
    |                         ^^^^^^ help: if this is intentional, prefix it with an underscore: `_status`

warning: variable does not need to be mutable
   --> crates/oh-my-moda-agent/src/tool_render.rs:308:17
    |
308 |             let mut chars = sanitized.chars();
    |                 ----^^^^^
    |                 |
    |                 help: remove this `mut`

warning: method `as_any` is never used
  --> crates/oh-my-moda-agent/src/tool/sendmessage.rs:23:8
   |
17 | impl SendMessageTool {
   | -------------------- method in this implementation
...
23 |     fn as_any(&self) -> &dyn Any {
   |        ^^^^^^
   |
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: call to `.clone()` on a reference in this situation does nothing
  --> crates/oh-my-moda-agent/src/loop_.rs:72:55
   |
72 |         text: format!("{}{}\n{}", prefix, tool_call_id.clone(), content),
   |                                                       ^^^^^^^^ help: remove this redundant call
   |
   = note: the type `str` does not implement `Clone`, so calling `clone` on `&str` copies the reference, which does not do anything and can be removed
   = note: `#[warn(noop_method_call)]` on by default

warning: call to `.clone()` on a reference in this situation does nothing
   --> crates/oh-my-moda-agent/src/loop_.rs:345:48
    |
345 |                     "tool_use_id": tool_call_id.clone(),
    |                                                ^^^^^^^^ help: remove this redundant call
    |
    = note: the type `str` does not implement `Clone`, so calling `clone` on `&str` copies the reference, which does not do anything and can be removed

warning: call to `.clone()` on a reference in this situation does nothing
   --> crates/oh-my-moda-agent/src/loop_.rs:356:55
    |
356 |         messages.push(tool_result_message(tool_call_id.clone(), content.clone(), is_error));
    |                                                       ^^^^^^^^ help: remove this redundant call
    |
    = note: the type `str` does not implement `Clone`, so calling `clone` on `&str` copies the reference, which does not do anything and can be removed

warning: call to `.clone()` on a reference in this situation does nothing
   --> crates/oh-my-moda-agent/src/loop_.rs:357:45
    |
357 |         self.record_tool_result(tool_call_id.clone(), &content);
    |                                             ^^^^^^^^ help: remove this redundant call
    |
    = note: the type `str` does not implement `Clone`, so calling `clone` on `&str` copies the reference, which does not do anything and can be removed

warning: call to `.clone()` on a reference in this situation does nothing
   --> crates/oh-my-moda-agent/src/loop_.rs:358:49
    |
358 |         self.emit_tool_result_event(tool_call_id.clone(), &content, is_error);
    |                                                 ^^^^^^^^ help: remove this redundant call
    |
    = note: the type `str` does not implement `Clone`, so calling `clone` on `&str` copies the reference, which does not do anything and can be removed

warning: `oh-my-moda-agent` (lib) generated 16 warnings (run `cargo fix --lib -p oh-my-moda-agent` to apply 15 suggestions)
warning: unused import: `oh_my_moda_config::settings::Settings`
  --> crates/oh-my-moda-skills/src/lib.rs:41:5
   |
41 | use oh_my_moda_config::settings::Settings;
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: unused import: `anyhow::Result`
  --> crates/oh-my-moda-skills/src/lib.rs:44:5
   |
44 | use anyhow::Result;
   |     ^^^^^^^^^^^^^^

warning: unused import: `std::sync::Arc`
  --> crates/oh-my-moda-skills/src/lib.rs:46:5
   |
46 | use std::sync::Arc;
   |     ^^^^^^^^^^^^^^

warning: `oh-my-moda-skills` (lib) generated 3 warnings (run `cargo fix --lib -p oh-my-moda-skills` to apply 3 suggestions)
warning: `oh-my-moda-skills` (lib test) generated 3 warnings (3 duplicates)
warning: unused import: `oh_my_moda_skills::register_example_tool`
 --> crates/oh-my-moda-skills/examples/register_example.rs:1:5
  |
1 | use oh_my_moda_skills::register_example_tool;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: variable does not need to be mutable
  --> crates/oh-my-moda-agent/tests/forward_subagent_test.rs:54:9
   |
54 |     let mut agent = Agent::new(model, Arc::new(settings));
   |         ----^^^^^
   |         |
   |         help: remove this `mut`
   |
   = note: `#[warn(unused_mut)]` (part of `#[warn(unused)]`) on by default

warning: variable does not need to be mutable
  --> crates/oh-my-moda-agent/tests/forward_subagent_test.rs:71:9
   |
71 |     let mut agent = Agent::new(model, Arc::new(settings));
   |         ----^^^^^
   |         |
   |         help: remove this `mut`

warning: variable does not need to be mutable
  --> crates/oh-my-moda-agent/tests/forward_subagent_test.rs:95:9
   |
95 |     let mut agent = Agent::new(model, Arc::new(settings));
   |         ----^^^^^
   |         |
   |         help: remove this `mut`

warning: variable does not need to be mutable
   --> crates/oh-my-moda-agent/tests/forward_subagent_test.rs:116:9
    |
116 |     let mut agent = Agent::new(model, Arc::new(settings));
    |         ----^^^^^
    |         |
    |         help: remove this `mut`

warning: variable does not need to be mutable
   --> crates/oh-my-moda-agent/tests/forward_subagent_test.rs:159:9
    |
159 |     let mut agent = Agent::new(model, Arc::new(settings));
    |         ----^^^^^
    |         |
    |         help: remove this `mut`

warning: variable does not need to be mutable
   --> crates/oh-my-moda-agent/tests/forward_subagent_test.rs:174:9
    |
174 |     let mut agent = Agent::new(model, Arc::new(settings));
    |         ----^^^^^
    |         |
    |         help: remove this `mut`

warning: variable does not need to be mutable
   --> crates/oh-my-moda-agent/tests/forward_subagent_test.rs:189:9
    |
189 |     let mut agent = Agent::new(model, Arc::new(settings));
    |         ----^^^^^
    |         |
    |         help: remove this `mut`

warning: variable does not need to be mutable
   --> crates/oh-my-moda-agent/tests/forward_subagent_test.rs:204:9
    |
204 |     let mut agent = Agent::new(model, Arc::new(settings));
    |         ----^^^^^
    |         |
    |         help: remove this `mut`

warning: unused import: `async_trait::async_trait`
 --> crates/oh-my-moda-agent/tests/skills_test.rs:6:5
  |
6 | use async_trait::async_trait;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: `oh-my-moda-skills` (example "register_example") generated 1 warning (run `cargo fix --example "register_example" -p oh-my-moda-skills` to apply 1 suggestion)
warning: `oh-my-moda-agent` (test "forward_subagent_test") generated 8 warnings (run `cargo fix --test "forward_subagent_test" -p oh-my-moda-agent` to apply 8 suggestions)
warning: `oh-my-moda-agent` (test "skills_test") generated 1 warning (run `cargo fix --test "skills_test" -p oh-my-moda-agent` to apply 1 suggestion)
warning: unused import: `FsTool`
 --> crates/oh-my-moda-agent/tests/builtin_tools_test.rs:3:40
  |
3 | use oh_my_moda_agent::tool::{BashTool, FsTool, ReadTool, WriteTool, EditTool, GlobTool, GrepTool, WebFetchTool, Tool, validate_args};
  |                                        ^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: unused import: `async_trait::async_trait`
 --> crates/oh-my-moda-agent/tests/builtin_tools_test.rs:6:5
  |
6 | use async_trait::async_trait;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^

warning: struct `DummyTool` is never constructed
  --> crates/oh-my-moda-agent/tests/builtin_tools_test.rs:27:8
   |
27 | struct DummyTool;
   |        ^^^^^^^^^
   |
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: unused import: `std::io::Write`
   --> crates/oh-my-moda-agent/src/skills.rs:312:9
    |
312 |     use std::io::Write;
    |         ^^^^^^^^^^^^^^
    |
    = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: unused import: `std::collections::HashMap`
 --> crates/oh-my-moda-agent/src/tool/sendmessage.rs:4:5
  |
4 | use std::collections::HashMap;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^

warning: unused import: `StreamExt`
    --> crates/oh-my-moda-agent/src/loop_.rs:1275:27
     |
1275 |     use futures::{Stream, StreamExt};
     |                           ^^^^^^^^^

warning: variable does not need to be mutable
    --> crates/oh-my-moda-agent/src/loop_.rs:1486:13
     |
1486 |         let mut tools = HashMap::new();
     |             ----^^^^^
     |             |
     |             help: remove this `mut`
     |
     = note: `#[warn(unused_mut)]` (part of `#[warn(unused)]`) on by default

warning: variable does not need to be mutable
    --> crates/oh-my-moda-agent/src/loop_.rs:1496:13
     |
1496 |         let mut loop_ = AgenticLoop::new(Arc::new(mock_model), tools.clone(), settings.clone());
     |             ----^^^^^
     |             |
     |             help: remove this `mut`

warning: variable does not need to be mutable
   --> crates/oh-my-moda-agent/src/tool_render.rs:196:13
    |
196 |         let mut chars = sanitized_name.chars();
    |             ----^^^^^
    |             |
    |             help: remove this `mut`

warning: `oh-my-moda-agent` (test "builtin_tools_test") generated 3 warnings (run `cargo fix --test "builtin_tools_test" -p oh-my-moda-agent` to apply 2 suggestions)
warning: `oh-my-moda-agent` (lib test) generated 20 warnings (14 duplicates) (run `cargo fix --lib -p oh-my-moda-agent --tests` to apply 5 suggestions)
warning: unused variable: `stderr`
   --> crates/oh-my-moda-cli/tests/sa012_output_format.rs:212:24
    |
212 |     let (code, stdout, stderr) =
    |                        ^^^^^^ help: if this is intentional, prefix it with an underscore: `_stderr`
    |
    = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

warning: unused import: `Read`
  --> crates/oh-my-moda-cli/tests/session_name.rs:18:35
   |
18 | use std::io::{BufRead, BufReader, Read, Write};
   |                                   ^^^^
   |
   = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: `oh-my-moda-cli` (test "sa012_output_format") generated 1 warning (run `cargo fix --test "sa012_output_format" -p oh-my-moda-cli` to apply 1 suggestion)
warning: `oh-my-moda-cli` (test "session_name") generated 1 warning
warning: unused import: `dirs`
  --> crates/oh-my-moda-cli/src/main.rs:20:5
   |
20 | use dirs;
   |     ^^^^
   |
   = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: unused import: `oh_my_moda_agent::skills`
  --> crates/oh-my-moda-cli/src/main.rs:21:5
   |
21 | use oh_my_moda_agent::skills;
   |     ^^^^^^^^^^^^^^^^^^^^^^^^

warning: unused import: `Settings`
  --> crates/oh-my-moda-cli/src/remote_control.rs:11:35
   |
11 | use oh_my_moda_config::settings::{Settings, DEFAULT_MODEL_ENDPOINT};
   |                                   ^^^^^^^^

warning: unused variable: `history_recorder`
    --> crates/oh-my-moda-cli/src/main.rs:1753:37
     |
1753 | ...                   let history_recorder = oh_my_moda_agent::history::HistoryRecorder::open(new_path, entries);
     |                           ^^^^^^^^^^^^^^^^ help: if this is intentional, prefix it with an underscore: `_history_recorder`
     |
     = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

warning: unused variable: `history_recorder`
    --> crates/oh-my-moda-cli/src/main.rs:1852:41
     |
1852 | ...                   let history_recorder = oh_my_moda_agent::history::HistoryRecorder::open(new_path, entries);
     |                           ^^^^^^^^^^^^^^^^ help: if this is intentional, prefix it with an underscore: `_history_recorder`

warning: unused variable: `history_recorder`
    --> crates/oh-my-moda-cli/src/main.rs:1937:37
     |
1937 | ...                   let history_recorder = oh_my_moda_agent::history::HistoryRecorder::open(new_path, entries);
     |                           ^^^^^^^^^^^^^^^^ help: if this is intentional, prefix it with an underscore: `_history_recorder`

warning: unused variable: `project`
    --> crates/oh-my-moda-cli/src/main.rs:2156:17
     |
2156 |             let project = match args.project {
     |                 ^^^^^^^ help: if this is intentional, prefix it with an underscore: `_project`

warning: unused variable: `plugin_spec`
    --> crates/oh-my-moda-cli/src/main.rs:2214:25
     |
2214 |                     let plugin_spec = if let Some(v) = version {
     |                         ^^^^^^^^^^^ help: if this is intentional, prefix it with an underscore: `_plugin_spec`

warning: unused variable: `init_cmd`
    --> crates/oh-my-moda-cli/src/main.rs:2682:25
     |
2682 |                     let init_cmd = PluginCommands::Init {
     |                         ^^^^^^^^ help: if this is intentional, prefix it with an underscore: `_init_cmd`

warning: unused variable: `worktree_display`
    --> crates/oh-my-moda-cli/src/main.rs:3426:33
     |
3426 | ...                   let worktree_display = session.worktree_path.as_ref()
     |                           ^^^^^^^^^^^^^^^^ help: if this is intentional, prefix it with an underscore: `_worktree_display`

warning: variable `stdin_consumed` is assigned to, but never used
    --> crates/oh-my-moda-cli/src/main.rs:3834:21
     |
3834 |                 let mut stdin_consumed = false;
     |                     ^^^^^^^^^^^^^^^^^^
     |
     = note: consider using `_stdin_consumed` instead

warning: value assigned to `stdin_consumed` is never read
    --> crates/oh-my-moda-cli/src/main.rs:3843:25
     |
3843 |                         stdin_consumed = true;
     |                         ^^^^^^^^^^^^^^^^^^^^^
     |
     = help: maybe it is overwritten before being read?
     = note: `#[warn(unused_assignments)]` (part of `#[warn(unused)]`) on by default

warning: value assigned to `stdin_consumed` is never read
    --> crates/oh-my-moda-cli/src/main.rs:3849:25
     |
3849 |                         stdin_consumed = true;
     |                         ^^^^^^^^^^^^^^^^^^^^^
     |
     = help: maybe it is overwritten before being read?

warning: function `copy_dir` is never used
  --> crates/oh-my-moda-cli/src/main.rs:49:4
   |
49 | fn copy_dir<P: AsRef<std::path::Path>, Q: AsRef<std::path::Path>>(src: P, dst: Q) -> std::io::Result<()> {
   |    ^^^^^^^^
   |
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: unused import: `serde_json::json`
 --> crates/oh-my-moda-cli/tests/instance.rs:1:5
  |
1 | use serde_json::json;
  |     ^^^^^^^^^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: `oh-my-moda-cli` (bin "ommd" test) generated 14 warnings (run `cargo fix --bin "ommd" -p oh-my-moda-cli --tests` to apply 10 suggestions)
warning: `oh-my-moda-cli` (test "instance") generated 1 warning (run `cargo fix --test "instance" -p oh-my-moda-cli` to apply 1 suggestion)
warning: unused variable: `stdout`
   --> crates/oh-my-moda-cli/tests/permissions_noninteractive.rs:298:9
    |
298 |     let stdout = read_to_string(child.stdout.take());
    |         ^^^^^^ help: if this is intentional, prefix it with an underscore: `_stdout`
    |
    = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

warning: unused import: `std::path::PathBuf`
 --> crates/oh-my-moda-cli/tests/startup_test.rs:3:5
  |
3 | use std::path::PathBuf;
  |     ^^^^^^^^^^^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: `oh-my-moda-cli` (test "permissions_noninteractive") generated 1 warning (run `cargo fix --test "permissions_noninteractive" -p oh-my-moda-cli` to apply 1 suggestion)
warning: `oh-my-moda-cli` (bin "ommd") generated 14 warnings (14 duplicates)
warning: `oh-my-moda-cli` (test "startup_test") generated 1 warning (run `cargo fix --test "startup_test" -p oh-my-moda-cli` to apply 1 suggestion)
warning: unused dependency `oh-my-moda-ui`
 --> crates/oh-my-moda-agent/Cargo.toml:9:1
  |
9 | oh-my-moda-ui     = { path = "../oh-my-moda-ui" }
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: `cargo::unused_dependencies` is set to `warn` by default
help: consider removing the dependency on `oh-my-moda-ui`
warning: unused dependency `tracing-subscriber`
  --> crates/oh-my-moda-agent/Cargo.toml:17:1
   |
17 | tracing-subscriber = { workspace = true }
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: consider removing the dependency on `tracing-subscriber`
warning: `oh-my-moda-agent` (manifest) generated 2 warnings
warning: unused dependency `notify`
  --> crates/oh-my-moda-cli/Cargo.toml:27:1
   |
27 | notify = { workspace = true }
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: `cargo::unused_dependencies` is set to `warn` by default
help: consider removing the dependency on `notify`
warning: unused dependency `rustyline`
  --> crates/oh-my-moda-cli/Cargo.toml:33:1
   |
33 | rustyline = "14.0.0"
   | ^^^^^^^^^^^^^^^^^^^^
   |
help: consider removing the dependency on `rustyline`
warning: `oh-my-moda-cli` (manifest) generated 2 warnings
warning: unused dependency `anyhow`
  --> crates/oh-my-moda-ui/Cargo.toml:11:1
   |
11 | anyhow = { workspace = true }
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: `cargo::unused_dependencies` is set to `warn` by default
help: consider removing the dependency on `anyhow`
warning: unused dependency `console`
 --> crates/oh-my-moda-ui/Cargo.toml:8:1
  |
8 | console = { workspace = true }
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `console`
warning: unused dependency `crossterm`
 --> crates/oh-my-moda-ui/Cargo.toml:7:1
  |
7 | crossterm = "0.27"
  | ^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `crossterm`
warning: unused dependency `markdown`
 --> crates/oh-my-moda-ui/Cargo.toml:9:1
  |
9 | markdown = { workspace = true }
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.28s
     Running unittests src/lib.rs (target/debug/build/oh-my-moda-agent/1d06ec6a9408e9d7/out/oh_my_moda_agent-1d06ec6a9408e9d7)

running 111 tests
test claude_md::tests::root_falls_back_to_cwd_when_no_git_anywhere ... ok
test claude_md::tests::missing_files_are_skipped_silently ... ok
test claude_md::tests::content_is_injected_byte_for_byte ... ok
test claude_md::tests::root_found_by_git_dir ... ok
test history::tests::default_budget_is_min_half_context_and_32k ... ok
test claude_md::tests::order_and_markers_are_stable ... ok
test history::tests::estimate_tokens_non_empty ... ok
test history::tests::format_unix_utc_known_date ... ok
test history::tests::marker_has_prefix ... ok
test history::tests::read_history_missing_file_is_empty ... ok
test claude_md::tests::load_stays_well_under_100ms ... ok
test history::tests::truncate_keeps_everything_when_under_budget ... ok
test history::tests::truncate_drops_oldest_whole_turns ... ok
test history::tests::history_roundtrip_through_recorder ... ok
test history::tests::read_history_skips_corrupt_lines ... ok
test loop_::tests::fallback_529_switches_to_chain_entry ... ok
test loop_::tests::fallback_not_triggered_on_401 ... ok
test claude_md::tests::root_found_by_git_file_worktree ... ok
test loop_::tests::fallback_chain_exhausted_error_lists_models_and_status_without_body ... ok
test loop_::tests::fallback_next_turn_starts_at_primary ... ok
test history::tests::truncate_kept_always_starts_with_user_or_empty ... ok
test agent::tests::agent_run_sends_system_prompt_as_first_message ... ok
test claude_md::tests::unreadable_layer_warns_and_others_still_load ... ok
test history::tests::truncate_never_splits_tool_group ... ok
test history::tests::budget_env_resolution ... ok
test loop_::tests::fallback_notice_format_is_single_line ... ok
test loop_::tests::fallback_not_triggered_on_402 ... ok
test loop_::tests::fallback_not_triggered_on_403 ... ok
test loop_::tests::fallback_not_triggered_on_429 ... ok
test loop_::tests::format_messages_keeps_string_arguments_verbatim ... ok
test loop_::tests::fallback_unset_preserves_original_error ... ok
test loop_::tests::format_messages_with_system_prompt ... ok
test agent::tests::agent_run_without_system_prompt_sends_no_system_message ... ok
test loop_::tests::fallback_not_triggered_on_transport ... ok
test history::tests::truncate_keeps_newest_turn_even_if_over_budget ... ok
test loop_::tests::fallback_sticky_within_turn_across_tool_iterations ... ok
test loop_::tests::format_messages_without_system_prompt ... ok
test loop_::tests::format_messages_serializes_arguments_to_json_string ... ok
test loop_::tests::test_permission_checking ... ok
test loop_::tests::fallback_two_hops_uses_last_entry ... ok
test loop_::tests::test_permission_prompts_from_str_value ... ok
test loop_::tests::test_permission_prompts_auto_approves ... ok
test loop_::tests::test_permission_prompts_deny_denies ... ok
test loop_::tests::test_no_progress_aborts_on_repeated_identical_tool_calls ... ok
test loop_::tests::test_tool_description ... ok
test loop_::tests::test_settings_deny_rule_blocks_tool ... ok
test loop_::tests::test_settings_deny_rule_wins_over_auto_prompts ... ok
test loop_::tests::test_tool_calling_flow ... ok
test loop_::tests::test_max_iterations_env_override_and_progress_summary ... ok
test loop_::tests::test_pre_tool_use_hook_allow_executes_tool ... ok
test loop_::tests::test_pre_tool_use_hook_deny_blocks_tool_execution ... ok
test plugin::tests::discovers_single_plugin_root ... ok
test loop_::tests::test_unknown_tool_continues_loop ... ok
test plugin::tests::invalid_zip_bytes_are_reported ... ok
test plugin::tests::rejects_directory_without_plugins ... ok
test plugin::tests::rejects_nonexistent_path ... ok
test plugin::tests::rejects_file_that_is_not_zip ... ok
test session::tests::test_session_attach ... ok
test session::tests::test_session_creation ... ok
test session::tests::test_session_listing ... ok
test loop_::tests::test_max_iterations_legacy_fallback_and_new_name_wins ... ok
test loop_::tests::test_no_progress_limit_env_override ... ok
test plugin::tests::zip_with_path_traversal_entries_does_not_escape ... ok
test loop_::tests::test_pre_tool_use_hook_unexpected_failure_fails_closed ... ok
test plugin::tests::zip_roundtrip_loads_plugins ... ok
test session::tests::test_session_remove ... ok
test loop_::tests::test_tool_invoke_failure_continues_loop ... ok
test session::tests::test_session_stop ... ok
test plugin::tests::discovers_direct_children_plugins ... ok
test skills::tests::parses_valid_skill_md ... ok
test skills::tests::rejects_missing_frontmatter ... ok
test skills::tests::find_skill_searches_paths_in_order ... ok
test skills::tests::rejects_skill_name_with_path_traversal ... ok
test skills::tests::list_installed_skills_finds_valid_and_warns_on_invalid ... ok
test skills::tests::execute_failing_skill_reports_error_without_panicking ... ok
test tool::memory::tests::empty_home_yields_none ... ok
test tool::memory::tests::gitfile_without_gitdir_line_falls_back_to_holding_dir ... ok
test loop_::tests::test_pre_tool_use_hook_stdout_deny_json_blocks_tool ... ok
test tool::edit::tests::missing_old_string_is_error ... ok
test tool::memory::tests::gitfile_with_unresolvable_gitdir_falls_back_to_holding_dir ... ok
test tool::memory::tests::ommd_memory_dir_override_wins ... ok
test tool::edit::tests::replaces_unique_occurrence ... ok
test tool::memory::tests::non_git_directory_derives_from_cwd ... ok
test tool::memory::tests::linked_worktree_shares_main_repo_memory_dir ... ok
test tool::edit::tests::ambiguous_old_string_is_error ... ok
test tool::memory::tests::project_key_encoding_matches_cli_project_key_for ... ok
test tool::memory::tests::gitfile_with_missing_commondir_falls_back_to_holding_dir ... ok
test tool_render::tests::display_name_capitalizes ... ok
test tool::memory::tests::repo_root_and_subdir_resolve_to_same_memory_dir ... ok
test tool::memory::tests::worktree_gitfile_with_relative_paths_resolves_to_main_repo ... ok
test tool_render::tests::display_text_empty_exec_shape_is_empty_string ... ok
test tool::edit::tests::empty_old_string_is_error ... ok
test tool_render::tests::display_text_extracts_error_field ... ok
test tool::memory::tests::gitfile_with_empty_commondir_falls_back_to_holding_dir ... ok
test tool_render::tests::display_text_surfaces_nonzero_exit ... ok
test tool_render::tests::elapsed_formats ... ok
test tool_render::tests::first_command_line_skips_blank_lines ... ok
test tool_render::tests::display_text_unwraps_bash_shape ... ok
test tool_render::tests::format_result_block_ascii_fallback ... ok
test tool_render::tests::format_result_block_drops_trailing_newline ... ok
test tool_render::tests::format_result_block_is_error_shows_five_lines ... ok
test tool_render::tests::format_result_block_truncates_to_three_lines ... ok
test tool_render::tests::summary_write_uses_path ... ok
test tool_render::tests::summary_uses_first_command_line_only ... ok
test tool_render::tests::truncate_ascii_over_limit ... ok
test tool_render::tests::truncate_ascii_under_limit ... ok
test tool_render::tests::truncate_multibyte_never_splits_char ... ok
test tool_render::tests::format_result_block_empty ... ok
test skills::tests::execute_script_skill_passes_args ... ok
test skills::tests::execute_skill_timeout ... ok
test tool::bash::tests::bash_timeout_env_resolution_and_enforcement ... ok

test result: ok. 111 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.01s

     Running tests/tool/agent_validation_test.rs (target/debug/build/oh-my-moda-agent/c70aafe77e52bd5b/out/agent_validation_test-c70aafe77e52bd5b)

running 7 tests
test test_validate_args_invalid_effort ... ok
test test_validate_args_invalid_model ... ok
test test_validate_args_invalid_isolation ... ok
test test_validate_args_invalid_subagent_type ... ok
test test_validate_args_valid ... ok
test test_validate_args_subagent_model_rejected_by_policy ... ok
test test_validate_args_missing_required_fields ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/bash_shell_test.rs (target/debug/build/oh-my-moda-agent/0323d4435e367db6/out/bash_shell_test-0323d4435e367db6)

running 8 tests
test test_shell_empty_command_rejected ... ok
test test_shell_redirect_and_stderr_merge ... ok
test test_shell_command_substitution ... ok
test test_shell_or_and_semicolon ... ok
test test_shell_pipe_line_count ... ok
test test_shell_quoted_args_with_spaces ... ok
test test_shell_variable_and_arithmetic_expansion ... ok
test test_shell_and_chain_pipe_redirect ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

     Running tests/builtin_tools_test.rs (target/debug/build/oh-my-moda-agent/67cd659dc67c599d/out/builtin_tools_test-67cd659dc67c599d)

running 6 tests
test test_validate_args_ignores_additional_properties_when_true ... ok
test test_validate_args_allows_valid_properties ... ok
test test_validate_args_rejects_additional_properties ... ok
test test_tool_registration ... ok
test test_edit_tool ... ok
test test_read_write_tools ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/forward_subagent_test.rs (target/debug/build/oh-my-moda-agent/44e9445d708216d3/out/forward_subagent_test-44e9445d708216d3)

running 8 tests
test test_forward_subagent_unknown_agent_type_returns_error ... ok
test test_forward_subagent_invalid_forward_to_returns_error ... ok
test test_forward_subagent_file_missing_path_returns_error ... ok
test test_forward_subagent_integration_file ... ok
test test_forward_subagent_sets_forward_target_correctly ... ok
test test_forward_text_to_another_subagent ... ok
test test_forward_text_to_stdout ... ok
test test_forward_text_to_file ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests/mcp_strict_test.rs (target/debug/build/oh-my-moda-agent/bd3488e240281862/out/mcp_strict_test-bd3488e240281862)

running 5 tests
test ac_052_03_unlisted_server_is_rejected_with_explicit_error ... ok
test ac_052_01_only_configured_servers_are_admitted ... ok
test nfr_052_03_non_strict_mode_keeps_standard_wording ... ok
test mcp_tool_exposes_expected_schema ... ok
test ac_052_02_strict_without_config_loads_nothing ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/memory_tool_test.rs (target/debug/build/oh-my-moda-agent/2999c1355dc454a6/out/memory_tool_test-2999c1355dc454a6)

running 3 tests
test no_summary_means_no_write ... ok
test writes_memory_file_and_index ... ok
test re_invoking_updates_instead_of_duplicating ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/plugin_url_test.rs (target/debug/build/oh-my-moda-agent/e41b56830f6b1c42/out/plugin_url_test-e41b56830f6b1c42)

running 6 tests
test invalid_url_is_rejected ... ok
test unsupported_scheme_is_rejected ... ok
test unreachable_host_reports_network_error ... ok
test non_zip_body_fails_validation ... ok
test http_error_status_is_reported ... ok
test valid_url_downloads_and_validates ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests/skills_test.rs (target/debug/build/oh-my-moda-agent/6413a1f6fc565481/out/skills_test-6413a1f6fc565481)

running 6 tests
test unknown_skill_reports_error_without_crashing ... ok
test prompt_only_skill_returns_skill_md_body ... ok
test skill_available_lists_installed_skills_ac_007_04 ... ok
test load_list_remove_roundtrip ... ok
test skill_execution_failure_is_reported_not_panicked_ac_007_03 ... ok
test skill_execute_with_args_ac_007_01_02 ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/subagent_tools_test.rs (target/debug/build/oh-my-moda-agent/bb05e3ded5eb73ac/out/subagent_tools_test-bb05e3ded5eb73ac)

running 28 tests
test test_agent_flag_unknown_type_falls_back_to_default ... ok
test test_agent_flag_known_type_is_kept ... ok
test test_agents_json_single_object ... ok
test test_agents_json_invalid_json_errors ... ok
test test_agents_json_invalid_shape_errors ... ok
test test_agents_json_from_file ... ok
test test_agent_registers_subagent_tools ... ok
test test_agents_json_array ... ok
test test_create_subagent_unknown_type_errors ... ok
test test_agents_loaded_type_is_usable_via_agent_flag ... ok
test test_agents_custom_type_overrides_builtin ... ok
test test_create_subagent_assigns_unique_uuids ... ok
test test_create_subagent_tool_returns_uuid ... ok
test test_drain_messages_on_terminated_agent_keeps_terminated_status ... ok
test test_drain_messages_preserves_order_and_count ... ok
test test_create_subagent_respects_isolation_modes ... ok
test test_agent_flag_unset_stays_unset ... ok
test test_create_subagent_uses_type_default_isolation ... ok
test test_drain_messages_status_returns_to_idle ... ok
test test_get_subagent_tool_drains_and_reports_processed ... ok
test test_drain_with_no_messages_keeps_status ... ok
test test_interactive_style_load_then_set_default_agent_type ... ok
test test_list_subagents_drains_pending_messages ... ok
test test_terminate_subagent_marks_terminated ... ok
test test_list_subagents_only_active ... ok
test test_terminate_unknown_subagent_errors ... ok
test test_send_message_to_unknown_subagent_errors ... ok
test test_send_and_receive_messages ... ok

test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s

     Running unittests src/lib.rs (target/debug/build/oh-my-moda-cli/c86b0c7b1dc43d3f/out/oh_my_moda_cli-c86b0c7b1dc43d3f)

running 22 tests
test memory::tests::project_key_for_encodes_workspace_path ... ok
test memory::tests::project_key_for_root ... ok
test render::tests::pretype_gate_passes_small_lines_through ... ok
test memory::tests::project_key_for_encodes_dots_underscores_spaces ... ok
test render::tests::pretype_gate_allows_under_budget ... ok
test render::tests::assistant_marker_is_literal_and_greppable ... ok
test render::tests::prompt_plain_and_named ... ok
test render::tests::pretype_gate_truncates_over_budget ... ok
test render::tests::pretype_gate_respects_utf8_boundaries ... ok
test session::tests::normalize_pr_numeric ... ok
test session::tests::find_by_pr_skips_malformed_files ... ok
test startup::tests::test_parse_file_spec ... ok
test session::tests::find_by_pr_roundtrip ... ok
test session::tests::find_by_pr_returns_none_when_untagged ... ok
test startup::tests::test_process_file_specs_invalid_spec ... ok
test session::tests::find_by_pr_matches_url_stored_tag ... ok
test session::tests::normalize_pr_url ... ok
test session::tests::normalize_pr_invalid ... ok
test startup::tests::test_download_file_success ... ok
test startup::tests::test_process_file_specs_404_message ... ok
test startup::tests::test_download_file_404 ... ok
test session::tests::find_by_pr_picks_most_recent ... ok

test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.00s

     Running unittests src/main.rs (target/debug/build/oh-my-moda-cli/323f659298dd2954/out/ommd-323f659298dd2954)

running 11 tests
test startup::tests::test_parse_file_spec ... ok
test startup::tests::test_process_file_specs_invalid_spec ... ok
test tests::resolve_remote_session_name_falls_back_to_args_name ... ok
test tests::resolve_remote_session_name_defaults ... ok
test tests::resolve_remote_session_name_uses_prefix_and_suffix ... ok
test tests::validate_session_name_length_boundary ... ok
test tests::validate_session_name_rejects_empty_and_whitespace ... ok
test tests::resolve_remote_session_name_explicit_name_wins ... ok
test startup::tests::test_process_file_specs_404_message ... ok
test startup::tests::test_download_file_success ... ok
test startup::tests::test_download_file_404 ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

     Running tests/agent_prompt.rs (target/debug/build/oh-my-moda-cli/c1390dc886745aff/out/agent_prompt-c1390dc886745aff)

running 4 tests
test tests::test_agent_prompt_json_output ... ok
test tests::test_agent_prompt_label_filter ... ok
test tests::test_agent_prompt_label_filter_case_insensitive ... ok
test tests::test_agent_prompt_label_filter_no_match ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/background_mode.rs (target/debug/build/oh-my-moda-cli/151e460773788984/out/background_mode-151e460773788984)

running 3 tests
test background_banner_precedes_print_output ... ok
test no_background_flag_has_no_banner ... ok
test background_flag_prints_banner_and_continues ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

     Running tests/boot1_default_interactive.rs (target/debug/build/oh-my-moda-cli/8a27aac3effe1f32/out/boot1_default_interactive-8a27aac3effe1f32)

running 4 tests
test bare_ommd_non_tty_exits_2 ... ok
test help_shows_ommd_usage ... ok
test print_flag_still_works ... ok
test positional_prompt_enters_interactive_and_answers ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s

     Running tests/boot1_model.rs (target/debug/build/oh-my-moda-cli/fb56d100be350fd2/out/boot1_model-fb56d100be350fd2)

running 3 tests
test print_unreachable_endpoint_fails_cleanly ... ok
test print_outputs_model_answer ... ok
test interactive_prints_model_answer_and_exits ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s

     Running tests/boot1b_model.rs (target/debug/build/oh-my-moda-cli/28c756cf8cdc4726/out/boot1b_model-28c756cf8cdc4726)

running 7 tests
test list_models_unreachable_endpoint_exits_nonzero ... ok
test model_flag_unreachable_endpoint_exits_nonzero ... ok
test list_models_prints_endpoint_models ... ok
test print_with_unknown_model_fails_with_available_list ... ok
test interactive_model_fetch_failure_keeps_current_model ... ok
test print_with_each_listed_model_succeeds ... ok
test interactive_model_list_switch_and_use ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s

     Running tests/boot2_tool_loop.rs (target/debug/build/oh-my-moda-cli/3a537fb95c66619f/out/boot2_tool_loop-3a537fb95c66619f)

running 4 tests
test ac3_edit_ambiguous_old_string_feeds_error_back ... ok
test ac2_bash_echo_ok ... ok
test ac3_edit_missing_old_string_feeds_error_back ... ok
test ac1_ac4_read_edit_then_final_answer ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s

     Running tests/boot3_hooks.rs (target/debug/build/oh-my-moda-cli/0f43516a15fdaf1b/out/boot3_hooks-0f43516a15fdaf1b)

running 10 tests
test a2_write_edit_matcher_blocks_write ... ok
test a1_pretooluse_exit2_denies_bash_and_skips_execution ... ok
test a7_deny_bash_glob_blocks_any_bash ... ok
test a7_deny_write_glob_blocks_write_but_not_bash ... ok
test a2_write_edit_matcher_does_not_block_bash ... ok
test a3_stdout_json_deny_feeds_reason_to_model ... ok
test a5_stop_hook_blocks_twice_then_forced_stop ... ok
test a7_deny_rule_blocks_exact_command ... ok
test a7_auto_prompts_do_not_override_deny ... ok
test a4_real_git_guard_blocks_git_stash ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s

     Running tests/claudemd_injection.rs (target/debug/build/oh-my-moda-cli/2d7225a3420d8e21/out/claudemd_injection-2d7225a3420d8e21)

running 7 tests
test ac008_06_memory_list_prints_memory_md ... ok
test ac008_03_unreadable_layer_warns_once_others_load ... ok
test ac008_02_all_layers_missing_exits_zero ... ok
test ac008_01_print_injects_all_layers ... ok
test ac008_05_injection_order ... ok
test ac008_04_session_load_injects ... ok
test ac008_07_three_paths_inject_identically ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s

     Running tests/d018_input_echo.rs (target/debug/build/oh-my-moda-cli/1b802d7e0370741e/out/d018_input_echo-1b802d7e0370741e)

running 4 tests
test d018_echo_restored_after_session_exit ... ok
test d018_per_key_echo_visible_before_enter ... ok
test d018_pretyped_input_not_double_echoed ... ok
test d018_backspace_edits_line ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s

     Running tests/d023_interactive_tool_rendering.rs (target/debug/build/oh-my-moda-cli/79840b630a88f64b/out/d023_interactive_tool_rendering-79840b630a88f64b)

running 10 tests
test ac200_06_print_mode_has_no_interactive_decorations ... ok
test ac200_09_non_tty_interactive_has_no_decorations ... ok
test ac200_07_user_mode_keeps_y_n_prompt ... ok
test ac200_02_empty_output_marker ... ok
test ac200_02_error_block_shows_message ... ok
test ac200_01_rendering_order_and_first_line_summary ... ok
test ac200_02_result_block_three_line_cap_and_overflow ... ok
test ac200_oq1_ascii_fallback_when_locale_not_utf8 ... ok
test ac200_07_auto_mode_prints_no_permission_lines ... ok
test ac200_04_spinner_shown_and_cleared ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.00s

     Running tests/from_pr.rs (target/debug/build/oh-my-moda-cli/c525619ffeb5dc7a/out/from_pr-c525619ffeb5dc7a)

running 8 tests
test from_pr_empty_store_errors ... ok
test from_pr_invalid_identifier ... ok
test pr_without_session_id_errors ... ok
test pr_invalid_value_errors ... ok
test from_pr_number_query_matches_url_tag ... ok
test from_pr_restores_tagged_session ... ok
test from_pr_url_query_matches_number_tag ... ok
test from_pr_restores_most_recently_used ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.09s

     Running tests/ide_flag.rs (target/debug/build/oh-my-moda-cli/4fd249127101bf49/out/ide_flag-4fd249127101bf49)

running 2 tests
test ide_flag_without_ide_falls_back ... ok
test ide_flag_invokes_detected_code_binary ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests/instance.rs (target/debug/build/oh-my-moda-cli/630386a8e21b7eee/out/instance-630386a8e21b7eee)

running 9 tests
test test_list_instances ... ignored
test test_logs_instance_invalid_pane ... ignored
test test_logs_instance_success ... ignored
test test_restart_instance ... ignored
test test_start_instance_fixed_label ... ignored
test test_start_instance_invalid_label ... ignored
test test_start_instance_swe_label ... ignored
test test_stop_instance_invalid_pane ... ignored
test test_stop_instance_success ... ignored

test result: ok. 0 passed; 0 failed; 9 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/interactive_eof.rs (target/debug/build/oh-my-moda-cli/db00c36ba8a4a9e0/out/interactive_eof-db00c36ba8a4a9e0)

running 2 tests
test interactive_eof_after_help_exits_zero ... ok
test interactive_eof_stdin_null_exits_zero ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

     Running tests/memory.rs (target/debug/build/oh-my-moda-cli/903d3eddf5a9743d/out/memory-903d3eddf5a9743d)

running 7 tests
test test_memory_list ... ok
test test_invalid_memory_name ... ok
test test_memory_list_empty_project_exits_2 ... ok
test test_memory_list_without_project_uses_current_dir ... ok
test test_memory_read ... ok
test test_memory_delete ... ok
test test_memory_write ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

     Running tests/name_validation.rs (target/debug/build/oh-my-moda-cli/f19ef74a55bce835/out/name_validation-f19ef74a55bce835)

running 4 tests
test name_too_long_rejected_exit_2_no_store_write ... ok
test name_empty_rejected_exit_2_no_store_write ... ok
test name_whitespace_rejected_exit_2_no_store_write ... ok
test name_300_chars_accepted ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s

     Running tests/permissions_noninteractive.rs (target/debug/build/oh-my-moda-cli/31b066e108c54518/out/permissions_noninteractive-31b066e108c54518)

running 7 tests
test ac153_04_unparseable_settings_fail_closed_even_with_auto ... ok
test ac153_02_deny_rule_blocks_bash_and_reports_rule ... ok
test ac153_06_deny_prompts_refuses_and_continues ... ok
test ac153_06_user_prompts_non_tty_fails_fast ... ok
test d006_print_without_flag_defaults_to_deny ... ok
test ac153_08_ask_rule_denies_in_print_mode_and_loop_continues ... ok
test d006_print_with_auto_opt_in_allows_tool ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s

     Running tests/permissions_rules.rs (target/debug/build/oh-my-moda-cli/91f395085c4a4e7d/out/permissions_rules-91f395085c4a4e7d)

running 3 tests
test valid_rules_produce_no_warning ... ok
test ac_116_04_managed_layer_invalid_rule_warns_and_startup_continues ... ok
test ac_116_03_invalid_rule_warns_on_stderr_and_startup_continues ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

     Running tests/remote_control.rs (target/debug/build/oh-my-moda-cli/f943e56c2993449b/out/remote_control-f943e56c2993449b)

running 7 tests
test validate_prefix_rejects_colon ... ok
test validate_prefix_rejects_empty ... ok
test validate_prefix_accepts_valid_prefixes ... ok
test validate_prefix_rejects_slash ... ok
test validate_prefix_rejects_too_long ... ok
test validate_prefix_rejects_whitespace ... ok
test cli_rejects_invalid_prefix ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests/resume.rs (target/debug/build/oh-my-moda-cli/e12d75b41a5de0c3/out/resume-e12d75b41a5de0c3)

running 17 tests
test continue_and_resume_together_exits_2 ... ok
test continue_without_prior_session_exits_1 ... ok
test bare_resume_non_interactive_exits_2 ... ok
test budget_one_keeps_only_newest_turn ... ok
test budget_truncates_oldest_turns_and_keeps_tool_pairs ... ok
test no_session_persistence_writes_nothing ... ok
test budget_invalid_value_warns_and_uses_default ... ok
test budget_zero_means_unlimited ... ok
test continue_is_scoped_to_cwd ... ok
test print_run_creates_session_and_history_file ... ok
test resume_with_missing_history_file_is_fine ... ok
test continue_injects_prior_history ... ok
test omd_debug_prints_injection_summary ... ok
test resume_by_id ... ok
test continue_prefers_most_recently_used ... ok
test session_id_beats_continue ... ok
test resume_by_name ... ok

test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s

     Running tests/sa012_output_format.rs (target/debug/build/oh-my-moda-cli/c574365701768a10/out/sa012_output_format-c574365701768a10)

running 14 tests
test sa012_output_format_requires_print ... ok
test sa012_invalid_output_format_exits_2 ... ok
test sa012_print_without_prompt_exits_2 ... ok
test sa012_include_partial_messages_requires_stream_json ... ok
test sa012_json_output_shape ... ok
test sa012_stream_json_event_sequence ... ok
test sa012_flag_and_positional_interleaved ... ok
test sa012_json_error_unreachable_endpoint ... ok
test sa012_stdin_prompt_when_no_positional ... ok
test sa012_stream_json_include_partial_messages ... ok
test sa012_bool_flag_positional_prompt ... ok
test sa012_stream_json_tool_loop_and_env_visibility ... ok
test sa012_deprecated_print_value_still_works_with_warning ... ok
test sa012_error_max_turns ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s

     Running tests/sa154_interactive_rendering.rs (target/debug/build/oh-my-moda-cli/12484a631523d6f8/out/sa154_interactive_rendering-12484a631523d6f8)

running 7 tests
test ac154_02_pretyped_slash_command_runs_like_typed ... ok
test ac154_05_print_mode_has_no_interactive_decorations ... ok
test ac154_no_color_disables_ansi ... ok
test ac154_03_block_structure_and_exactly_once ... ok
test ac154_01_pretyped_line_echoed_once_and_answered ... ok
test color_enabled_on_tty_by_default ... ok
test ac154_multi_line_pretype_in_order ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s

     Running tests/sa184_ommd_naming.rs (target/debug/build/oh-my-moda-cli/5ed45ad04893a222/out/sa184_ommd_naming-5ed45ad04893a222)

running 11 tests
test help_output_has_no_anthropic ... ok
test ommd_auth_token_env_used_for_auth_header ... ok
test claude_settings_fallback_reads_and_warns_once ... ok
test new_name_wins_over_legacy ... ok
test legacy_omd_settings_file_falls_back_with_warning ... ok
test legacy_base_url_falls_back_with_single_warning ... ok
test missing_api_key_message_has_no_anthropic ... ok
test ommd_settings_file_preferred_over_claude_settings ... ok
test ommd_settings_file_env_wins_over_user_files ... ok
test new_name_base_url_honored_and_wire_unchanged ... ok
test default_sonnet_model_alias_override_and_legacy_fallback ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s

     Running tests/safe_mode.rs (target/debug/build/oh-my-moda-cli/4752c516d245a68b/out/safe_mode-4752c516d245a68b)

running 6 tests
test safe_mode_version_shows_version ... ok
test without_safe_mode_invalid_plugin_dir_fails ... ok
test safe_mode_prints_indicator ... ok
test safe_mode_print_still_works ... ok
test safe_mode_ignores_plugin_dir ... ok
test no_safe_mode_no_indicator ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s

     Running tests/session_id.rs (target/debug/build/oh-my-moda-cli/595ed9c57b7ebb92/out/session_id-595ed9c57b7ebb92)

running 3 tests
test ac_042_03_invalid_uuid_is_rejected ... ok
test ac_042_02_nonexistent_uuid_creates_session ... ok
test ac_042_01_existing_session_is_loaded ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s

     Running tests/session_name.rs (target/debug/build/oh-my-moda-cli/88a2586cfc1098fc/out/session_name-88a2586cfc1098fc)

running 4 tests
test ac_056_03_terminal_title_contains_name ... ok
test ac_056_02_session_store_name_persisted ... ok
test ac_056_04_remote_control_session_named_via_handshake ... ok
test ac_056_01_interactive_prompt_shows_name_under_pty ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.28s

     Running tests/session_no_persistence.rs (target/debug/build/oh-my-moda-cli/235ca5cdc733a04f/out/session_no_persistence-235ca5cdc733a04f)

running 5 tests
test ac_042_01_no_session_file_is_written ... ok
test nfr_042_03_default_behavior_unchanged ... ok
test ac_042_01_flag_without_session_id_persists_nothing ... ok
test ac_042_03_two_runs_do_not_share_state ... ok
test ac_042_02_previous_session_cannot_be_resumed ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.32s

     Running tests/startup_test.rs (target/debug/build/oh-my-moda-cli/461af47068d3ab0f/out/startup_test-461af47068d3ab0f)

running 1 test
test test_download_startup_file ... ignored

test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/version.rs (target/debug/build/oh-my-moda-cli/e68efedfdd9f46db/out/version-e68efedfdd9f46db)

running 4 tests
test version_flag_takes_precedence_over_other_flags ... ok
test version_flag_short_prints_version_and_exits_zero ... ok
test version_flag_long_prints_version_and_exits_zero ... ok
test version_flag_capital_v_still_works ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

     Running tests/worktree.rs (target/debug/build/oh-my-moda-cli/3327ed27112fdb7b/out/worktree-3327ed27112fdb7b)

running 5 tests
Initialized empty Git repository in /tmp/.tmpxcH51b/.git/
Initialized empty Git repository in /tmp/.tmpva1K6Y/.git/
Initialized empty Git repository in /tmp/.tmpinPpBZ/.git/
Initialized empty Git repository in /tmp/.tmptJqEUT/.git/
test nfr_055_02_non_git_directory_fails_with_clear_error ... ok
[main (root-commit) 0ee653b] init
 1 file changed, 1 insertion(+)
 create mode 100644 README.md
[main (root-commit) 0ee653b] init
 1 file changed, 1 insertion(+)
 create mode 100644 README.md
[main (root-commit) 0ee653b] init
 1 file changed, 1 insertion(+)
 create mode 100644 README.md
[main (root-commit) 0ee653b] init
 1 file changed, 1 insertion(+)
 create mode 100644 README.md
test ac_055_03_worktree_visible_in_git_worktree_list ... ok
test ac_055_02_unnamed_worktree_is_auto_named ... ok
test ac_055_01_named_worktree_is_created_and_command_runs ... ok
test ac_055_04_basic_operations_work_inside_worktree ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.51s

     Running unittests src/lib.rs (target/debug/build/oh-my-moda-config/ef56aeca884b8a9c/out/oh_my_moda_config-ef56aeca884b8a9c)

running 136 tests
test permission::tests::decide_auto_mode_allows_everything_without_classifier ... ok
test permission::tests::decide_bypass_permissions_allows_but_deny_still_wins ... ok
test permission::tests::decide_deny_message_contains_rule_and_phrase ... ok
test permission::tests::decide_dont_ask_mode ... ok
test permission::tests::decide_deny_beats_allow_and_ask ... ok
test permission::tests::decide_fail_closed_interactive_falls_back_to_prompt ... ok
test permission::tests::decide_fail_closed_clamps_allow_to_deny_noninteractive ... ok
test permission::tests::decide_manual_mode ... ok
test mcp::tests::parses_stdio_and_remote_servers ... ok
test permission::tests::classify_bash_complex_command_is_other ... ok
test permission::tests::decide_manual_mode_allow_rule_allows_without_prompt ... ok
test mcp::tests::missing_file_is_an_error ... ok
test permission::tests::classify_tool_mapping ... ok
test mcp::tests::from_file_roundtrip ... ok
test permission::tests::decide_plan_mode ... ok
test mcp::tests::invalid_json_is_rejected ... ok
test permission::tests::decide_ask_rule_hits_interactive_prompts_otherwise_denies ... ok
test mcp::tests::empty_object_is_empty_config ... ok
test permission::tests::fs_command_rejects_sed_write_out_of_tree ... ok
test permission::tests::decide_accept_edits_mode ... ok
test permission::tests::fs_command_respects_target_directory_flag ... ok
test permission::tests::normalize_path_expands_home_and_dotdot ... ok
test permission::tests::path_within_component_boundary ... ok
test permission::tests::deny_read_hit_matches_absolute_and_home_prefix ... ok
test permission::tests::deny_read_hit_normalizes_dotdot ... ok
test permission::tests::fs_command_rejects_paths_outside_cwd ... ok
test permission::tests::deny_read_hit_miss_and_empty ... ok
test permission::tests::decide_fail_closed_prompt_from_manual_matrix_is_clamped ... ok
test permission::tests::fs_command_accepts_simple_in_cwd ... ok
test permission::tests::fs_command_rejects_non_fs_commands ... ok
test permission::tests::tokenize_simple_command ... ok
test permission::tests::tokenize_quoted_argument_with_spaces ... ok
test permission::tests::tokenize_rejects_shell_metacharacters ... ok
test permission_rules::tests::add_rule_is_idempotent ... ok
test permission_rules::tests::add_rule_rejects_invalid_rule_and_writes_nothing ... ok
test permission_rules::tests::add_rule_writes_and_preserves_existing_content ... ok
test permission::tests::tokenize_rejects_unclosed_quote ... ok
test permission_rules::tests::bare_known_tool_is_accepted_case_insensitively ... ok
test permission_rules::tests::bare_rm_rf_is_rejected_with_actionable_hint ... ok
test mcp::tests::entry_without_command_and_url_is_rejected ... ok
test permission::tests::fs_command_accepts_absolute_paths_inside_cwd ... ok
test permission_rules::tests::cc_tool_names_are_known ... ok
test permission_rules::tests::brackets_inside_quotes_do_not_trip_glob_check ... ok
test permission_rules::tests::bash_rm_rf_pattern_is_accepted ... ok
test permission_rules::tests::control_characters_are_rejected ... ok
test permission_rules::tests::d007_probe_fixture_rules_parse ... ok
test permission_rules::tests::empty_pattern_is_rejected ... ok
test permission_rules::tests::evaluate_rules_priority_deny_over_ask_over_allow ... ok
test permission_rules::tests::glob_match_cases ... ok
test permission_rules::tests::invalid_deny_rules_are_reported_and_never_match ... ok
test permission_rules::tests::mcp_tool_name_glob_matches ... ok
test permission_rules::tests::mcp_tool_names_follow_prefix_rule ... ok
test permission_rules::tests::deny_rule_requires_main_arg_for_patterned_rules ... ok
test permission_rules::tests::nested_parens_in_pattern_are_accepted ... ok
test permission_rules::tests::deny_rule_matches_exact_and_prefix_and_star ... ok
test permission_rules::tests::nested_paren_rule_matches_at_runtime ... ok
test permission_rules::tests::parens_inside_quotes_do_not_count_toward_depth ... ok
test permission_rules::tests::partition_splits_valid_and_invalid ... ok
test permission_rules::tests::stray_close_paren_without_open_is_rejected ... ok
test permission_rules::tests::unbalanced_parens_are_rejected ... ok
test permission_rules::tests::render_marks_invalid_rules_as_skipped ... ok
test permission_rules::tests::unparseable_syntax_is_rejected ... ok
test permission_rules::tests::unterminated_quote_is_rejected ... ok
test permission_rules::tests::remove_rule_removes_even_invalid_entries ... ok
test permission_rules::tests::unknown_tool_error_lists_cc_tools ... ok
test permission_rules::tests::yaml_target_is_refused_for_writes ... ok
test settings::tests::alias_not_applied_to_object_form ... ok
test settings::tests::alias_opus_resolves_via_from_file ... ok
test settings::tests::alias_opus_sonnet_haiku_resolve_from_env ... ok
test permission_rules::tests::unknown_tool_is_rejected ... ok
test settings::tests::fallback_model_dedup_and_cap_at_three ... ok
test settings::tests::alias_requires_exact_lowercase_match ... ok
test settings::tests::alias_without_env_falls_back_to_literal ... ok
test settings::tests::fail_closed_parse_failure_yields_no_allow_effect ... ok
test settings::tests::fallback_model_default_expands_to_model_name ... ok
test settings::tests::ask_rules_are_merged_and_validated ... ok
test settings::tests::fallback_model_non_array_is_unset_with_warning ... ok
test settings::tests::hook_command_type_defaults_to_command ... ok
test settings::tests::fail_closed_on_truncated_json_ac153_04 ... ok
test settings::tests::fail_closed_permissions_type_error_other_sections_load_ac153_05 ... ok
test settings::tests::fallback_model_empty_array_is_unset ... ok
test settings::tests::merge_and_validate_drops_invalid_rules_and_keeps_valid ... ok
test settings::tests::merge_and_validate_without_managed_layer_keeps_file_rules ... ok
test settings::tests::model_as_number_is_rejected ... ok
test settings::tests::fallback_model_all_invalid_is_unset ... ok
test settings::tests::model_as_object_keeps_existing_behavior ... ok
test settings::tests::fallback_model_file_applies_when_managed_lacks_key ... ok
test settings::tests::fallback_model_invalid_entries_dropped_with_warnings ... ok
test settings::tests::fallback_model_managed_empty_chain_falls_back_to_file ... ok
test settings::tests::fallback_model_managed_invalid_falls_back_to_file ... ok
test settings::tests::fallback_model_managed_wins_wholesale ... ok
test settings::tests::model_as_bare_string_maps_to_name ... ok
test settings::tests::model_number_section_degrades_via_from_file ... ok
test settings::tests::non_permissions_type_error_does_not_fail_closed ... ok
test settings::tests::model_key_missing_uses_default ... ok
test settings::tests::model_string_loads_via_from_file ... ok
test settings::tests::parses_settings_without_permissions_and_hooks ... ok
test settings::tests::req175_available_models_managed_wins_over_file ... ok
test settings::tests::parse_fallback_model_flag_trims_dedups_caps_and_expands ... ok
test settings::tests::parses_claude_code_hooks_and_missing_permissions_deny ... ok
test settings::tests::parses_permissions_with_missing_allow ... ok
test settings::tests::req175_denied_default_blocked_even_without_enforce ... ok
test settings::tests::req175_denied_not_in_available_list_still_blocks ... ok
test settings::tests::req175_denied_wins_over_allowed ... ok
test settings::tests::req175_enforce_reroutes_default_to_first_available ... ok
test settings::tests::req175_enforce_all_denied_blocks_default ... ok
test settings::tests::req175_enforce_false_keeps_default ... ok
test settings::tests::req175_exact_dated_exception_ac175_05 ... ok
test settings::tests::req175_compliant_model_name_ok ... ok
test settings::tests::req175_exact_mode_from_managed ... ok
test settings::tests::req175_fallback_chain_filtering ... ok
test settings::tests::req175_family_alias_both_modes ... ok
test settings::tests::req175_managed_denied_applies_and_file_ignored ... ok
test settings::tests::req175_enforce_from_file_when_no_managed ... ok
test settings::tests::req175_prefix_blocks_and_allows_by_version ... ok
test settings::tests::req175_enforce_managed_beats_file ... ok
test settings::tests::req175_enforce_reroutes_default_and_warns ... ok
test settings::tests::req175_exact_mode_invalid_value_falls_back_to_prefix ... ok
test settings::tests::req175_file_available_match_ignored_with_warning ... ok
test settings::tests::req175_file_denied_models_ignored_with_warning ... ok
test settings::tests::req175_empty_available_array_treated_as_unset ... ok
test settings::tests::req175_enforce_all_denied_blocks_startup ... ok
test settings::tests::test_permission_prompts_deserialize ... ok
test settings::tests::req175_wrong_type_available_models_no_panic ... ok
test settings::tests::req175_model_name_path_rejected ... ok
test settings::tests::req175_no_keys_is_fail_open_and_silent ... ok
test settings::tests::test_permission_prompts_from_str_value ... ok
test settings::tests::warning_lines_name_rule_layer_and_source ... ok
test settings::tests::req175_reserved_entries_in_available_list_filtered ... ok
test settings::tests::req175_reject_message_contains_lists ... ok
test settings::tests::req175_wrong_type_bool_and_array_handled ... ok
test settings::tests::req175_managed_denied_overrides_file_available ... ok
test settings::tests::test_default_settings ... ok
test settings::tests::sandbox_section_type_error_fails_closed ... ok
test settings::tests::test_safe_mode_ignores_custom_settings_file ... ok
test settings::tests::sandbox_deny_read_parses_and_defaults_empty ... ok

test result: ok. 136 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s

     Running unittests src/lib.rs (target/debug/build/oh-my-moda-hooks/6f21446d372d1aca/out/oh_my_moda_hooks-6f21446d372d1aca)

running 13 tests
test hook::tests::claude_tool_name_maps_known_tools ... ok
test hook::tests::unsupported_hook_type_fails_closed_for_pre_tool_use ... ok
test hook::tests::stop_hook_allows_with_warning_on_other_nonzero_exit ... ok
test hook::tests::stop_hook_blocks_on_exit_2 ... ok
test hook::tests::matcher_regex_search_semantics ... ok
test hook::tests::pre_tool_use_denies_on_other_nonzero_exit ... ok
test hook::tests::pre_tool_use_receives_context_json_on_stdin ... ok
test hook::tests::stop_hook_blocks_on_stdout_decision_block ... ok
test hook::tests::pre_tool_use_allows_when_hook_exits_zero_silently ... ok
test hook::tests::pre_tool_use_denies_on_stdout_deny_json ... ok
test hook::tests::stop_hook_allows_on_exit_0_without_decision ... ok
test hook::tests::pre_tool_use_denies_on_exit_2_with_stderr_reason ... ok
test hook::tests::pre_tool_use_matcher_selects_tools ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s

     Running unittests src/lib.rs (target/debug/build/oh-my-moda-model/5d157db22586e904/out/oh_my_moda_model-5d157db22586e904)

running 12 tests
test anthropic::tests::translate_assistant_tool_calls_and_tool_results ... ok
test moda::tests::parse_legacy_args_object_passthrough ... ok
test moda::tests::parse_arguments_invalid_string_is_hard_error ... ok
test moda::tests::parse_arguments_object_passthrough ... ok
test moda::tests::parse_arguments_missing_yields_null ... ok
test anthropic::tests::translate_tools_openai_to_anthropic ... ok
test anthropic::tests::translate_raw_text_prompt_becomes_single_user_message ... ok
test anthropic::tests::translate_system_and_user_messages ... ok
test moda::tests::parse_no_tool_calls_yields_empty ... ok
test anthropic::tests::translate_tools_passthrough_input_schema ... ok
test anthropic::tests::translate_unparseable_arguments_preserved ... ok
test moda::tests::parse_arguments_json_string ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running unittests src/lib.rs (target/debug/build/oh-my-moda-skills/be6a4db8d3ce4978/out/oh_my_moda_skills-be6a4db8d3ce4978)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/build/oh-my-moda-ui/c8468fe598e50d9b/out/oh_my_moda_ui-c8468fe598e50d9b)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests oh_my_moda_agent

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests oh_my_moda_cli

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests oh_my_moda_config

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests oh_my_moda_hooks

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests oh_my_moda_model

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests oh_my_moda_skills

running 1 test
test crates/oh-my-moda-skills/src/lib.rs - (line 21) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s

all doctests ran in 3.58s; merged doctests compilation took 3.37s
   Doc-tests oh_my_moda_ui

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

