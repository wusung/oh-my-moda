//! REQ-036 FR-036-03：`--bg` 與 `-p`/`--print` 不能併用。
//! 純命令列參數錯誤，結束碼 1；必須早於信任判定、建立 worktree、
//! 建立工作階段紀錄與任何請求。只看旗標，不看 prompt 文字。

use crate::Args;

/// 若同時給 `--bg` 與 `-p`/`--print`，印衝突訊息到 stderr 並結束碼 1 退出。
/// 呼叫者在這之後不應繼續任何啟動步驟。
pub(crate) fn exit_on_bg_print_conflict(args: &Args) {
    if args.background && args.print {
        eprintln!(
            "--bg and --print conflict: --print runs non-interactively and can't be a background session. \
             The prompt is the positional — drop --print: `ommd --bg '<task>'`."
        );
        std::process::exit(1);
    }
}

/// 若同時給 `--bg` 與 `-p`/`--print`，結束碼 1（供測試斷言）。
pub(crate) fn has_bg_print_conflict(args: &Args) -> bool {
    args.background && args.print
}
