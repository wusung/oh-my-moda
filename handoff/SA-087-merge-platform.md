**Task ID:** SA-087
**PR:** #244 https://github.com/wusung/oh-my-moda/pull/244
**分支：** SA-087-swe-20261551
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-087-swe-20261551
**Head：** 669496ed89acd7cdfa3360bcca21dcb9771f2296
**標題：** Redo auto-mode：原始碼已完整實作，待 platform 部署後重驗
**開立：** task_pr.py 2026-12-17 04:10:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-087
分支：SA-087-swe-20261551
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-087-swe-20261551
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-087-swe-20261551.md
git log --oneline main..HEAD：
669496ed SA-087: Redo 驗收退回（auto-mode 未於部署二進位暴露；原始碼已完整實作、本地 check/test 全通過）

## 退回原因（驗收檔 docs/acceptance/SA-087.md；REQ-067-auto-mode-command.md）
QA 2026-12-16 與 2026-12-17 兩輪實測皆 FAIL，AC-067-01~05 全部 ❌：
- AC-067-01：未設定 autoMode 時 `auto-mode config` 與 `auto-mode defaults` 須輸出等價 JSON；實測兩者皆退回互動模式回 HTTP 400 Invalid model name。
- AC-067-02：自訂 allow 規則須出現在 config，reset -y 後 config 與 defaults 相等；reset -y 被 clap 拒絕 unexpected argument。
- AC-067-03：`defaults --label "bash"` 須僅輸出 bash 前綴規則；被 clap 拒絕。
- AC-067-04：`reset` 無 -y 非互動須拒絕並提示確認；實測未拒絕。
- AC-067-05：無 autoMode 區段時 `reset -y` 退出碼 0 且內容不變；被 clap 拒絕。
根因：部署二進位位於 release/v0.6.0 @ 78bf1e5c，未包含 main 的 auto-mode 變更；原始碼已完整實作，屬實作／部署對不上的缺陷，非需求待釐清。

## 修正
- 無原始碼缺陷：`ommd auto-mode` 子命令群（config / defaults [--label] / critique [--model] / reset [-y|--yes]）與 config crate AutoModeSettings、`section!("autoMode")` 已完整於 main，swe 層無可修之程式碼。
- 驗證：`cargo check --workspace --tests` 0 error；`cargo test --workspace --no-fail-fast` 全通過（先前單一目標失敗為暫時性，重跑綠）。
- 本輪僅補 redo 筆記（docs/notes/swe/SA-087.md：結果／根因／教訓）並 commit，開 task PR 供 platform 合併後部署含 auto-mode 的 CI 執行檔，再由 qa 對新部署二進位重驗 AC-067-01~05。

**純文件：** 是

**已合入：** PR #244 94430b001a1b259822bd71fc974d484480c480db（pr_merge.py）
