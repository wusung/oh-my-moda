//! beta 標頭的啟動設定：`--betas` 與 `OMMD_BETAS`（REQ-022；SA-022）。

use oh_my_moda_agent::terminal_text::for_stderr;
use oh_my_moda_config::debug::log;
use oh_my_moda_config::env::lookup_env;
use oh_my_moda_model::betas;

const NAME: &str = "OMMD_BETAS";

/// 旗標只在 `-p` 生效；環境變數兩種模式都生效。
pub(crate) fn apply(print: bool, flag: &[String]) {
    if !print && !flag.is_empty() {
        eprintln!("warning: --betas only applies with -p; ignored");
    }
    let flags = flag.iter().map(String::as_str).filter(|_| print);
    let variable = lookup_env(NAME);
    let (names, invalid) = betas::parse(flags.chain(variable.as_deref()));
    for name in &invalid {
        eprintln!(
            "warning: ignoring invalid beta name '{}': use letters, digits, '-', '_' and '.'",
            for_stderr(name)
        );
    }
    if !names.is_empty() {
        oh_my_moda_config::debug::log("model", format!("anthropic-beta: {}", names.join(",")));
    }
    betas::install(&names);
}
