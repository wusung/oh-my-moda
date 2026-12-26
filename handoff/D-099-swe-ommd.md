# D-099 試用：`ommd auto-mode defaults --label` 用子字串比對，CC 用前綴比對 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-26  
**Task:** D-099（defect，Pending，Low，lead）：`ommd auto-mode defaults --label` 用子字串比對，CC 用前綴比對：`crates/oh-my-moda-cli/src/commands/auto_mode/mod.rs:34-38` `filter_by_label` 只要規則字串「包含」該字串就保留。實測 v0.9.0-rc.2：`--label git` 會命中「唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）」與「禁止遞迴強制刪除（rm -rf），以及推送或改寫遠端 git 歷史」，兩條都不是以 git 開頭。  
**性質：試用。** 只跑已部署的執行檔（cef2049df），不改 backlog／changelog，不寫合併單、不開 PR、不 push、不通知 platform。成果不進系統。  
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-099-swe-ommd`（分支 `D-099-swe-ommd`，基準 main @ 2b9f1f85f，已建好）。  
**試跑規則：** 做到哪算哪；只改本 worktree；`cargo check` 驗證；commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。

## 欲修正的內容（依 backlog D-099 條目）

- 位置：`crates/oh-my-moda-cli/src/commands/auto_mode/mod.rs:34-38` `filter_by_label`
- 做法：改為不分大小寫的前綴比對，比對前去掉規則字串中所有的 markdown `**`（`organization**`、`organization: none` 也命中，不只開頭）；前綴可以跨過冒號；輸出保留四個類別鍵，沒命中的類別為 `[]`，命中的規則字串原樣輸出（不去 `**`）。
- 補測試：
  - `git` 不命中「唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）」
  - `organization` 與 `organization: none` 命中 `**Organization**: None configured`
  - 跨冒號的前綴可命中
- 驗收：依 REQ-067 AC-067-03；`git` 不命中非以 git 開頭的規則；`organization` 命中；跨冒號前綴可命中；沒命中類別為 `[]`。

## 步驟

1. 確認執行檔版本：`timeout 20 ommd --version </dev/null | head -1`，應為 `0.0.0-main.gcef2049df (oh my jet)`。
2. 以 Read 工具閱讀 `crates/oh-my-moda-cli/src/commands/auto_mode/mod.rs:34-38` `filter_by_label`，理解目前子字串比對邏輯。
3. 修改為不分大小寫的前綴比對，比對前去掉規則字串中所有的 markdown `**`，前綴可跨過冒號，輸出保留四個類別鍵，沒命中為 `[]`，命中規則字串原樣輸出。
4. 補測試（上述三個測試案例）。
5. `cargo check`（只檢查編譯，不跑 cargo test）。
6. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-099-swe-ommd status --short` 確認只改了本 worktree 內的檔案，commit 到 `D-099-swe-ommd` 分支。
7. 在本交接單 Reply 區填寫：版本輸出、改了哪些檔、cargo check 結果、commit hash、結論（`--label git` 是否不再命中非以 git 開頭的規則，`organization` 是否命中，跨冒號前綴是否可命中）。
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
