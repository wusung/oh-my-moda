**Task ID:** D-235
**來源：** 驗收實測 D-235（qa 2026-12-26，`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-235.md`）；判定與根因見 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-235-bash-redirect-triage.md`
**失敗項目**：AC-189-22 FAIL：Write、Edit 經符號連結寫入 w2 被拒絕，但 bash 的 `echo x > <連結>` 寫入成功，`w2/new.txt` 被建立。

**原因（triage 程式碼讀取，視為資料）**：`crates/oh-my-moda-agent/src/tool/worktree_access.rs` `tool_main_path()` 對 bash 只取第一個絕對或 `~` 開頭的 token，沒有時改用整個命令字串。相對目標解析後落在 w1 內，判定為允許。絕對目標 RC=0 的原因尚未確認，需重現。

**修正要求：**
- Bash 寫入隔離改為解析命令中**所有**寫入目標：重定向（`>`、`>>`、`>|`、`2>`、`&>`、`<>`）、`tee`、`cp`、`mv`、`rm`、`touch`、`mkdir`、`git`／`cargo` 的路徑參數；每個目標經 `location::destination()` 解析後判定。
- 無法判定的寫入目標（變數展開、命令替換、解析失敗），在 linked worktree 內拒絕執行並說明原因（fail-closed）。
- 不改：Write、Edit 的既有判定；D-034、D-250 的行為。
- 先以 QA 原始命令重現，確認絕對路徑 RC=0 的實際原因，再修正。

**驗證（必做，貼實跑輸出）：**
1. 重現輸出：QA #22 原始命令的 RC 與 `w2/new.txt` 是否建立；以及 `echo x > 連結`、`echo x >連結`、`echo x 2>連結`、`tee 連結`、`cp x 連結`、`sh -c 'echo x > 連結'`、`T=連結; echo x > $T` 的結果。
2. 單元測試（`worktree_access/tests.rs`）：上列每種寫法，目標為 w2 內檔案（絕對、相對、符號連結、兩層連結）→ 拒絕；寫入 w1 內檔案 → 允許。
3. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過，貼 test result 行。
4. 交 qa 重跑 `tests/acceptance/D-235.sh`：#22 PASS，其餘不退步。

**分類：** 實作缺陷
