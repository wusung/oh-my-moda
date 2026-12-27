**Task ID:** D-204
**PR:** #888 https://github.com/wusung/oh-my-moda/pull/888
**分支：** D-204-swe-20262513
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-204-swe-20262513
**Head：** f0de17373bf24135877e01302618ffb27bdf6e7f
**標題：** D-204: 將不存在的 /compact 提示改為 /autocompact 或 /clear
**開立：** task_pr.py 2026-12-27 10:32:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-204：PR #888（head b51dd8a09）因 review agent FAIL 退回，修正後重推（同一張 PR #888 更新）。

**Task ID:** D-204
**分支:** D-204-swe-20262513
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-204-swe-20262513
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-204-swe-20262518.md

本次修正（head f0de17373，與修正筆記同一個 commit）：
- docs/usage.md：移除殘留的 /compact 範例（原 :2284、:2427），將超過 100% 容量警示的釋放空間建議（原 :2273、:2397）改為「如 /autocompact 或 /clear」，刪除 /compact 互補指令段落（原 :2275）。
- docs/notes/swe/D-204.md：補上 2026-12-27 swe-20262518 修正筆記（結果、根因、教訓）。

原因：merge platform 承諾的「移除 docs/usage.md 的 `ommd /compact` 範例」未落實，與本任務「不再提示不存在的 /compact」目的不符（參考 /home/ubuntu/Workspace/oh-my-moda/handoff/D-204-verify-fail.md）。上一輪只改 Rust 原始碼與測試，文件未實際編輯，導致 PR 檢查沒過。

git log --oneline main..HEAD：
f0de17373 D-204: 移除 docs/usage.md 殘留的 /compact 範例與建議
b51dd8a09 D-204: 將不存在的 /compact 提示改為 /autocompact 或 /clear
7c3a2084c fix(d-204): 將提示中不存在的 /compact 改為 /autocompact 或 /clear

驗收條件：
- docs/usage.md 不再出現 /compact（已以 grep 核對，exit code 1 = 無匹配）。
- cargo check --workspace --tests：通過（exit code 0；僅預先存在的 warnings）。
- cargo test -p oh-my-moda-agent --lib autocompact：19 passed；--lib context_command：14 passed。
- 純文件任務：不涉及 Rust 程式碼變更。

**純文件：** 是

**已合入：** PR #888 9cc28185d426beb96468ed01e3b55f268571d4a1（pr_merge.py）
