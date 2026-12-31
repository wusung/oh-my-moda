**Task ID:** D-366
**PR:** #1127 https://github.com/wusung/oh-my-moda/pull/1127
**分支：** D-366-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-366-swe-20262775
**Head：** 330a323137a2640ac31da7e1b70cb4f4f12e7b92
**標題：** pluginRedirects 目標未安裝時不停用原外掛
**開立：** task_pr.py 2027-01-01 02:51:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-366
**分支:** D-366-swe-20262775

受管理設定的 `pluginRedirects` 指到尚未安裝的外掛時，不再停用原外掛。

- 以前只要執行任何 `ommd plugin` 命令，就會停用原外掛並改用一個不存在的目標，兩邊都無法載入。
- 現在目標要有安裝紀錄而且安裝目錄存在才套用；否則紀錄不變，stderr 印一行警告。
- 舊版已停用的外掛不自動啟用，警告會附上 `ommd plugin enable <名稱>`；啟用後不會再被停用。
- 使用說明的範例改為可安裝的目標。

改了四個既有單元測試：原本假設目標不必安裝，現在補上已安裝的目標，斷言不變。整合測試 `d263_plugin_placeholders` 的對照組有同樣的假設，一併補上已安裝的目標。

`state/tests.rs` 的單元測試屬於執行檔 crate，由本 PR 的 CI 執行。

## 測試

Commit `330a32313`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-cli `--lib`：318 項通過（run 53014291024）
- oh-my-moda-cli `d366_`：3 項通過（run 53015313557）
- oh-my-moda-cli `d263_`：29 項通過（run 53019400052）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
