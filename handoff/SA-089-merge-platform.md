**Task ID:** SA-089
**PR:** #699 https://github.com/wusung/oh-my-moda/pull/699
**分支：** SA-089-swe-20262309
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-089-swe-20262309
**Head：** 59378e4d3e943934aa36e2735ba56a25b013fb8b
**標題：** Redo purge 刪除 ommd 自己的會話；--all -i 逐一詢問專案條目（SA-089 + D-170）
**開立：** task_pr.py 2026-12-23 13:21:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**SA-089 + D-170**

**Task ID:** SA-089（併入 D-170）
**分支:** SA-089-swe-20262309
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-089-swe-20262309
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-089-swe-20262309.md、/home/ubuntu/Workspace/oh-my-moda/handoff/SA-089-swe-20262315.md（本次補充）

```
$ git log --oneline --no-merges main..HEAD
59378e4d3 SA-089: purge 輸出補列仍留有資料的位置（~/.ommd.json、trusted-folders、usage-data）
ca4801e77 SA-089: Redo purge 刪除 ommd 自己的會話與計畫檔；--all -i 逐一詢問專案條目（D-170）
```

## 使用者可見的變更
- `ommd purge <路徑>` 會刪除在該專案（含子目錄）執行過的 ommd 會話：逐字稿、紀錄檔，以及預設目錄 `~/.moda/plans/` 內該會話的計畫檔。`--all` 刪除全部會話。
- 看不出屬於哪個專案的會話，`purge <路徑>` 會保留，並列出數量與原因；只有 `--all` 會刪。
- 輸出多了提醒（執行中的會話請先結束）與沒有清除的資料：自訂 `plansDirectory`、checkpoints、貼上快取、背景會話紀錄、scratchpad。
- **本次補充（PM 2026-12-23 要求）：** 沒有清除的資料再列出三個位置：`~/.ommd.json` 的專案條目（可能含 MCP 伺服器設定與金鑰）、`~/.config/ommd/trusted-folders` 的信任紀錄、insights 的使用資料目錄（`~/.claude/usage-data`，可由 `OMMD_USAGE_DATA_DIR` 改變）。計畫、`--dry-run` 與摘要都會出現；只印固定說明，不讀取檔案，也不刪除。`docs/usage.md` 列出全部位置與手動移除方法。
- 會話執行中被清除後可以繼續使用；再次寫入時重建含 `cwd` 的紀錄檔，但不寫回已清除的名稱、PR 與待辦。
- 會話目錄或計畫目錄讀不到時，結束碼 1，什麼都不刪。
- D-170：`ommd purge --all -i` 對 `~/.claude.json` 每個專案條目各問一次，只移除答 `y` 的。

## 對應退回原因
| 項目 | 修正 | 測試（`tests/sa089_purge_sessions.rs`） |
|---|---|---|
| 驗收 2c、AC-069-10、FR-069-12 (a) | 以紀錄檔的 `cwd` 判定，依路徑元件比對；`app-2` 不受影響 | `ac_069_10_…`（`ommd -p`＋本機 stub 產生會話）、`sessions_match_by_normalized_cwd` |
| AC-069-11、FR-069-12 (b)(c) | 無法判定的保留並計數；`--all` 只刪 UUID 檔名的會話檔，`notes.txt`、`usage-snapshot.json` 不動 | `ac_069_11_…` |
| AC-069-12、FR-069-12 (d)(e) | 一併刪除並提醒；`HistoryRecorder` 寫入前補回紀錄檔 | `ac_069_12_…`、`history/session_record/tests.rs` |
| FR-069-12 (f) | 每個會話一項，`-i` 各問一次；清單與實際刪除相同 | `interactive_asks_once_per_session`、`ac_069_10_…` |
| AC-069-13、FR-069-13、FR-069-14 | 計畫檔隨會話刪除；自訂目錄只說明位置（取被清除專案的設定） | `ac_069_13_…`（2 條） |
| FR-069-14 (c)（本次補充） | `purge/notes.rs` 的 `print_remaining()` 補三行 | `remaining_user_files_are_named_but_not_shown`（不印出假金鑰標記、檔案逐位元組不變）；PTY：`d155_subcommand_typeahead.rs` 的 `purge_plan_names_remaining_user_files` |
| D-170 | 先逐條詢問，再一次寫入；全部答 `n` 時不寫檔、不備份 | `d170_…`（全 `n`／Enter、全 `y`、混合）；PTY：`d155_subcommand_typeahead.rs` 的 `purge_all_each` |

逐字稿或計畫檔刪除失敗時保留紀錄檔，下次 purge 仍找得到該會話（`failed_transcript_keeps_the_record`）。

## 測試結果
### 本次補充（59378e4d3，已併入 main）
修正前：`remaining_user_files_are_named_but_not_shown ... FAILED`（`--dry-run` 應列出 `~/.ommd.json` 一次，left: 0、right: 1）；修正後通過。PTY 測試在修正後才加，沒有修正前的失敗紀錄。

- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --exclude oh-my-moda-cli --no-fail-fast`：1586 passed／0 failed／1 ignored；`cargo test -p oh-my-moda-cli --no-fail-fast`：1370 passed／0 failed／3 ignored。
- `module_lint.py`：MODULE-LINT OK，沒有調整基準。

### 前一次提交（ca4801e77）
修正前（只加測試、未改程式）：
```
test ac_069_10_deletes_real_sessions_of_the_project_only ... FAILED
test ac_069_11_undetermined_sessions_are_kept_unless_all ... FAILED
test ac_069_12_running_session_recreates_its_record ... FAILED
test ac_069_13_custom_plans_directory_is_kept ... FAILED
test ac_069_13_plan_files_follow_their_session ... FAILED
test d170_all_interactive_asks_for_each_project_entry ... FAILED
test failed_transcript_keeps_the_record ... FAILED
test interactive_asks_once_per_session ... FAILED
test sessions_match_by_normalized_cwd ... FAILED
test unreadable_sessions_dir_stops_before_deleting ... FAILED
test result: FAILED. 0 passed; 10 failed
```
修正後：`test result: ok. 10 passed; 0 failed`。

- `cargo check --workspace --tests`：通過。
- 整個 workspace 的測試分兩個指令平行執行：`--workspace --exclude oh-my-moda-cli` 1564 passed／0 failed／1 ignored；`-p oh-my-moda-cli` 1352 passed／0 failed／3 ignored。
- `module_lint.py`：MODULE-LINT OK，沒有調整基準。
- 所有測試都在暫存 HOME 執行。`tests/purge.rs` 原本沒有設 `OMMD_SESSIONS_DIR`，已補上，避免繼承環境變數而刪到真實會話。

## 未做與限制
- FR-069-08～11、AC-069-06～09：D-165 已完成，本 PR 未改；既有 `d165_*` 測試通過。
- AC-069-12 的自動測試以管線輸入操作互動會話，不是 PTY；請 qa 在終端實測。
- 執行中的會話若剛好在刪除逐字稿與紀錄檔之間寫入，會暫時留下沒有紀錄檔的逐字稿；該會話下次寫入時補回。若之後不再寫入，只有 `--all` 會刪。
- 背景會話紀錄（`~/.moda/background-sessions`，含啟動參數）本 PR 不刪，只在輸出說明；刪除由 SA-344 處理（FR-069-15）。
- `~/.ommd.json` 的專案條目與 `trusted-folders` 的實際刪除由 SA-344 處理（FR-069-16）。
- `-i` 沒有計畫畫面，未清除的位置只出現在摘要。
- `docs/usage.md` 的兩條已知限制（SA-089、D-170）沒有改：仍適用於已出版的版本，請在 v0.11.0 出版時更新。
- 合入後請通知 PM 以合併 sha 歸 v0.11.0（backlog SA-089 列的要求）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #699 7f1b8c6dbf87626b0eda714f794ab52ccea99329（pr_merge.py）
