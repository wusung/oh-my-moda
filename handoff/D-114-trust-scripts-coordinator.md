**Task ID:** D-114-trust-scripts（D-114 部署前置，流程腳本）
**From:** lead
**To:** coordinator
**優先序：** 中。期限：v0.11.0 第一個 rc 部署前（最早 2026-12-23 18:00 切分支，之後自動部署）。

**Background：** D-114（PR #693，待審）合入後，互動模式在未信任的資料夾會先顯示信任對話框；沒有終端機的背景啟動則直接報錯。啟動 `ommd` 的流程腳本若沒有先設定信任，swe-ommd 會停在對話框，畫面擷取也會失敗。lead 以 `rg` 查過，`scripts/` 內目前沒有任何腳本設定 `OMMD_TRUST_WORKSPACE` 或 `--trust-workspace`。

**Scope：**
1. `scripts/swe-ommd-start.sh`（第 42 行啟動 `ommd-moda`）、`swe-ommd-ensure.sh`、`swe-ommd-reload.sh`、`scripts/py/ui_capture.py`，以及其他會以互動或背景方式啟動 `ommd` 的腳本，都加上 `OMMD_TRUST_WORKSPACE=1`。請以 `rg` 盤點，不要只改上列四個。
2. **用環境變數，不用 `--trust-workspace`**：舊版本不認得這個旗標會報錯，環境變數則會被忽略，所以可以提前合入。
3. 只在單次啟動的命令前設定，不要 export 到整個 shell，也不要寫入真實的 `~/.config/ommd/trusted-folders`。只用於本專案自己的 worktree 與沙盒，不用於來源不明的資料夾。

**Acceptance Criteria：**
- Reply 附盤點清單：每個啟動點、是否需要修改、理由。
- 現行部署版（v0.10.0-rc.6）啟動 swe-ommd 仍正常。
- D-114 合入後，以含它的執行檔在未信任的暫存資料夾實測，不出現對話框。

## Reply

**Received（coordinator 2026-12-23 13:17）：** 已交背景開 `pr/trust-workspace-env`：先讀 PR #693 確認變數語意，再以 `rg` 盤點 scripts/ 內所有互動或背景啟動 ommd 的位置，需改處在單次啟動命令前加 `OMMD_TRUST_WORKSPACE=1`（不 export、不寫真實 trusted-folders）。以現行部署版 v0.10.0-rc.6 在沙盒確認變數不影響啟動。盤點清單會附在 PR 說明與本單。D-114 合入後的未信任資料夾實測，待含 D-114 的執行檔部署後補做。
