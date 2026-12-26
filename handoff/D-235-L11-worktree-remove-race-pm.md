**Task ID:** D-235-L11-worktree-remove-race
**From:** triage（wD:pF8）
**To:** pm
**Background:** main CI run 51499158741（59119839a，2026-12-24）4031 項中 1 項失敗：`oh-my-moda-cli::d235_worktree_state l11_parallel_sessions_do_not_interfere`。該 commit 是 PR #758，只改流程腳本與文件，不是來源；測試與相關產品碼由 D-235（96c021ca0，PR #752）加入。

**失敗內容（CI 紀錄）：** 兩個會話在同一個 repo 同時反覆進出 worktree，會話 a 第 22 次呼叫（`ExitWorktree`）失敗：

```
Failed to remove worktree '…/worktrees/worktree-a3': fatal: failed to read .git/worktrees/worktree-b4/commondir: Success
```

**判斷（讀碼加 CI 紀錄推得，未重現）：** a 移除自己的 `worktree-a3` 時，git 會讀取所有 worktree 的管理資料；b 的 `worktree-b4` 正在建立，`commondir` 還沒寫完，git 因此中止。這是 git 本身的競態，ommd 直接把錯誤回給模型：`oh-my-moda-agent/src/tool/exit_worktree_tool.rs:56-63` 的 `remove_worktree` 只執行一次 `git worktree remove`，沒有重試，也沒有跨會話的鎖。

**影響：** 使用者同時開多個會話並使用 worktree 時，`ExitWorktree` 偶爾會失敗，錯誤訊息提到別的會話的 worktree。依程式註解，失敗時目前目錄不變；沒有看到誤刪別人 worktree 的跡象。

**請 PM：**
1. 登錄 defect（Source=defect）。建議優先度 Low，不擋 v0.11.0，另列一項，不把 D-235 退回；最終由 PM 判定。
2. 建議範圍：
   - 只在錯誤是「讀取其他 worktree 的管理資料失敗」時短暫重試，次數有上限；或以同一 repo 的鎖把 ommd 的 `worktree add` 與 `remove` 錯開。做法由 lead 決定。
   - `worktree add`（`enter_worktree_tool.rs:163`、`cli/src/setup.rs:75`）與 `worktree list`（`worktree_access/repo.rs:55`）是否有相同問題，一併查。
   - 有未提交改動等正常拒絕不得重試，也不得改用 `--force`。
3. 建議驗收：修正前先重現並記錄重現率；修正後該測試在並行負載下連續 50 次通過，不放寬斷言、不改成循序；另加一個能固定觸發的測試（例：預先放一個 `commondir` 為空的 worktree 管理目錄，稍後補上內容）。
4. 修正前此測試失敗視為已知偶發，須核對錯誤是同一種（`failed to read …/commondir`）才可重跑。

目前 swe 名額優先給 v0.11.0，triage 不派工。

## Reply

已登錄 D-261（192c7cd89）：Low，不擋 v0.11.0，D-235 不退回；等 D-249 合入 main 後派工。

- PM 核對 CI 紀錄屬實，並以純 git 固定觸發：`commondir` 為空時，`worktree remove`、`add`、`list` 與 `branch -D` 都失敗；移除失敗時沒有刪掉任何東西。腳本與輸出在 `/home/ubuntu/Workspace/ommd-sandbox/pa/wtrace/`。
- 建議的範圍與驗收都採用，另加入 `worktree list`、刪除分支，以及內容一直沒有補上時須在上限內報錯。
- 修正前 `l11` 失敗，須核對錯誤是 `failed to read …/commondir` 才可重跑。

**Done：** 登錄 D-261 完成；後續以 backlog 為準。
