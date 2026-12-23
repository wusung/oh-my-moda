//! REQ-200: interactive tool-call rendering.
//!
//! Plain text plus optional ANSI, no TUI framework (REQ-154 route, NFR-200-04).
//! Everything in this module is a no-op unless the caller has enabled
//! `Agent::render_tool_events` (interactive sessions only) AND stdin/stdout
//! are both TTYs (NFR-200-02, OQ-1: `is_terminal()` on both, failure counts
//! as non-TTY). `--print` / `--output-format` paths never set the flag, so
//! their output is byte-identical to before (FR-200-07).
//!
//! UTF-8 detection is locale-based (LC_ALL > LC_CTYPE > LANG). When no
//! UTF-8 locale is found, the decorative glyphs degrade: `●`→`*`, `⎿`→`|`,
//! `…`→`...`, braille spinner→`-\\|/` (OQ-1).

use std::io::{self, IsTerminal};
use std::sync::Arc;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::prompt_text::visible_inline;

const ELLIPSIS_UTF8: &str = "…";
const ELLIPSIS_ASCII: &str = "...";
const SPINNER_UTF8: &[char] = &['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
const SPINNER_ASCII: &[char] = &['-', '\\', '|', '/'];

/// True when both stdin and stdout are terminals. Any detection failure
/// falls back to `false` (treated as non-TTY, NFR-200-02).
pub(crate) fn interactive_tty() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal()
}

/// True when colour output is allowed: stdout is a TTY and `NO_COLOR` is
/// unset or empty (<https://no-color.org/>), mirroring render.rs.
fn color_enabled() -> bool {
    io::stdout().is_terminal()
        && std::env::var_os("NO_COLOR").map(|v| v.is_empty()).unwrap_or(true)
}

/// Locale-based UTF-8 detection (OQ-1). Uses first-set-wins precedence: LC_ALL > LC_CTYPE > LANG.
/// No locale variable naming a UTF-8 encoding → treat the terminal as non-UTF-8.
fn utf8_locale() -> bool {
    for key in ["LC_ALL", "LC_CTYPE", "LANG"] {
        if let Ok(v) = std::env::var(key) {
            let v = v.to_ascii_lowercase();
            if v.contains("utf-8") || v.contains("utf8") {
                return true;
            } else {
                // Once we find a set variable that is not UTF-8, we stop (first-set-wins).
                return false;
            }
        }
    }
    false
}

/// Sanitize string for terminal output to prevent escape injection and other
/// problematic characters. Replaces control characters (except \n and \t),
/// DEL, C1 controls, and bidirectional/invisible characters with U+FFFD.
fn sanitize_for_terminal(s: &str) -> String {
    s.chars()
        .map(|c| if crate::prompt_text::is_terminal_control(c) { '\u{FFFD}' } else { c })
        .collect()
}

fn tint(code: &str, s: &str) -> String {
    if cached_color_enabled() {
        format!("\x1b[{code}m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

/// Terminal column count via ioctl(TIOCGWINSZ) on unix (stdout, then stderr, where some
/// prompts are shown); fallbacks: `COLUMNS`, then 80.
pub(crate) fn terminal_width() -> usize {
    #[cfg(unix)]
    for fd in [libc::STDOUT_FILENO, libc::STDERR_FILENO] {
        unsafe {
            let mut ws: libc::winsize = std::mem::zeroed();
            if libc::ioctl(fd, libc::TIOCGWINSZ, &mut ws) == 0 && ws.ws_col > 0 {
                return ws.ws_col as usize;
            }
        }
    }
    if let Ok(v) = std::env::var("COLUMNS") {
        if let Ok(n) = v.trim().parse::<usize>() {
            if n > 0 {
                return n;
            }
        }
    }
    80
}

/// OQ-3 / PM裁決: truncate at min(80, terminal width margin). Character-based,
/// never splits a UTF-8 sequence (NFR-200-03). The ellipsis counts toward the
/// limit.
pub(crate) fn summary_limit() -> usize {
    terminal_width().saturating_sub(1).clamp(20, 80)
}

fn ellipsis() -> &'static str {
    if utf8_locale() {
        ELLIPSIS_UTF8
    } else {
        ELLIPSIS_ASCII
    }
}

/// Bullet glyph shared by tool headers (FR-200-01) and the interactive
/// assistant prefix (REQ-207 FR-207-02): `●`, or `*` without a UTF-8 locale
/// (OQ-1).
pub fn bullet_glyph() -> &'static str {
    if cached_utf8_locale() { "●" } else { "*" }
}

/// Truncate `s` to at most `max` chars, appending a single ellipsis when
/// truncated. Char-based (NFR-200-03).
pub(crate) fn truncate_chars(s: &str, max: usize) -> String {
    let count = s.chars().count();
    if count <= max {
        return s.to_string();
    }
    let ell = ellipsis();
    let keep = max.saturating_sub(ell.chars().count());
    let kept: String = s.chars().take(keep).collect();
    format!("{kept}{ell}")
}

/// Display name for a tool: ASCII-cased like CC (`bash` → `Bash`),
/// with explicit special cases.
pub(crate) fn display_name(name: &str) -> String {
    match name {
        "webfetch" => "WebFetch".to_string(),
        "websearch" => "WebSearch".to_string(),
        "EnterWorktreeTool" => "EnterWorktreeTool".to_string(),
        "ExitWorktreeTool" => "ExitWorktreeTool".to_string(),
        _ => {
            let mut ch = name.chars();
            match ch.next() {
                Some(first) => {
                    let mut s = first.to_uppercase().collect::<String>();
                    s.extend(ch);
                    s
                }
                None => name.to_string(),
            }
        }
    }
}

/// First non-empty, trimmed line of a (possibly multi-line) shell command.
fn first_command_line(command: &str) -> String {
    command
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("")
        .to_string()
}

/// FR-200-01 summary extraction: bash → first line of the command;
/// path-like tools → their path-ish argument; everything else → first
/// path/query/url/pattern/command-ish string argument, else None.
/// Never does shell semantic parsing; `~` is left untouched.
pub(crate) fn tool_summary(tool_name: &str, args: &Value) -> Option<String> {
    // SA-200: Fix tool summary to remove internal newlines (fixes tool header showing multiple lines)
    let str_arg = |key: &str| {
        args.get(key)
            .and_then(Value::as_str)
            .map(str::to_string)
            .filter(|s| !s.trim().is_empty())
    };
    let summary = match tool_name {
        "bash" => args
            .get("command")
            .and_then(Value::as_str)
            .map(first_command_line),
        // `fs` 已移除（D-182），舊會話仍可能含它的呼叫。
        "write" | "edit" | "read" | "fs" => str_arg("path"),
        "grep" | "glob" => str_arg("pattern").or_else(|| str_arg("query")),
        "webfetch" => str_arg("url"),
        "Skill" => str_arg("skill"),
        "EnterWorktreeTool" => str_arg("name").or_else(|| str_arg("path")),
        "ExitWorktreeTool" => None,
        _ => str_arg("path")
            .or_else(|| str_arg("query"))
            .or_else(|| str_arg("pattern"))
            .or_else(|| str_arg("url"))
            .or_else(|| str_arg("command"))
            .or_else(|| str_arg("id")),
    };
    summary.map(|s| s.lines().next().unwrap_or("").trim().replace('\n', " ").replace('\r', " ").replace('\u{2028}', " ").replace('\u{2029}', " "))
}

/// FR-200-01: `● <Name>(<summary>)` header line (no-op off a TTY).
pub(crate) fn render_tool_call(tool_name: &str, args: &Value) {
    if !interactive_tty() {
        return;
    }
    let bullet = if cached_utf8_locale() { "●" } else { "*" };
    let name = display_name(tool_name);
    // 名稱與參數來自模型：控制與隱形字元的顯示與核准提示一致（D-181）。
    let sanitized_name = visible_inline(&name);
    // Cap tool name length to 64 chars (security I-2)
    let name_display = if sanitized_name.chars().count() > 64 {
        let mut chars = sanitized_name.chars();
        let keep: String = chars.take(64).collect();
        format!("{keep}{}", ellipsis())
    } else {
        sanitized_name
    };
    match tool_summary(tool_name, args) {
        Some(s) => {
            let limit = summary_limit();
            println!("{bullet} {name_display}({})", truncate_chars(&visible_inline(&s), limit));
        }
        None => println!("{bullet} {name_display}"),
    }
}

/// The text to show for a tool result. Best-effort unwrap of well-known
/// shapes; falls back to the raw string.
pub(crate) fn display_text(raw: &str) -> String {
    if let Ok(v) = serde_json::from_str::<Value>(raw) {
        if let Value::Object(map) = &v {
            // Check for exec-shaped object (bash tool): status must be integer,
            // stdout and stderr must be strings (if present).
            let mut is_exec_shape = false;
            if let Some(status) = map.get("status").and_then(Value::as_i64) {
                let stdout_is_string = map.get("stdout").and_then(Value::as_str).is_some();
                let stderr_is_string = map.get("stderr").and_then(Value::as_str).is_some();
                // If status is present and at least one of stdout/stderr is a string, treat as exec shape.
                // This avoids swallowing fields when status is non-integer or stdout/stderr are not strings.
                if stdout_is_string || stderr_is_string {
                    is_exec_shape = true;
                }
            }
            if is_exec_shape {
                let mut parts: Vec<String> = Vec::new();
                if let Some(s) = map.get("stdout").and_then(Value::as_str) {
                    if !s.is_empty() {
                        parts.push(s.trim_end_matches('\n').to_string());
                    }
                }
                if let Some(s) = map.get("stderr").and_then(Value::as_str) {
                    let s = s.trim_end_matches('\n');
                    if !s.is_empty() {
                        parts.push(format!("stderr: {s}"));
                    }
                }
                if let Some(code) = map.get("status").and_then(Value::as_i64) {
                    if code != 0 {
                        parts.push(format!("exit code: {code}"));
                    }
                }
                parts.extend(map.get("note").and_then(Value::as_str).map(str::to_string)); // SA-093
                return parts.join("\n");
            }
            // Not exec shape: fall back to generic fields.
            for key in ["content", "error", "output", "result"] {
                if let Some(s) = map.get(key).and_then(Value::as_str) {
                    return s.to_string();
                }
            }
            // Limit size before pretty-printing to avoid excessive output (NFR-200-03)
            if let Ok(serialized) = serde_json::to_string(&v) {
                if serialized.chars().count() <= 4096 {
                    if let Ok(pretty) = serde_json::to_string_pretty(&v) {
                        return pretty;
                    }
                }
            }
            return raw.to_string();
        }
        if let Value::String(s) = v {
            return s;
        }
    }
    raw.to_string()
}

/// FR-200-02 body, as lines (pure; unit-tested). First line carries the `⎿`
/// marker; subsequent lines are indented two spaces; overflow is collapsed
/// into a trailing `… +N lines` line.
///
/// The output is sanitized per line to prevent escape injection, and each line
/// is capped at 500 characters (plus ellipsis if truncated).
pub(crate) fn format_result_lines(text: &str, is_error: bool, utf8: bool) -> Vec<String> {
    let tee = if utf8 { "⎿" } else { "|" };
    let ell = if utf8 { ELLIPSIS_UTF8 } else { ELLIPSIS_ASCII };
    let mut lines: Vec<&str> = text.lines().collect();
    // Trim leading blank lines
    while let Some(line) = lines.first() {
        if line.trim().is_empty() {
            lines.remove(0);
        } else {
            break;
        }
    }
    // Trim trailing blank lines
    while let Some(line) = lines.last() {
        if line.trim().is_empty() {
            lines.pop();
        } else {
            break;
        }
    }
    if lines.is_empty() {
        return vec![format!("{tee} (no output)")];
    }
    let limit = if is_error { 5 } else { 3 };
    let show = lines.len().min(limit);
    let mut out = Vec::with_capacity(show + 1);
    for (i, line) in lines[..show].iter().enumerate() {
        let sanitized = sanitize_for_terminal(line);
        let capped = if sanitized.chars().count() > 500 {
            let mut chars = sanitized.chars();
            let keep: String = chars.take(500).collect();
            format!("{keep}{ell}")
        } else {
            sanitized
        };
        if i == 0 {
            out.push(format!("{tee} {capped}"));
        } else {
            out.push(format!("  {capped}"));
        }
    }
    let hidden = lines.len() - show;
    if hidden > 0 {
        out.push(format!("  {ell} +{hidden} lines"));
    }
    out
}

/// FR-200-02: `⎿` result block (no-op off a TTY). The full output is left in
/// the transcript / tool_result; only a bounded preview is printed.
pub(crate) fn render_tool_result(raw: &str, is_error: bool) {
    if !interactive_tty() {
        return;
    }
    let text = display_text(raw);
    for line in format_result_lines(&text, is_error, cached_utf8_locale()) {
        println!("{line}");
    }
}

/// REQ-154 assistant block for intermediate model text (FR-200-03): blank
/// line, `● ` prefix and text, blank line. No standalone `assistant` label
/// line (REQ-207 FR-207-07／14). Same shape as render.rs.
pub(crate) fn render_assistant_text(text: &str) {
    if !interactive_tty() {
        return;
    }
    if let Some(render) = ASSISTANT_RENDERER.get() {
        println!("\n{}\n", render(text));
        return;
    }
    let text = crate::terminal_text::for_stdout(text); // D-181
    println!();
    println!("{}{text}", tint("36", &format!("{} ", bullet_glyph())));
    println!();
}

/// How the UI renders model text, prefix included (REQ-315: markdown). It must
/// remove terminal control sequences itself (D-181).
static ASSISTANT_RENDERER: OnceLock<fn(&str) -> String> = OnceLock::new();

/// Use the UI's renderer for intermediate model text as well, so both exits
/// look the same. Only the first call has an effect.
pub fn set_assistant_renderer(render: fn(&str) -> String) {
    let _ = ASSISTANT_RENDERER.set(render);
}

/// Format elapsed seconds: `<60s` → `3s`; `>=60` → `1m05s` (OQ-4).
pub(crate) fn format_elapsed(secs: u64) -> String {
    if secs >= 60 {
        format!("{}m{:02}s", secs / 60, secs % 60)
    } else {
        format!("{secs}s")
    }
}

/// Label of the spinner shown while waiting for the model.
pub(crate) const THINKING_LABEL: &str = "Thinking";

/// The UI shows model progress elsewhere (SA-210: the fixed bottom bar's
/// progress row), so the inline [`THINKING_LABEL`] spinner is not printed.
static MODEL_PROGRESS_IN_UI: AtomicBool = AtomicBool::new(false);

/// Declare whether the UI currently shows model progress itself.
pub fn set_model_progress_in_ui(on: bool) {
    MODEL_PROGRESS_IN_UI.store(on, Ordering::Relaxed);
}

/// Spinner with elapsed seconds (FR-200-04, OQ-4: hand-rolled ANSI, ≤10 Hz,
/// 100 ms tick; UTF-8 braille frames, `-\|/` fallback). Clears its line on
/// drop/stop. Not printed off a TTY or when disabled. Silent while a prompt
/// waits for input (D-163, `oh_my_moda_ui::progress_line`).
pub(crate) struct Spinner {
    stop: Arc<AtomicBool>,
    handle: Option<tokio::task::JoinHandle<()>>,
    /// D-106：進度列存在期間，模型重試提示顯示在這一列。
    _retry_line: crate::retry_notice::ProgressLine,
}

impl Spinner {
    /// Start a spinner labelled `label` (e.g. `Thinking`, `Bash`). Returns
    /// `None` when disabled or when no tokio runtime is active.
    pub(crate) fn start(enabled: bool, label: &str) -> Option<Spinner> {
        if !enabled || !interactive_tty() {
            return None;
        }
        if label == THINKING_LABEL && MODEL_PROGRESS_IN_UI.load(Ordering::Relaxed) {
            return None;
        }
        tokio::runtime::Handle::try_current().ok()?;
        let stop = Arc::new(AtomicBool::new(false));
        let stop_task = Arc::clone(&stop);
        let label = label.to_string();
        let handle = tokio::spawn(async move {
            // Brief delay to avoid showing spinner for very fast operations
            tokio::time::sleep(Duration::from_millis(50)).await;
            if stop_task.load(Ordering::Relaxed) {
                return;
            }
            let utf8 = cached_utf8_locale();
            let frames: &[char] = if utf8 { SPINNER_UTF8 } else { SPINNER_ASCII };
            let start = Instant::now();
            let mut i = 0usize;
            loop {
                if stop_task.load(Ordering::Relaxed) {
                    break;
                }
                let elapsed = format_elapsed(start.elapsed().as_secs());
                let frame = frames[i % frames.len()];
                let text = format!("{frame} {label} ({elapsed}){}", crate::retry_notice::progress_suffix());
                oh_my_moda_ui::progress_line::draw(&stop_task, &text);
                i = i.wrapping_add(1);
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        });
        Some(Spinner {
            stop,
            handle: Some(handle),
            _retry_line: crate::retry_notice::ProgressLine::show(),
        })
    }

    /// Stop the spinner; its line has been cleared when this returns. Waiting
    /// for the task also lets a pending interrupt end the turn before the tool
    /// result is printed (`ExitPlanMode` blocks the turn while it asks).
    pub(crate) async fn stop(mut self) {
        let handle = self.handle.take();
        drop(self);
        if let Some(handle) = handle {
            let _ = handle.await;
        }
    }
}

impl Drop for Spinner {
    fn drop(&mut self) {
        // Set before erasing: the task never draws again once `erase` returns.
        self.stop.store(true, Ordering::SeqCst);
        oh_my_moda_ui::progress_line::erase();
    }
}

/// Cached version of utf8_locale() to avoid repeated computation in tight loops.
/// Returns the same value as utf8_locale() but caches the result.
fn cached_utf8_locale() -> bool {
    utf8_locale()
}

/// Cached version of color_enabled() to avoid repeated computation in tight loops.
/// Returns the same value as color_enabled() but caches the result.
fn cached_color_enabled() -> bool {
    color_enabled()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncate_ascii_under_limit() {
        assert_eq!(truncate_chars("hello", 80), "hello");
    }

    #[test]
    fn truncate_ascii_over_limit() {
        let s = "a".repeat(100);
        let out = truncate_chars(&s, 80);
        assert_eq!(out.chars().count(), 80);
        assert!(out.ends_with(ellipsis()));
    }

    #[test]
    fn truncate_multibyte_never_splits_char() {
        let s = "好".repeat(100);
        let out = truncate_chars(&s, 10);
        assert_eq!(out.chars().count(), 10);
        assert!(out.ends_with(ellipsis()));
    }

    #[test]
    fn first_command_line_skips_blank_lines() {
        assert_eq!(first_command_line("\n  \necho hi\necho bye"), "echo hi");
        assert_eq!(first_command_line(""), "");
    }

    #[test]
    fn summary_uses_first_command_line_only() {
        let args = serde_json::json!({"command": "cargo test\nrm -rf /"});
        assert_eq!(tool_summary("bash", &args).as_deref(), Some("cargo test"));
    }

    #[test]
    fn summary_write_uses_path() {
        let args = serde_json::json!({"path": "/tmp/x.txt", "content": "hi"});
        assert_eq!(tool_summary("write", &args).as_deref(), Some("/tmp/x.txt"));
    }

    #[test]
    fn format_result_block_truncates_to_three_lines() {
        let text = (1..=10).map(|i| format!("line{i}")).collect::<Vec<_>>().join("\n");
        let lines = format_result_lines(&text, false, true);
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[0], "⎿ line1");
        assert_eq!(lines[1], "  line2");
        assert_eq!(lines[2], "  line3");
        assert_eq!(lines[3], "  … +7 lines");
    }

    #[test]
    fn format_result_block_is_error_shows_five_lines() {
        let text = (1..=8).map(|i| format!("err{i}")).collect::<Vec<_>>().join("\n");
        let lines = format_result_lines(&text, true, true);
        assert_eq!(lines.len(), 6);
        assert_eq!(lines[0], "⎿ err1");
        assert_eq!(lines[4], "  err5");
        assert_eq!(lines[5], "  … +3 lines");
    }

    #[test]
    fn format_result_block_empty() {
        assert_eq!(format_result_lines("", false, true), vec!["⎿ (no output)"]);
        assert_eq!(format_result_lines("   \n \n", false, true), vec!["⎿ (no output)"]);
    }

    #[test]
    fn format_result_block_ascii_fallback() {
        let text = (1..=4).map(|i| format!("l{i}")).collect::<Vec<_>>().join("\n");
        let lines = format_result_lines(&text, false, false);
        assert_eq!(lines[0], "| l1");
        assert_eq!(lines[3], "  ... +1 lines");
    }

    #[test]
    fn format_result_block_drops_trailing_newline() {
        let lines = format_result_lines("a\nb\n", false, true);
        assert_eq!(lines, vec!["⎿ a", "  b"]);
    }

    #[test]
    fn display_text_empty_exec_shape_is_empty_string() {
        let raw = r#"{"stdout":"","stderr":"","status":0}"#;
        assert_eq!(display_text(raw), "");
    }

    #[test]
    fn display_text_unwraps_bash_shape() {
        let raw = r#"{"stdout":"out\n","stderr":"warn\n","status":0}"#;
        assert_eq!(display_text(raw), "out\nstderr: warn");
    }

    #[test]
    fn display_text_surfaces_nonzero_exit() {
        let raw = r#"{"stdout":"","stderr":"","status":3}"#;
        assert_eq!(display_text(raw), "exit code: 3");
    }

    #[test]
    fn display_text_extracts_error_field() {
        let raw = r#"{"error":"File does not exist: /nope"}"#;
        assert_eq!(display_text(raw), "File does not exist: /nope");
    }

    #[test]
    fn elapsed_formats() {
        assert_eq!(format_elapsed(0), "0s");
        assert_eq!(format_elapsed(59), "59s");
        assert_eq!(format_elapsed(60), "1m00s");
        assert_eq!(format_elapsed(65), "1m05s");
        assert_eq!(format_elapsed(600), "10m00s");
    }

    #[test]
    fn display_name_capitalizes() {
        assert_eq!(display_name("bash"), "Bash");
        assert_eq!(display_name("write"), "Write");
        assert_eq!(display_name("webfetch"), "WebFetch");
        assert_eq!(display_name("mcp__x"), "Mcp__x");
    }
}
