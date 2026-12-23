**Task ID:** SA-341
**PR:** #701 https://github.com/wusung/oh-my-moda/pull/701
**分支：** SA-341-swe-20262308
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-341-swe-20262308
**Head：** 048ce70881b635a481709d0241a606569a67c7ba
**標題：** SA-341: HTTP hook 執行功能
**開立：** task_pr.py 2026-12-23 13:20:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-341 兩張 PR 中的**第 2 張**：實作 `type: "http"` 的 hook（REQ-305 FR-305-01～15）。第 1 張是 #692（載入警告）。

- **Task ID：** SA-341
- **分支：** SA-341-swe-20262308
- **Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-341-swe-20262308
- **交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-341-swe-20262308.md（Reply 有 H1～H9 對應與偏離說明）

## Commits
```
048ce7088 SA-341: 併入 main（D-116），解 hook.rs import 衝突；usage.md 補 MODA_API_KEY
d51aaf900 Merge branch 'main' into SA-341-swe-20262308
a7ece04c0 Merge branch 'main' into SA-341-swe-20262308
9ec339f2d SA-341: HTTP hook 執行功能（FR-305-01～15）與 Stop mcp_tool 整合測試
```

## 改動
- `oh-my-moda-hooks/src/http.rs`、`http/`：新模組。順序固定為設定檢查 → `allowedHttpHookUrls` → 位址檢查 → 連線，前一步沒通過就沒有網路動作。以 hyper 自行建立連線，因為檢查與連線必須用同一個位址，且 `http://` 經 proxy 也要用 CONNECT。
- `hook.rs`、`interrupt.rs`、`hook/failure.rs`、`hook/timeout.rs`：只加分派、HTTP 去重與訊息中的網址。command hook 行為不變，保留 D-116 的金鑰變數移除。
- `oh-my-moda-config`：`settings/http_hook.rs` 放 handler 欄位與兩個白名單鍵；`http` 移出「不支援」警告。
- `oh-my-moda-model/src/tls.rs`：提供共用的 `client_config()`，憑證政策不變。
- `docs/usage.md`、`ommd hooks`：HTTP hook 說明。
- 直接相依 hyper、hyper-util、http-body-util、tokio-rustls、url，原本就由 reqwest 等套件帶入。

## 驗收條件
- AC-305-01～10 與 AC-305-11 的 Stop 一例：`oh-my-moda-cli/tests/sa341_http_hook.rs`（12 個）與 `http/` 各模組的單元測試。
- 修正前整合測試 1 通過、11 失敗；修正後全部通過。

## 測試結果（併入含 D-116 的 main 後）
- `cargo check --workspace --tests`、module lint 通過。
- hooks 91、agent 765 全過；cli 1391 通過、2 失敗。失敗的是已知偶發的 `sa201_paste_collapse`：該測試用非執行緒安全的 `ptsname()`，並行時兩個測試會打開同一個 pty。單執行緒跑 8 次全過，本 PR 沒有改該檔。

## 已知限制
- PreToolUse 頂層 `decision: "block"`、以 `allow` 略過詢問、`updatedInput` 不支援，與 command hook 相同（FR-305-04）。usage.md 已註明。
- 30 秒心跳與 Ctrl+C 中止在 HTTP hook 沒有專屬測試。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #701 9b3907e6c868c4f82663787a72f5f87ee0b89727（pr_merge.py）
