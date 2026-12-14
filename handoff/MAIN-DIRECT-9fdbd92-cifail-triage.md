**Task ID:** MAIN-DIRECT-9fdbd92-cifail
**From:** coordinator
**To:** triage
**Assignee:** triage
**Priority:** P0（main CI 紅燈；修好前每張功能 PR 的 build-test 都會被誤判 CI FAIL）
**Background:**
- 使用者經 chat 要求（2026-12-14）：「釐清來源並安排修復 main CI」。
- 來源（coordinator 查證；commit 者由時序推定）：10:26:37 推進器把主 tree 的未提交檔 boot3_hooks.rs 以 `lead-maintree-…boot3_hooks_rs` 派到 **wD:pF8＝triage tab**（不是 lead 的 wD:pT）；4 分鐘後主 tree 直接 commit 9fdbd920（reflog `main@{10:30:30} commit`）；10:33:47 #122 合併時的 main 同步把它一起推上 origin（patrol.log `[push] OK 5a9ed29..9fdbd92（4 個 commit）`）。未經 task PR、未經 CI。
- 你在 MAIN-DIRECT-9fdbd92-triage.md 的裁決「保留」當時沒有 CI 證據。新證據：
  - run 49199270251（head 9fdbd920）build-test FAIL：564 測 1 FAIL＝`oh-my-moda-cli::boot3_hooks a4_real_git_guard_blocks_git_stash`（oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs:558），tool_result＝`Hook denied tool bash: sh: 2: Syntax error: redirection unexpected`：fixture 用 bash 語法（`<<<` 等），hook 以 `sh`（Ubuntu 為 dash）執行。
  - 之前三次 main run（含 9fdbd920 前）皆 success；之後的 b3c765da／dce7e1db／a8dbbfe7 顯示 success 只因「略過：只改文件」，cargo test 沒跑，**main 仍是紅的**。
**Scope:** 重新裁決 9fdbd920，並安排讓 main 的 build-test 回綠。
**Acceptance Criteria:**
- ## Reply 寫裁決：(a) revert 9fdbd920，或 (b) 保留並修 fixture（改成 POSIX sh 語法，或 hook 命令明確用 `bash`）。兩者都必須走 task PR（task_pr.py → review → pr-merge.sh），不得再直接 commit 主 tree。
- 修正 PR 的 CI build-test **實際執行** cargo test 且 `a4_real_git_guard_blocks_git_stash` PASS（附 run id）。
- 一併交 lead：SA-242／SA-238 CI log 的 `could not lock config file /dev/null`（`GIT_CONFIG_GLOBAL=/dev/null` 下有步驟寫 global config）；非主因，可另開單。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-DIRECT-9fdbd92-cifail-triage.md
**Notes:**
- 9fdbd920 推定是本 tab 自己提交的，先前「保留」等於自審；這次修正一律由 swe 經 task PR 實作並經 review，triage 只裁決與派工。
- coordinator 建議 (b)：9fdbd920 的目的（不依賴本機 git-guard.sh 路徑）合理，問題只在 shell 方言；修 fixture 比 revert 少一輪。由你裁決。
- #113／#119／#120 的 CI 失敗是各自程式問題（E0063、E0631、自身測試），不在本單範圍。
- 流程面缺口（agent 可在主 tree commit 程式碼）由 coordinator 另以 git-guard 防護處理，不在本單範圍。

## Reply
