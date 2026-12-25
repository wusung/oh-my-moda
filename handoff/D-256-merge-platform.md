**Task ID:** D-256
**PR:** #785 https://github.com/wusung/oh-my-moda/pull/785
**分支：** D-256-swe-20262376
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-256-swe-20262376
**Head：** bfe6ec34af4c2d50e7c70c124bb8955665d90fb0
**標題：** D-256: 執行 rm 時攔截家目錄與系統目錄
**開立：** task_pr.py 2026-12-25 05:10:43（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
實作 REQ-328（目標 v0.12.0）：ommd 執行的命令以名稱執行 `rm` 時，先檢查展開後的實際路徑；目標是家目錄或系統目錄就整個不執行，其他情況原樣交給真正的 `rm`。

## 本次修正（交接單 `handoff/D-256-swe-20262400.md`）

- 退回原因：PR #785 與 main 衝突（`handoff/D-256-verify-fail.md`，分類：實作缺陷）。
- 做法：`git merge main`（未 rebase、未 force），衝突只在 `oh-my-moda/crates/oh-my-moda-agent/src/loop_/file_gate.rs` 的 `hard_denial`。
  - main 的改動：`hard_denial` 新增 `mode` 參數；無法解析的路徑只在不詢問的模式拒絕（SA-321、REQ-153 FR-153-32、REQ-304 FR-304-02）。
  - 本分支的改動：寫入 `rm` 的攔截（REQ-328 FR-328-14）。
  - 解法：兩者並存。`rm` 寫入拒絕在任何權限模式都生效；無法解析路徑的判定沿用 main。`fixed_denial` 拆出 `rm_denial` 共用。
- 未實作的退回項目：無。退回檔未列「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」的條件。
- 驗證：`cargo check --workspace --tests` 通過（exit 0）；`cargo test --workspace --no-fail-fast` 結果 4536 passed、0 failed、11 ignored（exit 0）。

## 做法（沿用）

- `ommd` 把自己的複本放在 `~/.ommd/rm-guard/<版本-雜湊>/rm`，命令的 `PATH` 最前面加上該目錄。`main()` 第一步發現自己是 `rm` 時只檢查引數，不載入設定、不連線、不寫檔。
- 以裝置與 inode 比對，不比對文字。家目錄由程式自己的路徑得出，命令改 `HOME` 沒有作用。
- 每個命令執行前核對該程式，被改動就重建；沙箱內唯讀，檔案工具拒絕寫入。無法建立時命令照常執行，並警告一次，`ommd doctor` 顯示原因。
- 建立命令集中到 `config/src/shell.rs`（介面沿用 D-225，只支援 `sh`）。

這項檢查用來避免誤刪，**不是安全邊界**。已知限制列在 `docs/usage.md`。

## 行為變更

命令的 `PATH` 最前面多一個目錄，`which rm` 結果不同，每個版本約占 26 MB。使用 Bazel 時可固定 `--action_env=PATH=…`。

## 測試安全規定如何落實

- 會執行 `rm` 的案例只能經由 `d256_support::isolated`：在 bwrap 內重新執行同一個測試，根目錄是唯讀的暫存檔案系統，看不到真實家目錄，斷網，`rm`、`rmdir` 換成只記錄引數的替身。
- 執行測試內容前先確認檔案系統不可寫、替身有效，任一不成立就中止，不會改在隔離外執行。`d256_isolation` 逐一拿掉 4 種保護，確認都會中止。這個入口在攔截程式之前單獨 commit（`d125e8eee`）。
- 例外：沙箱案例無法巢狀執行 bwrap，依 AC-328-12 由 ommd 的沙箱提供唯讀，替身放在真正的 `rm` 之前，目標只有暫存家目錄，執行前做同樣的確認。
- 沒有 bwrap 時略過並印出原因。判定函式另有單元測試與 24,000 組隨機測試，不執行 `rm`。

## 測試結果

- `cargo check --workspace --tests` 通過；`module_lint.py` 於前一輪通過。
- 本輪 `cargo test --workspace --no-fail-fast`：4536 passed、0 failed、11 ignored。
- 前一輪（高負載）曾見 4 項失敗：1 項為本 PR 測試競態（已修正，該檔重跑 5 次全過）；3 項為耗時上限或連線逾時，單獨重跑 3 次都通過，不在本 PR 改動範圍。
- **時間上限（NFR-328-01）尚未證實：** 負載約 40 時，單一目標的中位數增加 12.5 ms（上限 10 ms），最小值 4.3～6.9 ms；5,000 個目標增加 44～70 ms（上限 200 ms）。須在低負載的 rc 重量。
- 尚未驗證：macOS（AC-328-16）、`noexec` 檔案系統。技能內嵌命令與 Monitor 尚未實作，由其任務沿用共用函式。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**暫緩合併：** lead 技術排序（2026-12-24）：與 #786（D-187）在 `main.rs`、與 #783（D-145）在 `skills.rs`、`config/src/lib.rs` 衝突。先合那兩張，本張一次解完衝突再合，避免另外兩張各重審一次。解除條件（lead 2026-12-25 更新）：#786 已關閉（由 #804 取代），改為 #783、#804 都合入 main，由 lead 移除本行。
