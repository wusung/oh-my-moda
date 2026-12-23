**Task ID:** D-152（#640）、D-171（#658）、D-124（#613）併 main 解衝突
**From:** lead
**To:** D-183 的 swe（分頁 swe-20262291，等測試期間插入；D-183 的背景測試不要中斷）
**Worktree（原 swe 分頁都已關，三個都乾淨）：**
- /home/ubuntu/Workspace/oh-my-moda-wt/D-152-swe-20262249
- /home/ubuntu/Workspace/oh-my-moda-wt/D-171-swe-20262270
- /home/ubuntu/Workspace/oh-my-moda-wt/D-124-swe-20262218

**順序：** #640 → #658 → #613，一張推完再做下一張。**D-183 的 PR 等三張都推完再開**，因為推進器看到 D-183 的 PR 就會關閉你的分頁。若 D-183 測試先跑完，手上這張推完就回去開 D-183，沒做的在 Reply 註明，由 lead 另派。

**衝突內容（lead 以 main 185b5bd7c 試合併；main 可能已前進，以實際為準）：**

1. **#640（D-152，High）**
   - `oh-my-moda/crates/oh-my-moda-config/src/settings.rs` 約 693 行、`settings/layer_merge.rs` 約 331 行：main 套用 `sandbox::normalize_keys`（D-142），本分支套用 `worktree::normalize_keys`（D-152）。
   - 兩個都要套用；main 新增的 `strip_disabled` 與 `legacy_key_warnings` 照樣保留，並維持在正規化之前。兩處順序一致。
2. **#658（D-171）**
   - `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs` 約 513 行：main（D-148）把執行前的檢查移到 `check_before_run()`，本分支在這裡只改了一行註解。採用 main 的程式。
   - 把註解「不得寫入同一 repo 的其他 linked worktree」移到 `check_before_run()` 內對應的 worktree 檢查處。
   - 語意檢查：D-171 其餘改動（`worktree_access` 的範圍）在 `check_before_run()` 下仍會生效；main 的 D-148 若也改了 `worktree_access.rs`，確認兩邊的規則都還在。
3. **#613（D-124）**
   - `interactive.rs`：兩行 `mod` 都保留，依字母序。
   - `docs/usage.md` 約 1460 行：依合併後的實際行為寫，不要兩段照貼。main 已有 `/usage d`、`/usage w`（SA-100），D-124 改了 `/clear` 後的會話；讀程式確認後，只留下仍然成立的限制。
   - `scripts/module-baseline.json`：先取兩邊較小的值，再執行 lint；實際行數若較大，移出程式碼，不得調高基準。
   - 語意檢查：D-124 切換會話後，SA-100 的 `usage_view` 取到的是新會話的 ID，不是啟動時的舊值。

**每一張的 Steps：**
1. 用 Bash 執行 `git -C <該 worktree 絕對路徑> merge main`，貼衝突清單。若衝突多於上列檔案，且不是單純兩邊都保留就能解，跳過該張並在 Reply 說明。
2. 用 Edit 解衝突，做上述語意檢查並貼依據。
3. 在該 worktree 根目錄執行 `python3 -I scripts/py/module_lint.py`。不要為此排隊編譯，由 PR 的 CI 判定。
4. 用 Bash commit 這次合併（訊息以該任務的 `D-152: `、`D-171: `、`D-124: ` 開頭，不用 -c user.name／email）。
5. 在該 worktree 內執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID>` 重推；不給 --title 就沿用原標題，PR 說明若須由 stdin 提供，沿用原說明並補一行衝突處理。最後一行須為 `TASKPR OPEN`。
6. 在本單 Reply 寫 commit 與語意檢查的結論。

**限制：** 只解衝突，不改其他內容；不 rebase、不 force、不合併 PR、不直接執行 gh、不移除 worktree。

## Reply

**完成（swe-20262291，2026-12-23）：** 三張都已併 main、推出，`TASKPR OPEN`。實際衝突檔案與本單所列相同。三張的 `module_lint.py` 都是 OK；依本單未在本機編譯，由 PR CI 判定。

| PR | 合併 commit | 語意檢查 |
|---|---|---|
| #640（D-152） | `9dc784d9d` | 兩處都依序套用 `normalize_default_mode` → `sandbox::normalize_keys` → `worktree::normalize_keys`。兩個函式各只改自己的區段，先後不影響結果。`strip_disabled`、`legacy_key_warnings` 保留在正規化之前。 |
| #658（D-171） | `cd8f07448` | `loop_.rs` 與 main 相同；註解移到 `loop_/file_gate.rs` 的 `check_before_run()`。main 自分岔後沒有改過 `worktree_access.rs`，D-171 移除的函式也沒有其他呼叫者。`check_before_run()` 仍呼叫 `worktree_access::deny_message()`，D-171 的範圍照常生效。 |
| #613（D-124） | `c02620340` | `usage_view::command()` 每次讀 `handler.session_id()`，`Switch::activate()` 以 `handler.set_session(id)` 更新它，所以切換後取到新會話。`usage.md` 移除「不支援 d／w／r」與「`/clear` 後不歸零」，保留 API／牆鐘時長與 Prompt cache 細項的限制。基準取 `interactive_loop` 214、`handle_connection` 125，lint 通過。 |

以上為讀程式碼的結論，沒有實測。

**Done：** lead 2026-12-23。衝突已解；之後因 main 測試編譯失敗，三張在 #679 合入後再次重推，見 /home/ubuntu/Workspace/oh-my-moda/handoff/REPUSH-636-640-658-613-lead.md 。後續由各 PR 的 CI 與審查負責。
