/// REQ-196：`--max-turns` 僅 `--print` 模式可用；`print` 為 true 時設定 `-p` 上限（旗標 > `OMMD_MAX_ITERATIONS` > `-p` 預設無上限）；純互動模式下印出錯誤並 `exit 2`，指引使用者改用 `-p` 或 `OMMD_MAX_ITERATIONS`。
pub(crate) fn apply_max_turns(print: bool, max_turns: Option<u32>) {
    if print {
        oh_my_moda_agent::loop_::configure_print_mode(max_turns);
    } else if max_turns.is_some() {
        eprintln!("Error: --max-turns is only supported with --print (-p). Use 'ommd -p \"<prompt>\" --max-turns N' or set OMMD_MAX_ITERATIONS to override the iteration limit in interactive mode.");
        std::process::exit(2);
    }
}
