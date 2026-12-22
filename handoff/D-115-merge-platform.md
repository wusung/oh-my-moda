**Task ID:** D-115
**PR:** #601 https://github.com/wusung/oh-my-moda/pull/601
**分支：** D-115-swe-20262207
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-115-swe-20262207
**Head：** cdf66d67d27139c7881a99c9c64a91db50df97b0
**標題：** D-115: 帶金鑰的模型請求不跟隨跨主機重新導向
**開立：** task_pr.py 2026-12-22 20:12:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：D-115
分支：D-115-swe-20262207
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-115-swe-20262207.md
Commit：cdf66d67d D-115: 帶金鑰的模型請求不跟隨跨主機重新導向

模型 endpoint 回 3xx 到其他主機時，`x-api-key` 與 307／308 的完整請求本文會送到新主機。本 PR 新增 `tls/redirect.rs` 的 `model_client*`，套用到 anthropic、moda、模型清單與 `--file` 下載（REQ-292 FR-292-10、AC-292-18）。

**AC 對應**
| AC | 結果 | 證據 |
|---|---|---|
| 1 | 第二個 stub 收到 0 個請求、報錯、結束碼非零、POST 只送 1 次 | CLI `print_refuses_cross_host_redirect_without_retry`；model crate 另測同埠不同主機（127.0.0.2） |
| 2 | 同主機同埠不同路徑照常跟隨，保留金鑰與本文 | `print_follows_same_host_redirect`、`same_host_and_port_redirect_is_followed` |
| 3 | endpoint 由環境變數或使用者層 `~/.ommd/settings.json` 指定，結果相同 | 上述兩個 CLI 測試各跑兩種來源 |
| 4 | anthropic、moda、模型清單（`list_models` 與上限查詢）都有跨主機測試 | `crates/oh-my-moda-model/tests/d115_redirect_key_guard.rs` |
| 5 | 降級拒絕、80→443 允許、主機大小寫、明寫預設埠；另含逐跳比較、跳數上限、訊息不含帳密與查詢字串 | `src/tls/redirect/tests.rs` |
| 6 | 不帶金鑰的 client 照常跨主機跟隨 | `default_client_still_follows_cross_host_redirect`；`tls::client*` 未改 |

**修正前（AC 1 測試失敗，假金鑰）**
```
第二個 stub 不得收到請求：[… "POST /steal?token=query-secret-d115 HTTP/1.1\r\nx-api-key: fake-key-d115\r\n … content-length: 11332 …
test result: FAILED. 1 passed; 2 failed   （CLI）
test result: FAILED. 1 passed; 3 failed   （model）
```

**修正後**
- `cargo check --workspace --tests`：exit 0。
- `cargo test`（拆成兩份並行，合起來等於 `--workspace`，皆加 `--no-fail-fast`）：
  - `--workspace --exclude oh-my-moda-cli`：exit 0，1171 passed、0 failed。
  - `-p oh-my-moda-cli`：exit 101，859 passed、**1 failed**、1 ignored。失敗的是 `d018_per_key_echo_visible_before_enter`（`prompt never appeared; output: ""`）。
- d018 失敗的查證：單獨重跑 29 輪，28 輪全過、1 輪失敗（同症狀）。`handoff/SA-100-backport-v0.8.0-rel-swe-20262199.md` 等單已在無關分支記錄同一症狀，並懷疑測試在多執行緒行程 `fork()` 後配置記憶體而死結。判定為既有的間歇失敗；根因未證實，我沒有在 main 上重跑對照，本單未修。
- `module_lint.py`：`MODULE-LINT OK 522`。clippy 未在本機跑，由 CI 判定。

**行為變更**
- 帶模型金鑰的請求只跟隨同主機、同埠、未降級的重新導向（另允許同主機 http:80 → https:443），每一跳都與原始請求比較，上限 10 跳。
- 訊息例：`model endpoint http://127.0.0.1:4000 redirected to http://127.0.0.1:4001; not followed, because the API key and request body would be sent there`。

**已知限制**：同主機 http:80 → https:443 會跟隨，但 reqwest 因埠不同會移除 `Authorization`。只帶 Bearer 的路徑（moda、`--file`）轉址後會認證失敗；不會外洩，把 endpoint 直接設成 https 即可。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
