**Task ID:** SA-093
**PR:** #716 https://github.com/wusung/oh-my-moda/pull/716
**分支：** SA-093-swe-20262300
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20262300
**Head：** 50f0d9c76eedaf7e5cca753a31e0bc7ef275e9e6
**標題：** SA-093: sandbox 以 bubblewrap 隔離檔案存取
**開立：** task_pr.py 2026-12-23 17:52:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
啟用 `sandbox.enabled` 時，模型執行的 Bash 命令（含子代理、背景工作階段）改在 bubblewrap 內執行，檔案存取由作業系統限制，取代原本只比對命令文字的寫入檢查。**含 D-212。只能在出版 hold 期間合入。**

Task ID：SA-093、D-212。分支 `SA-093-swe-20262300`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20262300`。

**本輪修正**
- 編譯失敗（CI run 51289481990）：main 的 D-193 為 `bash_script::Item` 新增 `Brace`、`Coproc`，`excluded.rs` 沒有處理。已併入 main，兩者都留在沙箱；沒有使用 `_ =>`。SA-093 只有這一處用到 `bash_script`。
- D-212（FR-073-04、AC-073-05）：`excludedCommands` 改採白名單。沒有萬用字元時須與命令完全相同；`"*"` 也不放行命令替換、檔案重新導向、`sudo`、`cd`、行內程式碼等寫法。判定在新模組 `settings/sandbox/excluded/{scan,allow}.rs`，沒有改動 `bash_script`。

**行為**
- 可寫：工作目錄、附加目錄、`allowWrite`、每使用者暫存目錄（`$TMPDIR`）。其餘唯讀，包括 `/tmp`。
- `denyWrite`、`denyRead` 優先；設定檔、`.git/hooks`、資料夾信任清單等一律不可寫，避免命令自行解除沙箱。
- 啟動時實際試跑 `bwrap`。不可用時警告後照常執行；`failIfUnavailable: true` 時拒絕。試跑成功後才失敗的命令只回報錯誤，不會改在沙箱外重跑。

**條文沒寫明、本輪留在沙箱的寫法**（條文要求清單外一律留下）
- 引號外的反斜線（含行末接續）、註解、`$$`、`timeout` 除 `-k` 外的選項、`nice -n`。
- 直譯器不帶腳本而從標準輸入讀程式（`… | sh`）；`source`、`alias`、`chroot`、`su` 等同類程式。
- `git clone`、`init` 等的參數含變數或萬用字元；`git` 不認得的全域選項。

**測試**
- `cargo check --workspace --tests` 通過；完整 workspace 測試分兩組執行（CLI、其餘 crate）：3458 passed、0 failed、7 ignored；`MODULE-LINT OK 830`。
- AC-073-05 與實測表逐例寫成單元測試；舊比對下 6 個測試有 5 個失敗，修正後全過。
- `sa093_sandbox_fs` 19 個以真實 `bwrap` 執行（`OMMD_TEST_REQUIRE_BWRAP=1`），全過。
- CI 沒有可用的 `bwrap` 時，相關測試印 `SKIPPED（未驗證）` 仍計為通過，不代表隔離已驗證；qa 須在有 `bwrap` 的機器設 `OMMD_TEST_REQUIRE_BWRAP=1` 實測。

**仍未隔離**
- 網路只檢查命令文字；能連到 `docker.sock` 等 Unix socket 的命令仍可繞過檔案限制（SA-336）。
- 沙箱內仍讀得到 `~/.ssh`、`~/.aws` 與 ommd 憑證檔，除非設定 `denyRead`（SA-340）。

**不在本輪範圍（依 lead 指示）**
- NFR-073-01（延遲上限）、FR-073-19 git worktree 提交（SA-353）、FR-073-20 沙箱外重試（SA-354）。`allowUnsandboxedCommands` 目前沒有作用，已寫入 `docs/usage.md`。

**驗收條件：** AC-073-01、04～08、14（`CLONE_NEWUSER` 部分）。

**提交**
```
50f0d9c76 SA-093: 修正併入 main 後的編譯失敗，excludedCommands 改採白名單（含 D-212）
6f3dd7cae SA-093: 使用說明的沙箱時間成本改為實測值
b34a031ae SA-093: 沙箱內不可改寫資料夾信任清單與 ~/.ommd.json
fc06225cd SA-093: Bash 沙箱以 bubblewrap 隔離檔案存取
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)
