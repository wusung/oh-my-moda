**Task ID:** SA-321
**PR:** #698 https://github.com/wusung/oh-my-moda/pull/698
**分支：** SA-321-swe-20262307
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-321-swe-20262307
**Head：** 9446a85128cde5fb491d7a4057c91bab0b02296d
**標題：** SA-321: 檔案路徑權限規則解析符號連結
**開立：** task_pr.py 2026-12-23 15:01:43（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
修正前，模型可以經由符號連結讀寫被 `deny` 的檔案（例：`lnk.txt → secret.txt`）。修正後，權限規則同時比對要求的路徑與連結指向的實際檔案（REQ-298 階段 B，FR-298-07）。

本次重推：併入 main 並解決與 #696（D-135）的衝突、補上兩項審查意見。

## 行為變更
- **deny、ask**：任一路徑符合就生效。`//`、`~/`、單一斜線開頭的規則若經過連結目錄，也套用到實際位置；相對規則只擋連結路徑。
- **allow**：兩個路徑都要有規則涵蓋，可以是不同規則。要求的路徑看似一般檔案、實際指向 `.git/config` 等受保護路徑時，任何 allow 都不放行。
- **連結迴圈或無法解析的路徑**：一律拒絕，包括 bypassPermissions；會話繼續。
- **Grep、Glob**：開檔前略過經連結到達的被擋檔案。沒有 deny `Read(路徑)` 規則時不解析，輸出不變。
- **PreToolUse hook**：執行後再驗一次 deny，避免 hook 把檔案換成連結。

## 本次重推的審查重點
- `path_rules.rs` 的 `newly_allows_protected()`、`leads_to_protected()`：改用 D-135 的清單，`.claude/worktrees/<名稱>/` 的豁免對要求的路徑與實際路徑都適用。只有 allow 會呼叫，deny、ask 不受影響。
- `path_rules/parse.rs` 的 `parsed()`：跨判定保留規則文字的解析結果，不含檔案系統狀態。
- `path_rules/links.rs`：連結的解析結果只在同一次判定或同一次搜尋內共用。

## 效能（NFR-298-03）
release 版、ext4、102 條規則、固定單一核心、3 輪各 500 次的中位數；量測時機器負載約 24～30：

| 情境 | 改善前（未固定核心） | 改善後 |
|---|---|---|
| 相對規則，或 34 條 `//` 規則 | 0.38～0.62 ms（tmpfs） | 0.11～0.32 ms |
| 68 條規則都經過連結目錄 | 1.6～2.6 ms（tmpfs） | 0.43～1.07 ms |

最極端的情境有一輪是 1.07 ms，其他兩輪是 0.54 與 0.74 ms。CI 沒有新增時間斷言。

## 測試
- `cargo check --workspace --tests` 通過。
- 完整測試（207 個測試執行檔）：3198 通過、0 失敗、6 ignored。之後只在測試的啟動函式加上 `OMMD_TRUST_WORKSPACE=1`（配合 D-114），重跑受影響的 4 個測試檔，32 項全部通過。
- 新增：連結指向 `.git`、`.claude` 時各模式的詢問與拒絕（含互動模式）、worktree 豁免、受保護路徑上的 deny 與 ask。

## 限制
- 不處理硬連結，也不處理判定後才被其他程式改動的連結。
- `//`、`~/` 規則寫的連結目錄大小寫與實際不同時，不擋直接以實際位置存取。
- 以上都已寫入 `docs/usage.md`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #698 1739d7bcad3c3cabd277bc696399acd058ad7f2f（pr_merge.py）
