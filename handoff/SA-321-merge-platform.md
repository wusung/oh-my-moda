**Task ID:** SA-321
**PR:** #698 https://github.com/wusung/oh-my-moda/pull/698
**分支：** SA-321-swe-20262307
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-321-swe-20262307
**Head：** 9de31fb0198ffbde43c301268f798c6ec75f2112
**標題：** SA-321: 檔案路徑權限規則解析符號連結
**開立：** task_pr.py 2026-12-23 12:30:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
修正前，模型可以經由符號連結讀寫被 `deny` 的檔案（例：`lnk.txt → secret.txt`）。修正後，權限規則同時比對要求的路徑與連結指向的實際檔案（REQ-298 階段 B，FR-298-07）。

## 行為變更
- **deny、ask**：任一路徑符合就生效。`//`、`~/`、單一斜線開頭的規則若經過連結目錄，也套用到實際位置；相對規則只擋連結路徑。
- **allow**：兩個路徑都要有規則涵蓋，可以是不同規則。要求的路徑看似一般檔案、實際指向 `.git/config` 等受保護路徑時，任何 allow 都不放行。
- **連結迴圈或無法解析的路徑**：一律拒絕，包括 bypassPermissions；會話繼續。
- **Grep、Glob**：開檔前略過經連結到達的被擋檔案。沒有 deny `Read(路徑)` 規則時不解析，輸出不變。
- **PreToolUse hook**：執行後再驗一次 deny，避免 hook 把檔案換成連結。

## 審查重點
- `path_rules.rs` 的 `allowing_rule()`、`covers()`：allow 的彙整與受保護路徑。
- `path_rules/links.rs`：解析、規則展開、搜尋時的目錄快取。
- `loop_/file_gate.rs`：`hard_denial()` 與 hook 後的重驗。

## 測試
- 新增 `sa321_symlink_rules.rs`（9 項，`-p` 端到端）：修正前全部失敗，修正後全部通過。
- `cargo check --workspace --tests` 通過。
- `cargo test --workspace --no-fail-fast`：2914 通過、2 失敗。失敗的兩項都在 `sa201_paste_collapse`（已知偶發），單獨重跑兩次都通過。

## 限制
- 不處理硬連結，也不處理判定後才被其他程式改動的連結；已寫入 `docs/usage.md`。
- 規則中連結目錄的大小寫與實際不同時，不會套用到實際位置。
- 單次判定 1 ms 的要求未以 release 版驗證；debug 版 102 條規則約 3.1 ms。
- D-135 也修改 `path_rules.rs` 並移走受保護路徑清單，後合入的一方需要解衝突。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
