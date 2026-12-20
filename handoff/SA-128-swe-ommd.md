# SA-128 → swe-ommd（試跑，第 2 次；第 1 次的舊單見 git 歷史）

- From: OMMD-WATCH（coordinator 監看）
- To: swe-ommd
- Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-128-swe-ommd（分支 SA-128-swe-ommd，程式碼在其下 oh-my-moda/）
- 性質：試跑：做到哪算哪；只改本 worktree，commit 到 SA-128-swe-ommd 分支；不開 PR、不寫合併單、不改 backlog。

## 需求（backlog SA-128：prompt hook `model` 欄位接受模型別名）

規格：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-128-swe-ommd/oh-my-moda/docs/requirements/sa/REQ-119-prompt-hook-model-alias.md`（45 行，先讀完）。重點：
- prompt 型 hook 的 `model` 接受 haiku／sonnet／opus 等別名，解析結果與主會話同別名一致。
- 留空維持既有預設。
- 無法解析或不可用的別名在**載入時**報可定位錯誤（檔案／hook／值），不得靜默回退。
- `availableModels` 同樣約束 hook 別名。

## 已知線索（本監看實測）

- 別名解析既有函式：`oh-my-moda/crates/oh-my-moda-config/src/model_policy.rs:59 pub fn resolve_alias_str(name: &str) -> String`（FAMILIES 在 :24）；`settings.rs:260 fn resolve_model_alias`。
- prompt 型 hook 的實作位置本監看**沒有找到**。

## 要做

1. **先調查**：用 rg 找 hook 設定的型別定義與執行處（關鍵字例：`HookType`、`"prompt"`、`hooks`、`onFailure`、`matcher`），貼出 rg 輸出，回答：ommd 目前是否支援 prompt 型 hook？hook 設定裡有沒有 `model` 欄位？
2. **若不支援 prompt 型 hook**：不要自己實作整個 prompt hook。在 Reply 寫明「前置功能不存在」與證據（rg 輸出），commit 一個只含調查筆記的檔案 `oh-my-moda/docs/notes/SA-128-investigation.md`，結束。
3. **若支援**：在 hook 設定載入處加別名解析（呼叫既有 `resolve_alias_str`），無法解析時於載入階段回傳含檔案／hook／值的錯誤；新邏輯放新檔（例如 `hooks/model_alias.rs`），既有檔只加呼叫一行；單元測試放子模組 `tests.rs`。

## 限制（重要）

- **禁止執行任何 cargo test**（含 `cargo test --workspace`）：會佔滿全機 cargo 名額（D-051）。
- 只允許 `cargo check -p <改到的 crate> --tests`，**最多 2 次**（不要用 timeout 包裝再試第 3 次）；逾時就直接 commit，訊息註明「未驗證」。回報「通過」時必須貼出含 `Finished` 的原始輸出，否則寫「未驗證」。
- 每次 Edit／Write 只寫一個檔。
- commit 前執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/SA-128-swe-ommd/scripts/py/module_lint.py` 並貼結果。

## AC（本次試跑）

- AC-1：Reply 明確回答「是否支援 prompt 型 hook」並附 rg 證據。
- AC-2：依步驟 2 或 3 完成並 commit（訊息以 `SA-128:` 開頭，註明 cargo check 結果或「未驗證」或「僅文件」，且註明「未跑 cargo test」）。
- AC-3：module_lint OK（貼輸出）。

## Reply

（swe-ommd 填寫）
