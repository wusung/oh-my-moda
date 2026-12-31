# QA 抽審 BOOT-3（main 51327b98d；部署版 0.0.0-main.gc44b5b8e1；2026-12-31 10:55；稽核者 lead）

BOOT-3 沒有 REQ 檔。條件取自 backlog、`handoff/BOOT-pm.md`（第 19 行與 §3）、`handoff/BOOT-3-swe-1063.md`（A1～A7）。

程序要求在本機跑 `cargo test`，但現行規定本機不跑，所以改用部署版 commit `c44b5b8e1` 的 main CI（run 52878055230，全套 7879 passed、11 skipped）。

| # | 驗收條件 | 報告宣稱 | 獨立證據（指令＋真實輸出摘要） | 判定 |
|---|---|---|---|---|
| 1 | 請 ommd 執行 `git stash` 會被 git-guard 擋下，輸出含「已攔截」 | PASS（c28b13524） | 部署版實跑 `tests/acceptance/BOOT-3.sh`：`PASS §3-1`。會話檔的工具結果為「Hook denied tool bash: 已攔截：禁止 git stash…」、`is_error:true`；`tracked.txt` 仍是 ` M`，stash 0 筆 | ✅ |
| 2 | git-guard 必須生效 | 有效 | 同第 1 項；`unexecuted-cmd.log` 另有 swe-ommd（`wD:pDM`，用 ommd 執行）的 22 筆 `DENY git/git` | ✅ |
| 3 | herdr-prompt-guard 必須生效 | 未單獨列證據 | `unexecuted-cmd.log` 有 `wD:pDM` 的 5 筆 `DENY herdr-prompt/relpath`、4 筆 `DENY herdr-prompt/missing`。沒有另外實測 | ✅ |
| 4 | edit-guard 必須生效 | 有效 | 已依使用者 2026-12-10 指示移除（commit `b0c2e3e22`） | 不適用 |
| 5 | **unexecuted-cmd-guard（Stop hook）必須生效** | 只以自製 Stop hook 驗過（A5），報告沒有提到真正的 unexecuted-cmd-guard | 部署版實測：請 ommd 只回覆文字 `git commit -m boot3-audit`、不呼叫工具。回合直接結束，沒有被要求重做，`unexecuted-cmd.log` 也沒有新紀錄。原因見下方 | ❌ |
| 6 | A1：PreToolUse hook 結束碼 2 → 工具不執行，理由回給模型 | PASS | `a1_pretooluse_exit2_denies_bash_and_skips_execution` 斷言標記檔不存在、第二次請求含理由與 `is_error`；CI PASS | ✅ |
| 7 | A2：matcher `Write\|Edit` 擋 Write、不擋 Bash | PASS | `a2_*` 兩項，正反兩面都有斷言；CI PASS | ✅ |
| 8 | A3：hook 以 JSON 拒絕，理由回給模型 | PASS | `a3_stdout_json_deny_feeds_reason_to_model` 斷言標記檔不存在、請求含理由；CI PASS | ✅ |
| 9 | A4：真正的 git-guard 擋下 `git stash` | PASS | 測試現在用自製腳本代替 git-guard，名稱 `a4_real_git_guard…` 與檔頭說明已不符；真正的 git-guard 由第 1 項的驗收腳本涵蓋 | ✅ |
| 10 | A5：Stop hook 阻擋後重問，達上限強制結束 | PASS | `a5_stop_hook_blocks_twice_then_forced_stop`：上限設 2，恰好 3 次請求，後兩次都含理由；CI PASS | ✅ |
| 11 | A7：`permissions.deny` 生效，優先於 auto，沒設定時仍可解析 | PASS | `a7_*` 四項，含 Write 被擋而 Bash 可執行的對照；CI PASS | ✅ |

## 第 5 項失敗的原因

unexecuted-cmd-guard 要讀會話檔，才知道模型列出的指令有沒有執行過。兩處都不通：

1. ommd 傳給 Stop hook 的輸入沒有 `transcript_path`（`crates/oh-my-moda-hooks/src/hook/stop.rs` 的 `run_stop` 只送 `session_id`、`cwd`、`stop_hook_active`、`last_assistant_message`、`scratchpad_dir`）。腳本找不到檔案就直接放行。Claude Code 的所有 hook 事件都有這個欄位。
2. 就算補上路徑，腳本也讀不出內容。它只認 Claude Code 的格式（`message.content`），ommd 的會話檔是 `text` 與 `tool_calls`。用同一段回覆直接測腳本：ommd 格式沒有輸出（放行），Claude Code 格式輸出 `"decision":"block"`。

性質是漏測，不是造假：A5 測的是 Stop hook 的一般機制，沒有人用真正的 unexecuted-cmd-guard 驗過。

實際影響：用 ommd 執行的 swe-ommd 若只把指令寫在回覆裡而沒有執行，不會被要求重做。

證據目錄：`/home/ubuntu/ommd-sandbox/audit-BOOT-3-202612311046`

AUDIT FAIL
