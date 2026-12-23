**Task ID:** SA-093
**PR:** #716 https://github.com/wusung/oh-my-moda/pull/716
**分支：** SA-093-swe-20262300
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20262300
**Head：** 6f3dd7cae7e14df314d53beae50e4056328d9e02
**標題：** SA-093: sandbox 以 bubblewrap 隔離檔案存取
**開立：** task_pr.py 2026-12-23 16:43:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
啟用 `sandbox.enabled` 時，模型執行的 Bash 命令（含子代理、背景工作階段）改在 bubblewrap 內執行，檔案存取由作業系統限制，取代原本只比對命令文字的寫入檢查。**只能在出版 hold 期間合入。**

**行為**
- 可寫：工作目錄、附加目錄、`allowWrite`、每使用者暫存目錄（`$TMPDIR`）。其餘唯讀，包括 `/tmp`。
- `denyWrite`、`denyRead` 優先；設定檔、`.git/hooks`、資料夾信任清單等一律不可寫，避免命令自行解除沙箱。
- 啟動時實際試跑 `bwrap`。不可用時警告後照常執行；`failIfUnavailable: true` 時拒絕。試跑成功後才失敗的命令只回報錯誤，不會改在沙箱外重跑。
- `excludedCommands`：複合命令的每一段都列入才離開沙箱。

**仍未隔離**
- 網路只檢查命令文字；能連到 `docker.sock` 等 Unix socket 的命令仍可繞過檔案限制（SA-336）。
- 沙箱內仍讀得到 `~/.ssh`、`~/.aws` 與 ommd 憑證檔，除非設定 `denyRead`（SA-340）。

**測試**
- `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast`：3427 passed、0 failed、7 ignored；`MODULE-LINT OK 823`。之後只再改了 `docs/usage.md` 一行。
- 新增 `tests/sa093_sandbox_fs.rs`：修正前 18 個中 14 個失敗，修正後在本機以真實 bwrap 全過。
- CI 若沒有可用的 `bwrap`，需要它的測試會印 `SKIPPED（未驗證）` 後結束，但仍計為通過，不代表隔離已驗證。

**已知未達標**
- NFR-073-01（延遲增加不超過 20%）：`true` 的中位數由 6.8 ms 增為 68.8 ms，`git --version` 由 6.7 ms 增為 39.4 ms（debug 建置、機器負載約 20）。`bwrap` 本身的啟動時間就已超過，依交接單照實記錄，不為此刪減隔離。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
