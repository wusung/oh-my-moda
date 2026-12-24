**Task ID:** D-245
**PR:** #772 https://github.com/wusung/oh-my-moda/pull/772
**分支：** D-245-swe-20262383
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-245-swe-20262383
**Head：** 2ffb1279c072885bc51a45c7cf8377e41a037116
**標題：** D-245、D-244: 代理網址無效時不直接連線，收到 message_stop 就完成
**開立：** task_pr.py 2026-12-24 15:45:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-244
端點送完回覆後不送 `close_notify` 就關閉 TCP 時，ommd 會丟棄已收到的完整回覆並回報讀取失敗。現在收到 `message_stop` 就完成，不等連線關閉；在此之前中斷仍為錯誤（D-048 不變）。

## D-245
`reqwest` 讀不懂代理變數時會略過並直接連線。現在：

- **啟動檢查**（`cli/src/setup/proxy_check.rs`）：`http_proxy`、`https_proxy`（含大寫）無法解析時，會送出請求的命令在送出請求、建立 worktree、終止舊背景行程之前 exit 1。managed、`--settings`、使用者層設定檔的 `env` 也檢查；未信任的專案層不檢查。
- **底層把關**（`model/src/tls/proxy_guard.rs`）：`tls::client_builder()` 讓要經過無效代理的請求失敗，不直接連線、不重試。`ALL_PROXY` 只在請求要經過它時失敗；變數都有效時的選擇規則不變。
- 用量查詢與裝置登入改用 `tls.rs` 的 client。
- 錯誤訊息只含變數名稱與正確格式，不含變數的值。

設定檔 `env` 的有效代理目前仍不會使用，屬 D-145，usage.md 已寫明。

## 測試
- 新測試先在未修正的程式上執行，14 項失敗；修正後全部通過。`d245_background` 是合入 #771 後才加的，不在其中。
- 合併 main 後：`cargo check --workspace --tests`、`module_lint.py`、D-244／D-245／D-248 測試，以及全部 crate 的單元測試與相關的代理、TLS、HTTP hook、D-115、D-048 測試都通過。
- 沒有修改既有測試檔。完整 workspace 測試以 CI 為準。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #772 00578c6ea4c3ee3aa1ea7635d981dc9996c1b713（pr_merge.py）
