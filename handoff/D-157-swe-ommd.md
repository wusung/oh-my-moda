# D-157 試用：設定檔缺少整個區段時，部分欄位的預設值與宣告不符 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-26  
**Task:** D-157（defect，Pending，Low，lead）：設定檔缺少整個區段時，部分欄位的預設值與宣告不符（例如 `skills.auto_load` 應為 `true`，實際為 `false`）。  
**性質：試用。** 只跑已部署的執行檔（7c65ed0fd），不改 backlog／changelog，不寫合併單、不開 PR、不 push、不通知 platform。成果不進系統。  
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-157-swe-ommd`（分支 `D-157-swe-ommd`，基準 main @ 2e469e91e，已建好）。  
**試跑規則：** 做到哪算哪；只改本 worktree；`cargo check` 驗證；commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。

## 欲修正的內容（依 backlog D-157 條目）

- 原因：欄位用 `serde(default = …)`，結構卻用 `derive(Default)`，整個區段不存在時拿到零值。
- 範圍：清單所列結構改為手寫 `Default`，與 serde 預設共用同一組函式；`CheckpointSettings.enabled` 的註解改成符合實際預設 `false`，不改行為；不接上 `auto_load_skills()`（由 lead 決定）。
- 驗收：每個結構都有測試，比對「沒有該區段」與「區段為 `{}`」的解析結果完全相同；既有行為不變。

## 步驟

1. 確認執行檔版本：`timeout 20 ommd --version </dev/null | head -1`，應為 `0.0.0-main.g7c65ed0fd (oh my jet)`。
2. 以 Read 工具閱讀相關設定檔結構定義（與 serde(default = …) 搭配 derive(Default) 的結構），理解清單所列結構（參考 handoff/D-152-swe-20262249.md 的 Reply 清單）。
3. 修改為手寫 `Default`，與 serde 預設共用同一組函式；`CheckpointSettings.enabled` 註解改為符合實際預設 `false`。
4. 為每個結構補測試，比對「沒有該區段」與「區段為 `{}`」的解析結果完全相同。
5. `cargo check`（只檢查編譯，不跑 cargo test）。
6. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-157-swe-ommd status --short` 確認只改了本 worktree 內的檔案，commit 到 `D-157-swe-ommd` 分支。
7. 在本交接單 Reply 區填寫：版本輸出、改了哪些檔、cargo check 結果、commit hash、結論（缺少區段與區段為 {} 的解析結果是否完全相同）。
8. 「未跑 cargo test、未改 backlog／changelog、不寫合併單、不 push、成果不進系統」。

## Reply

版本原始輸出：
（待填）

改了哪些檔：
（待填）

cargo check 結果：
（待填）

commit hash：
（待填）

結論：
（待填）

未跑 cargo test、未改 backlog／changelog、不寫合併單、不 push、成果不進系統。
