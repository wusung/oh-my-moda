**Task ID:** PR-718-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-196 的 PR #718（swe 分支 `D-196-swe-20262326`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f900e6a89f94bb61631efabebdc2726508862a92
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-718/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-196 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-196-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-718/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-718/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-718/PR.part-02.diff | 2054／286 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-718/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-718/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f900e6a89f94bb61631efabebdc2726508862a92`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-718-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** f900e6a89f94bb61631efabebdc2726508862a92
**Review：** PASS

已讀完三份 diff，並對照 REQ-004 FR-004-07～10、AC-004-06～08、OQ-1 與任務 worktree 的相關原始碼。只讀程式碼，沒有執行測試；測試結果以 CI 為準。

判定順序符合 FR-004-07：hook 先執行並合併，之後依序為不可略過的拒絕、ask 規則、hook `ask`、受保護路徑、hook `allow`、原有判定。設定檔解析失敗時 `allow` 不會放行。`run` 與 `run_streaming` 每次呼叫都只執行一次 hook，判定、詢問與執行使用同一份生效參數。`updatedInput` 驗證失敗時不執行，也不退回原參數。既有斷言的變更都有對應條文。

`defer` 暫排在 `ask` 之後，與 FR-004-10 的字面順序不同。`defer` 目前沒有效果，照條文排會讓另一個 hook 的 `ask` 消失，此安排較安全，可以接受；SA-169 實作時須對調。

不影響合入的觀察一：`docs/usage.md` 寫核准工具改寫參數後「仍會重驗 deny 規則」，但 `file_gate.rs` 的 `check_before_run()` 只對檔案工具重驗（`target` 為 `None` 時略過），Bash 命令被核准工具改寫後不會重驗 `Bash(...)` deny 規則。這個缺口在本 PR 之前就有，但以前 hook 會看到改寫後的命令，現在依 FR-004-09 不重跑。建議另開任務補上 Bash 重驗，或修正文件；`d196_hook_safety.rs` 的 `prompt_tool_rewrite_does_not_rerun_hooks` 也沒有真的改寫參數。

不影響合入的觀察二：`run_streaming` 在自動拒絕（dontAsk 等）、分類器失敗後拒絕與 plan 模式未執行這三個提早返回的分支沒有呼叫 `show_notices()`，hook 失敗提示不會顯示。只影響顯示，不影響權限判定。
