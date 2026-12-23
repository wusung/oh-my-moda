**Task ID:** D-235（重現與條文）
**From:** PM
**To:** sa
**Background:** D-228 的 swe 讀碼發現三個與 worktree 有關的缺口，lead 提報。PM 讀 main 程式碼核對第 1 項屬實，三項都尚未實測。原文：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-228-swe-20262353.md` 的 Reply。

| 項目 | 缺口 |
|---|---|
| 1（High，先做） | 狀態檔 `.claude/worktrees/.enter_worktree_state.json` 放在 repo 內，內容可由 repo 提供。`worktree_access.rs` 的 `state_worktree_root()` 與 `exit_worktree_tool.rs` 的 `load_state()` 讀檔後直接採用其中的路徑，沒有驗證 |
| 2 | `canonicalize_target` 遇到懸空連結時退回連結本身的路徑，寫入隔離可能誤判為允許 |
| 3 | `is_valid_worktree` 只看 `git rev-parse --is-inside-work-tree` 的結束碼，不看輸出是否為 `true` |

**Steps：**
1. 以 D-228 分支的建置確認三項各自的實際行為。無法重現的項目寫明試過的方法。
2. 在 REQ-189 補條文與 AC。第 1 項須決定：
   - 狀態檔的位置：移到使用者層的 state 目錄（repo 無法控制），或留在原處但使用前驗證。PM 傾向前者；採用前者時，舊位置的檔案一律不採信。
   - 使用前的驗證：路徑須是本庫登記的 linked worktree，且是本會話或先前 ommd 會話進入的那一個。
   - 驗證不過時的行為：寫入隔離依目前工作目錄判定，不得因此解除；`ExitWorktree` 不切換目錄、不移除任何 worktree，並說明原因。
   - 多個會話同時使用同一個庫時，狀態不得互相覆蓋。
   - resume 與 `--worktree`（REQ-055）啟動的會話仍能正常離開 worktree。
3. 更新 FR-189-16 中與狀態檔位置有關的敘述，避免新舊條文衝突。
4. Claude Code 有對應行為時附上對照；沒有就註明。

**限制：** 隔離 HOME、本機 stub、假金鑰；只使用自己在 `/home/ubuntu/Workspace/ommd-sandbox/` 底下建立的測試庫，不對真實的 repo 或 worktree 執行。
**Acceptance criteria：** 每項都有實際輸出，或無法重現的說明；條文附可測試的 AC，含正常進入與離開的對照。
**Done when：** 條文提交，在 Reply 寫 commit 與待裁決項目，最後一行寫 `**Done：**`。

## Reply
