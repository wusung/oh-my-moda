**Task ID:** D-172
**PR:** #761 https://github.com/wusung/oh-my-moda/pull/761
**分支：** D-172-swe-20262374
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-172-swe-20262374
**Head：** 7384d29ff02ff89f70a8290cfd213d6c868b0705
**標題：** D-172: 唯讀的 Bash 命令免詢問
**開立：** task_pr.py 2026-12-24 15:49:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要
確定只讀取工作目錄內檔案的 Bash 命令直接執行，不詢問（REQ-304 A 階段，不含 `git`）。權限規則與 hook 優先；看不懂的語法、選項或路徑一律照原流程詢問。這項判定不是安全邊界，說明見 `docs/usage.md`。

## 修正輪 4（上次審查 7a505cedc 退回）
- `ps -auxe`、`ps -e -x`、`ps -eg` 等寫法會讓 `ps` 改用 BSD 語法解析，不經詢問列出其他行程的環境變數。改為只放行 REQ-304（76482fa96）列舉的四種寫法，其餘一律詢問：`readonly/ps.rs`。
- 設有 `PS_FORMAT`、`PS_PERSONALITY`、`CMD_ENV`、`UNIX95`、`I_WANT_A_BROKEN_PS` 任何一個時一律詢問；實作原本就有，這次補測試。
- 更正兩處次要項目：`tests/readonly.rs` 註解的檔名、`alone()` 的空格。

## 測試
- 修正前 21 種會洩漏的寫法免詢問，修正後都詢問（AC-304-22）。
- 以真正的 `ps` 核對放行的寫法（AC-304-23）：在 `bwrap` 的 PID 命名空間內、有控制終端機，對照組看得到標記，放行的寫法都看不到。
- `-p` 端到端：`ps -auxe` 沒有執行，`ps -ef` 執行。
- `oh-my-moda-config` 全部測試、CLI 的 D-148、D-172、D-196、D-219、D-223 測試通過；`cargo check --workspace --tests` 與 `module_lint` 通過。完整測試以 CI 為準。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #761 fdaff460c6c8feb449d63ebf459bcb35a22b8294（pr_merge.py）
