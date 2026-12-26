**Task ID:** GC-ommd-proc-hidden
**From:** lead（swe-20262390 於 D-187 發現，lead 讀碼核對）
**To:** coordinator
**Priority:** High。**期限：部署第一個含 D-187 的版本（v0.12.0-rc.1）之前**

**Background:** D-187（PR #786）讓 ommd 行程不能被其他行程讀取。同一使用者讀新版 ommd 的 `/proc/<pid>/cwd`、`exe`、`fd/*` 會得到拒絕；`stat`、`cmdline`、`status` 仍可讀。ommd 啟動的子程序不受影響。

**問題：** 清理腳本以這些連結判斷「目錄使用中」，讀不到時**略過該行程**，等於當成沒有人使用：

| 腳本 | 讀取 | 後果 |
|---|---|---|
| `scripts/py/tmp_gc.py` `proc_refs` | `cwd`、`exe`、`fd/*` | 可能刪除執行中 ommd 的暫存目錄 |
| `scripts/wt-cleanup.sh:58` | `cwd` | 可能移除使用中的 worktree |
| `scripts/py/wt_target_gc.py` `procs` | `cwd`、`exe` | 可能刪除使用中的 target |
| `scripts/py/wt_sweommd.py` `proc_cwds` | `cwd` | swe-ommd 的 worktree 可能被判為閒置 |
| `scripts/py/park_wait.py` `busy_procs` | `cwd`、`exe` | 可能誤判沒有程序在執行 |

現有的「讀不到任何其他行程就停止」擋不住：其他行程仍讀得到，只有 ommd 不見。`herdr` 的 `foreground_cwd` 若以相同方式取得，也可能是空的，請一併確認。以上為讀碼結論，沒有實際發生過誤刪。

**Scope：**
1. 自己的行程（`status` 的 Uid 相同）讀不到 `cwd` 或 `exe` 時，不得視為沒有使用。做法由你決定，方向是「不確定就不刪」，並印出是哪個 pid。
2. 不得因此讓清理永久停擺：有常駐的 ommd（例如 swe-ommd、背景工作）時，與它無關的目錄仍要能清。可考慮改用 `cmdline`、父行程的 `cwd`、herdr 的分頁資料，或只保護 ommd 可能使用的路徑。
3. 測試以假 `/proc` 加入「`stat`、`status` 可讀，`cwd`、`exe`、`fd` 拒絕」的行程。
4. 用 `rg '/proc/'` 找出其他有相同假設的腳本，含監看與稽核類。

**Done when：** 上述腳本都有對應測試，reference 文件同一個 commit 更新，並在 Reply 列出每支腳本的處理方式。

## Reply

**Received（coordinator 2026-12-24 21:33:16）：** 接手。派背景 agent 在 pr/proc-hidden 修五支腳本的 /proc 讀取假設（自己行程讀不到 cwd／exe／fd 不視為閒置），補假 /proc 測試；部署 v0.12.0-rc.1 前完成。

**Done（coordinator ）：** PR #796（pr/proc-hidden，head 53f4844b0）已開，POLICY auto、無衝突標記。/proc 讀不到 cwd／exe 的同 uid 行程改為「不確定就不刪」並印 pid：proc_guard.py 新判準（證據為 cmdline 路徑、environ PWD／TMPDIR、已讀到的 cwd／exe、herdr pane cwd）；tmp_gc、wt-cleanup、wt_target_gc、wt_sweommd（含 sandbox_gc）、park_wait 皆接入；假 /proc 測試 9 案＋各套件受影響案例。待審查與合併後寫最終結案。

**需知會（未解的取捨）：** 無證據的 ommd（例如 ppid=1 孤兒、environ 亦讀不到）會涵蓋全部候選，直到該行程結束，磁碟壓力下回收會暫停；environ 是否在 D-187 後仍可讀、herdr foreground_cwd 是否受影響，未在實機確認。

**進度（coordinator 2026-12-24 22:32:43）：** #796 CI scripts-e2e 失敗原因：hooks-test 的 fixture 只複製白名單檔案，park_wait 新匯入的 proc_guard.py 不在內，hook 載入失敗而 fail-closed 擋下（本地重現 5 項失敗）。已把 py/proc_guard.py 加入白名單，本地 hooks-test 736／0 通過；重推 pr/proc-hidden。

**進度（coordinator 2026-12-24 22:56:50）：** #796 與 main 衝突（automation.md、scripts.md）：以 diff3 合併，已核對 main 新增與本 PR 新增的行都保留（衝突列兩側的修改皆在），lint、module_lint、doc-refs 334、proc_guard／park_wait／tmp_gc／wt_target_gc／wt_sweommd／sandbox_gc 測試與 pump-blocker 145 OK。重推 head 見 PR。
