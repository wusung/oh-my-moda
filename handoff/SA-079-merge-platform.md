**Task ID:** SA-079
**PR:** #254 https://github.com/wusung/oh-my-moda/pull/254
**分支：** SA-079-swe-20261563
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-079-swe-20261563
**Head：** a11b18e21b12a073a26d8afc12a43b3e9d8a315f
**標題：** 修正 PR 說明標註純文件，補 swe-20261565 筆記節
**開立：** task_pr.py 2026-12-17 08:24:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-079
分支: SA-079-swe-20261563
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-079-swe-20261563
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-079-swe-20261563.md

main..HEAD:
a11b18e2 SA-079: 修正 PR 說明標註純文件，補 swe-20261565 筆記節（結果／根因／教訓）
40e96a83 SA-079: Redo 確認 --config 設定檔旗標已於 main 實作，部署二進制 78bf1e5c 尚未同步

本輪修正與原因：
- 僅修 docs/notes/swe/SA-079.md，尾端新增 2026-12-17 swe-20261565 節（結果／根因／教訓），與修正同一個 commit a11b18e2。
- merge-guard FAIL 原因（handoff/SA-079-verify-fail.md）：crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」。HEAD 40e96a83 僅含筆記檔，本輪無程式碼缺口，故本輪無程式碼變更。
- AC-022-01／AC-022-02 的 --config 來源實作已在 main（commit 88cabcd1，PR #247 已合入 main：args.rs --config <path> 欄位；setup.rs 載入 JSON/YAML、apply_config 於缺失或格式錯誤印出 Error: invalid config file 並 exit 1；main.rs 在 apply_settings_arg 之後呼叫 setup::apply_config）。來源層面無缺口；端對端驗收受限於部署二進制 78bf1e5c 過舊（release/v0.6.0 回溯分支，非 e9ad0af5 祖先），須待平台以 CI artifact 部署新二進制後由 QA 重跑 tests/acceptance/SA-079.sh。

驗收條件（REQ-022-config，docs/acceptance/SA-079.md）：
- AC-022-01：ommd --config ./config.json --print "test"，config.json 正確時輸出 test、退出碼 0 —— 來源已實作 --config 讀取與套用，端對端實測待部署新二進制後由 QA 裁定。
- AC-022-02：ommd --config ./invalid.yaml --print "test" 回報 Error: invalid config file、退出碼非 0 —— 來源已實作 Error: invalid config file + exit 1（REQ-022-config FR-022-02）。

本機驗證（worktree oh-my-moda/）：
- cargo check --workspace --tests：通過（exit 0，僅既有 warnings）
- cargo test --workspace --no-fail-fast：exit 0，所有測試組件 0 failed
- cargo build 被 cargo-gate 擋（本機僅放行 check/test；執行檔來自 CI artifact）

**純文件：** 是

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #254 fc22bd4ddce657bf6ddbb0331d0b8929e62d1363（pr_merge.py）
