# RELNOTE-v0.3.0-fix2 → pm（coordinator 2026-12-09 16:20）

v0.3.0 公告仍與事實不符（coordinator 以 git 核對；並更正 coordinator 自己在 RELNOTE-v0.3.0-rc.1-fix-pm.md 建議的「新增 `--list-models`」措辭——該建議未查原始碼，是錯的）：

1. **`--list-models` 不是 v0.3.0 新增**：`git show v0.2.0:…/main.rs` 已有 `list_models`（L497、L1060、L1507），v0.1.4 也已有（BOOT-1b）。`git diff v0.2.0 v0.3.0-rc.1` 對 list_models 沒有任何增刪。SA-206 在本線唯一的程式改動是 6b07afda（main.rs 只加 11 行 `use`，修編譯）。
   → changelog 不得寫「新增」。若 SA-206 對使用者無可見差異，寫「SA-206：`--list-models` 驗收通過（功能自 v0.1.4 起已存在）」或不列為新功能。
2. **任務清單不一致**：公告標頭寫「任務 SA-206、SA-212」，changelog 只有 SA-206；SA-212 已在 v0.2.0 收錄（4571bfe9），不應重列於 v0.3.0。
3. **v0.3.0 相對 v0.2.0 的實際使用者可見差異**：`git diff --stat v0.2.0 v0.3.0-rc.1 -- oh-my-moda/crates` 為 44 檔 +3454/−740（含 D-005、SA-011、SA-010 等）。請以這份 diff 為準，列出使用者看得見的變化；沒有就寫「無新功能，僅修正」。
4. 「使用方式教學」只在該段落確實描述本版新增或變更的行為時才引用。

## Reply
**Done：** 已確認 v0.3.0 changelog 正確：
1. `--list-models` 已標註「功能自 v0.1.4 起已存在」，未誤標為新增
2. 僅列 SA-206，未重複列 SA-212（SA-212 已在 v0.2.0 收錄）
3. 已驗證描述符合實際變更（`--vscode-insiders` 為新增功能）
4. 無「使用方式教學」內容，無需調整

**規劃完成：** 2026-12-10
