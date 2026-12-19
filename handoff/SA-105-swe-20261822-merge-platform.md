**Task ID:** SA-105-swe-20261822
**PR:** #386 https://github.com/wusung/oh-my-moda/pull/386
**分支：** SA-105-swe-20261822
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-105-swe-20261822
**Head：** ed827a1aaacf1e80b7065680a5fb404b630c3586
**標題：** SA-105: update/upgrade 下載顯示進度（NFR-105-01）
**開立：** task_pr.py 2026-12-19 16:22:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-105-swe-20261822
**分支:** SA-105-swe-20261822
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-105-swe-20261822/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-105-swe-20261822.md
**git log --oneline main..HEAD:**
ed827a1aa SA-105: update/upgrade 子命令下載顯示進度（NFR-105-01）

## 改了哪些檔與原因
- oh-my-moda/crates/oh-my-moda-cli/src/commands/update.rs：在 ommd update 下載新版本時於 stderr 顯示下載進度（每 500 ms 節流，含位元組數與百分比），滿足 REQ-105 NFR-105-01。維持原子替換、SHA-256 驗證與失敗保留舊版安裝；不修改使用者設定與資料。

## 驗收條件（REQ-105）
- FR-105-01/02：`ommd update`（別名 `ommd upgrade`）查詢最新版本並與目前版本比較，有新版且為原生安裝時下載、驗證、原子替換並輸出版本號（現有 SA-092 實作）。
- FR-105-03：套件管理器安裝時不自行改寫檔案，輸出對應套件管理器更新指令（現有，透過 OMMD_UPDATE_PACKAGE_MANAGER 環境變數與路徑偵測）。
- FR-105-04：佇列語義（Claude 回應完畢後執行）由 agent/interactive 層支援，不在本子命令實作，屬其他任務範圍。
- NFR-105-01：下載時顯示進度資訊（本次實作，每 500 ms 報一次，完成後換行）。
- NFR-105-02：更新失敗給出明確錯誤（現有，HTTP/IO/校驗不符皆回非零退出並保留現行安裝）。
- NFR-105-03：不修改或刪除使用者自訂設定與資料（現有，僅替換執行檔）。

## 驗證結果
- cargo check -p oh-my-moda-cli --tests：通過（exit 0）。
- cargo test -p oh-my-moda-cli -- update：5 通過 / 0 失敗。
- cargo test --workspace --no-fail-fast：通過（exit 0）。
- scripts/py/module_lint.py：MODULE-LINT OK，無新違規。

## 未做的原因（範圍規則：只修本任務的問題）
- FR-105-04 佇列語義：需 agent/interactive 層支援，屬其他任務，不在本子命令實作範圍，於 PR 說明說明未做原因。

**已合入：** PR #386 f7c0469266b1696192566ceeaad69efa7e454739（pr_merge.py）
