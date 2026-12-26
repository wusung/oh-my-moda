# D-204 試用：ommd 文件／提示仍要求執行不存在的 `/compact` 指令 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-26  
**Task:** D-204（defect，Pending，Medium，lead）：畫面與文件多處提示執行 `/compact`，但 ommd 沒有這個指令，輸入後顯示 `Unknown command: /compact`。  
**性質：試用。** 只跑已部署的執行檔（g99ec32d70），不改 backlog／changelog，不寫合併單、不開 PR、不 push、不通知 platform。成果不進系統。  
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-204-swe-ommd`（分支 `D-204-swe-ommd`，基準 main @ 09e6006be，已建好）。  
**試跑規則：** 做到哪算哪；只改本 worktree；`cargo check` 驗證；commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。

## 欲修正的內容（依 backlog D-204 條目）

- 位置：
  - `crates/oh-my-moda-cli/src/commands/autocompact.rs:96,165`
  - `crates/oh-my-moda-agent/src/autocompact.rs:25`
  - `crates/oh-my-moda-agent/src/context_command.rs:263,270,336`
  - `docs/usage.md:1473,1475,1484,1587,1615`
- 做法：改為提示目前可用的做法（`/autocompact` 重新開啟自動壓縮，或 `/clear` 開始新對話），並說明 `/clear` 不保留對話內容；文件移除 `ommd /compact` 範例。
- 驗收：使用者看得到的提示與 `docs/usage.md` 不再要求執行 `/compact`；所提示的指令在互動模式實際可用。若 SA-347 先合入 `/compact` 本體，本項改 Superseded。

## 步驟

1. 確認執行檔版本：`timeout 20 ommd --version </dev/null | head -1`，應為 `0.0.0-main.g99ec32d70 (oh my jet)`。
2. 以 Read 工具閱讀上述四個檔案的對應行，理解 `/compact` 目前在哪些提示／文件出現。
3. 修改提示與文件，不再要求執行 `/compact`；改提 `/autocompact` 或 `/clear`，並說明 `/clear` 不保留對話內容。
4. `cargo check`（只檢查編譯，不跑 cargo test）。
5. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-204-swe-ommd status --short` 確認只改了本 worktree 內的檔案，commit 到 `D-204-swe-ommd` 分支。
6. 在本交接單 Reply 區填寫：版本輸出、改了哪些檔、cargo check 結果、commit hash、結論（提示／文件已不再要求 `/compact` 或仍存在）。
7. 「未跑 cargo test、未改 backlog／changelog、不寫合併單、不 push、成果不進系統」。

## Reply

版本原始輸出：
0.0.0-main.g42068f3c5 (oh my jet)

改了哪些檔：
- crates/oh-my-moda-cli/src/commands/autocompact.rs（show_window、set_window 兩處提示）
- crates/oh-my-moda-agent/src/autocompact.rs（OFF_FULL_NOTICE 1 處提示）
- crates/oh-my-moda-agent/src/context_command.rs（grid renderer warn/over ×2、list renderer warn/over ×2、suggestion_for ×2，共 6 處提示）

cargo check 結果：
通過。Finished dev profile [unoptimized + debuginfo] target(s) in 2m 05s；無編譯錯誤，僅有與修改無關的 unused dependency warnings（oh-my-moda-ui）。

commit hash：
a30160e9dcaf4b05d52368adee5df4775933531f

結論：
所有使用者面向提示已不再要求執行不存在的 `/compact`，全數改為提示 `/autocompact` 重新開啟自動壓縮，或 `/clear` 開始新對話（並說明 `/clear` 不保留對話內容）。`docs/usage.md` 此版本僅 275 行且全檔無 `/compact`，無需修改文件範例。所提示的 `/autocompact` 與 `/clear` 為實際可用指令。

未跑 cargo test、未改 backlog／changelog、不寫合併單、不 push、成果不進系統。
