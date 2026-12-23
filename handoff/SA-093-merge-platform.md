**Task ID:** SA-093
**PR:** #716 https://github.com/wusung/oh-my-moda/pull/716
**分支：** SA-093-swe-20262300
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20262300
**Head：** d6e36e74c5287200f0d07220f084864b51a87a14
**標題：** sandbox 以 bubblewrap 隔離檔案存取
**開立：** task_pr.py 2026-12-23 19:48:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
啟用 `sandbox.enabled` 時，模型執行的 Bash 命令（含子代理、背景工作階段）改在 bubblewrap 內執行，檔案存取由作業系統限制，取代原本只比對命令文字的寫入檢查。**含 D-212。只能在出版 hold 期間合入。**

Task ID：SA-093、D-212。分支 `SA-093-swe-20262300`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20262300`，交接單 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-093-swe-20262337.md`。

**本輪修正**
- `denyRead`、`denyWrite` 不能跨命令解除：途中每一層符號連結（含中間層）都檢查並還原，本次啟動期間曾經指向的位置持續受限。
- `allowWrite` 與附加目錄不能被命令擴大：載入設定時解析一次並固定，存放在行程內，主會話與子代理共用（新檔 `sandbox/session.rs`）。這些目錄位於可寫目錄內時，上層目錄不能被搬走。
- 管線右側的 shell 與直譯器一律留在沙箱，包含 `docker ps | sh /dev/stdin` 與 `| sh x.sh`。
- CI（run 51302595624）的 16 項失敗：測試只檢查 `bwrap`，產品另需要 `socat`。測試改用相同條件，缺少時印 `SKIPPED`，設 `OMMD_TEST_REQUIRE_BWRAP=1` 時失敗。產品的降級行為沒有改變。
- `d196_hook_safety` 斷言舊的文字拒絕訊息，改為確認寫入沒有發生，並另測網路限制。

**測試**
- 真實沙箱（合入條件），commit `d6e36e74c5287200f0d07220f084864b51a87a14`，本機有 `bwrap` 與 `socat`：
  - 指令：`OMMD_TEST_REQUIRE_BWRAP=1 cargo test -p oh-my-moda-cli --test sa093_sandbox_fs`
  - `test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.94s`
- 同一 commit 的完整 workspace 測試，分四組執行：3580 passed、0 failed、8 ignored。`MODULE-LINT OK 849`。
- 新增的 4 個真實沙箱測試在修正前全部失敗。
- 以沒有 `socat` 的 `PATH` 重現 CI：修正前 15 項失敗，第 16 項 `sa210_fixed_bar` 屬 D-173，未修改；修正後 17 項印 `SKIPPED`、沒有失敗。
- CI 安裝 `socat` 之前，CI 綠燈不代表驗過隔離。

**行為**
- 可寫：工作目錄、附加目錄、`allowWrite`、每使用者暫存目錄（`$TMPDIR`）。其餘唯讀，包括 `/tmp`。
- `denyWrite`、`denyRead` 優先；設定檔、`.git/hooks`、資料夾信任清單等一律不可寫。
- 啟動時不存在的 `allowWrite` 路徑，之後在工作目錄外建立也不會變成可寫，須重新啟動 ommd。
- 沙箱不可用時警告後照常執行；`failIfUnavailable: true` 時拒絕。

**已知缺口（未在本輪修正，讀碼所得、未實測）**
- 固定的範圍只在同一個行程內有效：命令留下的連結若未被清除，下次啟動或 resume 會依當時的連結重新解析。
- Write、Edit 等工具的附加目錄判斷仍會重新跟隨 `additionalDirectories` 的連結。
- `EnterWorktree` 只以路徑文字判斷是否位於 `.claude/worktrees/`，命令若在該處放置連結，可能把工作目錄切到別處。
- 兩個沙箱命令同時執行時，後啟動的可能把已被換掉的連結當成原狀還原；曾經受限的 `denyRead`、`denyWrite` 位置仍受限。

**仍未隔離**
- 網路只檢查命令文字；能連到 `docker.sock` 等 Unix socket 的命令仍可繞過檔案限制（SA-336）。
- 沙箱內仍讀得到 `~/.ssh`、`~/.aws` 與 ommd 憑證檔，除非設定 `denyRead`（SA-340）。

**不在本輪範圍**
- 反斜線、行末接續、`nice -n 10` 等便利寫法（SA-358），目前留在沙箱。
- NFR-073-01、git worktree 提交（SA-353）、沙箱外重試（SA-354）。

**驗收條件：** AC-073-01、04～08、14（`CLONE_NEWUSER` 部分）。AC-073-05 的補測寫法屬 SA-358。

**提交**
```
08276a19d SA-093: hook 改寫命令的沙箱測試改為確認寫入由作業系統擋下
3c275e165 SA-093: 命令換掉符號連結不能解除或擴大沙箱限制，管線接直譯器一律留在沙箱（含 D-212）
50f0d9c76 SA-093: 修正併入 main 後的編譯失敗，excludedCommands 改採白名單（含 D-212）
6f3dd7cae SA-093: 使用說明的沙箱時間成本改為實測值
b34a031ae SA-093: 沙箱內不可改寫資料夾信任清單與 ~/.ommd.json
fc06225cd SA-093: Bash 沙箱以 bubblewrap 隔離檔案存取
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #716 897d00e70593cfd2c89eb05b90ff20152e9f776f（pr_merge.py）
