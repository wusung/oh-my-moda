**Task ID:** D-415
**PR:** #1244 https://github.com/wusung/oh-my-moda/pull/1244
**分支：** D-415-swe-20263104
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-415-swe-20263104
**Head：** 4e28521ed02ab813c23a1ee57af1864850dffcfd
**標題：** D-415: availableModels 限制代理檔與環境變數路徑
**開立：** task_pr.py 2027-01-02 16:39:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

D-415 補上 `availableModels` 允許清單的送出前把關（D-411 僅查 `deniedModels`），擴充 `oh-my-moda-model/src/model_gate.rs` 與 `oh-my-moda-agent/src/model_access.rs`：邏輯模型名不在 `availableModels` 清單內時，請求不送出；封鎖優先於允許；未設 `availableModels` 時不限制，既有行為零變更。

涵蓋路徑：`OMMD_MODEL` 與模型別名環境變數、`--model`、設定檔 `model.name`、`--continue`、子代理（取不到模型清單時）、auto-mode critique、自訂供應商（需 `<供應商>/<模型>` 完整名稱）。

## 驗收

- `cli/tests/it/d415_model_allowlist.rs`（`d415_` 前綴、依字母序登記 `tests/it/main.rs`），每條路徑「清單外 0 請求」與「只差一個條件的清單內有請求」對照；隔離 HOME、本機 stub、假金鑰；不寫真實 `/etc`。
- 本機：8 條 `d415_` 全過、`d411_model_gate` 13 條全過（無回歸）；`module_lint.py` OK。
- GitHub Runner：`quick_test test oh-my-moda-cli d415_` → `8 passed; 0 failed`（run 53272746728）；`quick_test test oh-my-moda-config --lib` → `1374 passed; 0 failed`（run 53273001787）。
- `docs/usage.md`：補上 `availableModels` 允許清單封鎖說明（管控與計價區塊）。

不合併、不移除 worktree、不直接執行 gh、不 prompt platform。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
