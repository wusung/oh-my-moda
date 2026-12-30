**Task ID:** SA-318
**PR:** #1039 https://github.com/wusung/oh-my-moda/pull/1039
**分支：** SA-318-swe-20262696
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-318-swe-20262696
**Head：** 3c8dfbd670106ad300fd7dab2ab547fa24ad48e7
**標題：** 只能互動使用的斜線指令在 -p 顯示不可用，不再送給模型
**開立：** task_pr.py 2026-12-30 16:48:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-318
分支: SA-318-swe-20262696
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-318-swe-20262696
交接單與審查紀錄: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-318-swe-20262696.md

## 問題

只能在互動模式使用的斜線指令（例如 `/help`、`/plan`），以 `ommd -p` 執行時會被當成一般文字送給模型。Claude Code 會印出「不可用」並結束。

## 行為變更（REQ-296 第 1 批）

- 19 個內建指令在 `-p` 印出 `/<名稱> isn't available in this environment.`，結束碼 0，不執行指令，也不送模型請求。`json`、`stream-json` 的 `result` 是同一句，`is_error` 為 `false`。
- Claude Code 有而 ommd 尚未提供的指令（例如 `/memory`、`/hooks`）也一樣；有同名的自訂命令或技能時以使用者的為準。
- `text`、`json` 在檢查模型與金鑰之前就回覆；端點尚未受信任時也能使用。
- 斜線前有空白或不認得的名稱，照舊當成一般訊息送出，並保留前面的空白。

**不相容變更：** `ommd -p "/permissions"` 與 `ommd -p "/usage-credits"` 之前會印出內容，現在不可用（PM 裁決 OQ-1），請改在互動模式執行。`/usage`、`/cost`、`/stats` 在 `-p` 照常使用。

## 改動

- `slash_commands/registry`：新增 `PrintKind::Unavailable` 與尚未提供的指令清單。
- `commands/default/print_unavailable.rs` 取代 `print_disabled.rs`，`--disable-slash-commands` 也由它處理；刪除 `print_permissions.rs`。
- `setup/endpoint_trust.rs`、`piped_prompt.rs`：以原文判斷是否為指令。
- 既有測試：`sa013_`、`d015_` 的 `/permissions` 斷言改在互動模式執行，內容不變；`sa027_`、`sa100_`、`d114_` 更新為新行為。
- `docs/usage.md`、`docs/notes/swe/SA-318.md`。

## 不在本次範圍

REQ-296 後續批次：其餘指令在 `-p` 的本機執行、技能與自訂命令展開。

## 測試（GitHub Actions）

| 範圍 | commit | 結果 |
|---|---|---|
| `oh-my-moda-agent --lib` | `7e07bfd0d`（之後沒有改 agent） | 1376 過，0 失敗（run 52711405281） |
| `oh-my-moda-cli --lib` | `3c8dfbd67` | 301 過，0 失敗，3 略過（run 52714711767） |
| `sa027_` | `3c8dfbd67` | 4 過，0 失敗（run 52714014837） |
| `sa031_` | `3c8dfbd67` | 27 過，0 失敗（run 52714391108） |
| `sa318_` | `40a0c0424` | 10 過，0 失敗（run 52711818436） |
| `sa013_` | `40a0c0424` | 9 過，0 失敗（run 52712080832） |
| `d015_` | `40a0c0424` | 5 過，0 失敗（run 52712429976） |
| `sa100_` | `40a0c0424` | 5 過，0 失敗（run 52712782273） |
| `d114_` | `40a0c0424` | 63 過，0 失敗（run 52713079633） |

`40a0c0424` 與 `3c8dfbd67` 只差 `sa027_` 的一個斷言。過程中的失敗：`oh-my-moda-agent --lib` 在 `172b7c63d` 失敗 1 項（run 52710947475），`sa027_` 在 `40a0c0424` 失敗 1 項（run 52713405213）；兩者都是舊測試仍預期 `/permissions`、`/usage-credits` 可用，已更新。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1039 370190a12312f75a9221b40b80fe3915c42a170c（pr_merge.py）
