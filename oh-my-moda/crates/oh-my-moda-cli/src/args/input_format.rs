//! `--input-format` 的值與相依檢查（REQ-031 FR-031-01、03）。

use super::Args;
use std::io::IsTerminal;

/// 無效值與不相容的組合以 1 結束，訊息與 Claude Code 相同；互動模式也檢查。同時檢查 `--output-format`。
/// `stream-json` 而且 stdin 不是終端時視同 `-p`，與 Claude Code 相同。
pub(crate) fn check(args: &mut Args) {
    if !matches!(args.input_format.as_str(), "text" | "stream-json") {
        let shown = oh_my_moda_agent::terminal_text::for_stderr(&args.input_format);
        fail(&format!("error: option '--input-format <format>' argument '{shown}' is invalid. Allowed choices are text, stream-json."));
    }
    super::output_format::check(&args.output_format);
    if args.input_format != "stream-json" {
        return;
    }
    if args.output_format != "stream-json" {
        fail("Error: --input-format=stream-json requires output-format=stream-json.");
    }
    args.print |= args.command.is_none() && !std::io::stdin().is_terminal();
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(1)
}
