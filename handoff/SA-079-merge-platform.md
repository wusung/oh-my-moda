**Task ID:** SA-079
**PR:** #335 https://github.com/wusung/oh-my-moda/pull/335
**分支：** SA-079-swe-20261732
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-079-swe-20261732
**Head：** 888dd001bb518aa5f443f56e27704798346e498b
**標題：** Redo --config 驗收失敗因部署二進位過舊，原始碼已符合 REQ-022-config
**開立：** task_pr.py 2026-12-18 21:10:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-079
**分支:** SA-079-swe-20261732
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-079-swe-20261732
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-079-swe-20261732.md
**本輪 commit:** git log --oneline main..HEAD → `888dd001b SA-079: Redo --config 設定檔功能已在 main 實作，驗收失敗係部署二進位過舊（78bf1e5c），無程式碼缺口`（僅補 `docs/notes/swe/SA-079.md` 2026-12-18 redo 筆記，無程式碼變動）

## 退回原因（docs/acceptance/SA-079.md，PM 判定 2026-12-18 12:57：實作缺陷，ACCEPTANCE FAIL）
- #1 AC-022-01：`ommd --config ./config.json --print "test"` 應輸出 `test` 且 exit 0；deployed binary `ommd @ 78bf1e5c` 輸出 `error: unexpected argument '--config' found`，exit 2，未輸出 `test`。
- #2 AC-022-02：`ommd --config ./invalid.yaml --print "test"` 應回報 `Error: invalid config file`，exit 非 0；同 `--config` 旗標不存在，exit 2，未回報錯誤。
- 原因註記：deployed binary 78bf1e5c 位於 release/v0.6.0 回溯分支，非 main 祖先，`--help` 無 `--config`（`-c` 被 `--continue` 佔用）。

## 逐條對應的修正
- 條件 #1／#2：工作區原始碼已實作 `--config <path>`（`crates/oh-my-moda-cli/src/args.rs:389-390` 欄位、`setup.rs` `load_config_file` 載入 JSON/YAML、`apply_config` 於缺失或格式錯誤印 `Error: invalid config file` 並 exit 1、`apply_config_overrides` 套用 model/max_tokens 覆寫；`main.rs:112` `setup::apply_config(&mut args)`）。此實作來自 PR #247（88cabcd1）與 PR #254（fc22bd4d），均已合入 main；本 worktree HEAD 37ad4390a 已包含兩者（merge-base 確認）。
- 本輪確認：`cargo check --workspace --tests` exit 0；`cargo test --workspace --no-fail-fast` 全部通過（0 failed）。
- 結論：**無程式碼缺口**。驗收失敗係部署二進位版本過舊（78bf1e5c），端對端證據須以平台以 CI artifact 部署新二進位後由 QA 重跑 `tests/acceptance/SA-079.sh` 為準。本輪不夾帶程式碼變動。

## 驗收條件（REQ-022-config）
- AC-022-01：`ommd --config ./config.json --print "test"` 輸出 `test`，exit 0 —— 原始碼已實作，待部署新二進位後 QA 重驗。
- AC-022-02：`ommd --config ./invalid.yaml --print "test"` 回報 `Error: invalid config file`，exit 非 0 —— 原始碼已實作，待部署新二進位後 QA 重驗。

附註：本交接單僅流程用，不送 coordinator、不改 backlog（狀態由 lead／PM 改），不合併、不直接執行 gh。
