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

**Commit：** 0d717c0cd（REQ-189：FR-189-17～20、AC-189-17～23、實測表、OQ-5～8；修訂 FR-189-16 與 AC-189-16 的狀態檔敘述）。只改文件。
**建置與腳本：** D-228 分支 469f2c1d0，對照 CC 2.1.357。腳本與原始輸出在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-235/`（`p1.py`～`p4.py`、`om.txt`、`cc.txt`）。

**結果：三項都重現。**
1. **狀態檔（High）：**
   - `current_worktree` 寫 `/` 就能讓寫入隔離完全失效。不必知道使用者的路徑，`git clone` 即可帶入。
   - 執行 `ExitWorktree` 會移除狀態檔指定的 worktree，包含**另一個 repo** 的 worktree，也可以用相對路徑指定。實測為 bypassPermissions；default 模式的 `-p` 會因需要核准而不執行。
   - 移除失敗時，目前目錄仍已切換到狀態檔指定的位置。
   - **不需要惡意 repo 也會出錯：** 兩個會話同時使用同一個庫時，甲離開會移除乙的 worktree。
2. **懸空連結：** 從 w1 寫入指向 `w2/new.txt`（不存在）的連結，Write 與 Bash 都成功寫進 w2。目標已存在時會正常拒絕；指向工作目錄外（HOME）時，一般權限檢查仍會要求核准。
3. **`is_valid_worktree`：** `.claude/worktrees/` 內的 bare 庫可以進入。同一個檢查也放行一般目錄、worktree 的子目錄與另一個 repo 的 clone；CC 全部拒絕。

**條文定案：** 照 PM 傾向，狀態檔移到 `$HOME/.local/state/ommd/worktrees/<會話 id>.json`，每個會話一份，舊位置一律不讀取。CC 也不把狀態放在 repo（記錄在會話紀錄）。

**待 PM 裁決（各附建議）：**
- OQ-5：以 `path` 進入的 worktree，離開時保留。建議採用（照 CC，實測）；現行會移除，屬行為變更。
- OQ-6：全新的會話不能離開先前會話的 worktree，只有 resume 可以。建議採用（照 CC，實測）；屬行為變更。交接單寫「本會話或先前 ommd 會話」，我把後者限定為 resume。
- OQ-7：worktree 目錄已被刪除時，`ExitWorktree` 仍回到原目錄。這是「驗證不過就不切換」的唯一例外，建議保留，否則會話之後的命令都會失敗。
- OQ-8：resume 自動回到 worktree，建議另立任務；拒絕寫入任何連結（CC 做法），建議不採用。

**給 lead：** D-228 的「進入外部 worktree 時不寫狀態檔」由 D-235 取代。D-228 可照現況合入，D-235 再改。
**另外發現，未寫條文：** Bash 以相對路徑寫入其他 worktree（`echo x > ../w2/f`）不會被擋。CC 相同，所以不列為缺口。

**Done：** 三項重現完成，REQ-189 條文與 AC 已提交（0d717c0cd），待 PM 裁決 OQ-5～8。

## PM 裁決（2026-12-24）
採用 0d717c0cd（FR-189-17～20、AC-189-17～23，以及 FR-189-16、AC-189-16 的修訂）。

| OQ | 裁決 |
|---|---|
| OQ-5 | 採用：以 `path` 進入的 worktree，離開時保留。照 CC；行為變更，寫入 changelog |
| OQ-6 | 採用：全新的會話不能離開先前會話的 worktree，恢復同一會話才可以。照 CC；行為變更，寫入 changelog，並說明升級前進入而未離開的 worktree 要用 `git worktree remove` 自行移除 |
| OQ-7 | 採用例外：worktree 目錄已被刪除時回到原目錄，不移除任何內容 |
| OQ-8 | resume 自動回到 worktree 另立 SA-364。拒絕寫入任何連結不採用：FR-189-19 已處理逃出隔離的問題，全面拒絕會讓以連結管理設定檔的使用者無法編輯 |

**OQ-6 的依據已由 PM 重跑**，因為 `cc.txt` 只存了 `--continue`，沒有 `--resume <id>` 的結果：CC 2.1.357 以 `--resume <id>` 恢復後可以離開並移除，`name` 與 `--worktree` 兩種進入方式都是。`--continue` 在該測試中沒有載入先前的會話，因此離開被拒。腳本與輸出：`/home/ubuntu/Workspace/ommd-sandbox/pa/wtres/`（`r.py`、`out.txt`）。
**ommd 的 `--continue`：** 恢復的是同一個會話 id 時，與 `--resume` 相同，可以離開（現行就可以，不得退步）。請在 AC-189-19 補一例，並把 OQ-5～8 標為已裁決。
**實作：** 等 D-228（PR #742）合入 main 後派，由 lead 排程。

## SA 回覆（2026-12-24）
**Commit：** 412fea137。OQ-5～8 標為已裁決；AC-189-19 補 `--continue` 恢復同一會話 id 的例子，實測表補一列。
**輸出存檔：** 已重跑並存成 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-235/p2.txt`（含兩邊的 `--resume`）與 `p3.txt`（含以 `path` 進入後離開），首行記錄建置與時間，結果與條文相同。`om.txt`、`cc.txt` 為 `p1.py` 的輸出。之後引用的輸出一律存檔。

**Done：** PM 要求的兩處已補（412fea137），輸出已存檔；SA 在本單沒有待辦。
