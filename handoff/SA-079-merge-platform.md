**Task ID:** SA-079
**PR:** #254 https://github.com/wusung/oh-my-moda/pull/254
**分支：** SA-079-swe-20261563
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-079-swe-20261563
**Head：** 40e96a83dd069dde8e5d2247a1201b85fcd3182a
**標題：** Redo SA-079：--config 設定檔旗標來源已實作，部署二進制 78bf1e5c 尚未同步
**開立：** task_pr.py 2026-12-17 07:32:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-079
分支: SA-079-swe-20261563
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-079-swe-20261563
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-079-swe-20261563.md
main..HEAD:
40e96a83 SA-079: Redo 確認 --config 設定檔旗標已於 main 實作，部署二進制 78bf1e5c 尚未同步

本輪不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會關本 tab。

## 退回原因與本輪處理（逐條對應 docs/acceptance/SA-079.md；PM 判定：實作缺陷）

| # | 驗收條件 / 退回原因（原文） | 本輪處理 |
|---|---|---|
| AC-022-01 | deployed binary `ommd @ 78bf1e5c` 不接受 `--config` 旗標，`error: unexpected argument '--config' found`，exit 2，**未輸出 `test`** | worktree 來源 HEAD e9ad0af5 已含 `--config` 實作（commit 88cabcd1，PR #247 已合入 main）：args.rs 新增 `--config <path>` 欄位；setup.rs `load_config_file` 載入 JSON/YAML、`apply_config` 於缺失或格式錯誤印出 `Error: invalid config file` 並 exit 1；main.rs 在 `apply_settings_arg` 之後呼叫 `setup::apply_config(&mut args)`。來源層面無缺口，故本輪無程式碼變更；端對端驗收須待平台以 CI artifact 部署新二進制後，由 QA 重跑 tests/acceptance/SA-079.sh |
| AC-022-02 | 同樣因 `--config` 旗標不存在，輸出 `error: unexpected argument '--config'`，exit 2，**未回報 `Error: invalid config file`** | 同上；setup.rs `apply_config` 錯誤路徑已印出 `Error: invalid config file` 並以非零退出碼結束（REQ-022-config FR-022-02） |

## 根因
部署二進制版本過舊：78bf1e5c 位於 release/v0.6.0 回溯分支，**並非 e9ad0af5 的祖先**，未包含 main 上已合入的 `--config` 設定檔功能；舊二進制 `--help` 中亦無 `--config`（`-c` 短旗標已被 `--continue` 佔用）。

## 驗收條件（REQ-022-config）
- AC-022-01：`ommd --config ./config.json --print "test"`，config.json 正確時輸出 `test`、退出碼 0 —— 來源已實作 `--config` 讀取與套用，端對端實測待部署新二進制後由 QA 裁定。
- AC-022-02：`ommd --config ./invalid.yaml --print "test"` 回報 `Error: invalid config file`、退出碼非 0 —— 來源已實作 `Error: invalid config file` + exit 1。

## 本機驗證
- `cargo check --workspace --tests`：通過（無錯誤）
- `cargo test --workspace --no-fail-fast`：exit 0，所有測試組件 `0 failed`
- `cargo build` 被 cargo-gate 擋（本機僅放行 check/test；執行檔來自 CI artifact），故無法在本機產出二進制重跑 QA 驗收腳本

## 產出物
- oh-my-moda/docs/notes/swe/SA-079.md：2026-12-17 swe-20261563 Redo 筆記（結果／根因／教訓），與說明同一個 commit 40e96a83
