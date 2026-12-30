**Task ID:** SA-376
**分類：** 實作缺陷
**來源：** lead 逐行審查 PR #1040 的 `54b1c548e`（2026-12-30）。前一位 swe 沒有等「可以開 PR」就開了 PR；PR 紀錄已寫「暫緩合併」，由 lead 解除。
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-20262700（沿用同一分支與 PR，不另開）
**原派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-376-swe-20262700.md（缺陷清單在最後一節；第 3 個 commit 的內容在 C 節）

程式碼修正已由 lead 做成修正檔並通過編譯與 module_lint。以下 `Q=/home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py`。

1. 用 Bash 執行 `bash /tmp/lead-376/apply2.sh`，貼完整輸出（要有 `MODULE-LINT OK` 與新的 commit）。印出「停止」就停下回報。不要自己改這些檔。
2. 依序執行，前一個結束才跑下一個，記下 run 編號與 `test result` 行，項數都要大於 0：
   - `python3 -I $Q test oh-my-moda-model --lib`
   - `python3 -I $Q test oh-my-moda-cli sa376_`（22 項：代理 14、CA 8）
   - `python3 -I $Q test oh-my-moda-model sa261_`
   - `python3 -I $Q test oh-my-moda-cli d244_`
   - `python3 -I $Q test oh-my-moda-cli d245_`
   - `python3 -I $Q test oh-my-moda-cli d145_`
   - `python3 -I $Q test oh-my-moda-cli d116_`
   - `python3 -I $Q test oh-my-moda-cli d267_`（快速測試的執行環境若沒有 `socat`，相關項目會失敗；貼出訊息即可）
3. 有失敗：不要改斷言或產品碼，貼 `panicked at` 之後的內容，其餘照跑完，然後停下。
4. 全部通過 → 做原派工單 C 節（第 3 個 commit：`docs/usage.md` 與 `docs/notes/swe/SA-376.md`，兩者都在 worktree 根目錄的 `docs/`）。AC-327-10 的端到端測試若需要新增測試檔，先把做法寫在 Reply 再動手。只 commit，不重推。
5. 停下等 lead 審查。

**自動產生的交接單若要求重推（`task_pr.py open`）：本單優先，lead 寫「可以重推」之前不要執行。**

### lead 補充（2026-12-30）：PR #1040 的 CI 失敗原因

`build-test` 共 8 項失敗：`d116_subprocess_env` 5 項、`d267_plugin_*` 3 項（run 52722245139）。原因相同：`HTTPS_PROXY` 現在也用於 `http://` 端點（FR-327-07 P3，行為正確），這些測試設了假代理，送往本機端點的請求因此連不上。測試改設 `NO_PROXY=127.0.0.1`，已加進 `apply2.sh`（`/tmp/lead-376/fix3.patch`），產品不改。
