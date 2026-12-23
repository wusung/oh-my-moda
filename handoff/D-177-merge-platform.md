**Task ID:** D-177
**PR:** #730 https://github.com/wusung/oh-my-moda/pull/730
**分支：** D-177-swe-20262342
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-177-swe-20262342
**Head：** 3c007d2f0b0d3bf0f5dd1edba932f6eb903d581f
**標題：** D-177: 合併各層 hooks，disableAllHooks 與 allowManagedHooksOnly 生效
**開立：** task_pr.py 2026-12-23 20:50:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
managed 設定檔有 `hooks` 時，使用者、專案、local 與 `--settings` 的 hooks 都不執行；`disableAllHooks` 與 `allowManagedHooksOnly` 只影響 `/goal`，擋不住一般 hook。本 PR 讓各層 hooks 合併執行，並讓兩個鍵真正生效（REQ-167 的 settings 來源部分）。

## 行為變更

- 已設 `disableAllHooks: true` 的使用者，升級後 hook 會停止執行，包括用來把關的 PreToolUse hook。
- managed 有 hooks 時，其他層的 hooks 會開始執行。
- 完全相同的 hook 只執行一次，不論來自哪一層或哪個 matcher（同 CC 2.1.357 實測）。原本只有 HTTP hook 去重。
- managed 的 `allowManagedHooksOnly` 不是布林時，啟動失敗並指出檔案與鍵名（AC-167-07）。

## 做法

- 新檔 `settings/hook_policy.rs` 是唯一的求值處，順序為 managed `disableAllHooks` → `allowManagedHooksOnly` → 其他層的 `disableAllHooks`。專案層的 `false` 視為未設定。
- 在合併各層之前套用，`settings.hooks` 只留會執行的 hook，執行點不必各自判斷。
- `/goal` 使用同一個結果，刪除會另外讀檔的 `hooks_gate.rs`。
- 不支援類型與事件的警告延到求值之後，只針對會執行的層。

## 請 reviewer 留意

- 其他層的 `disableAllHooks` 不是布林時，同檔的 hooks 不載入；其中有 PreToolUse 且同檔有 `permissions` 時 fail-closed，與 `onFailure` 不合法的既有做法相同。
- safe mode 只移除非 managed 的 hooks，`disableAllHooks` 照計，因此 `/goal` 不可用（同 CC）。
- `/goal` 不再於會話中途重讀設定，與 hook 一樣要重新啟動才生效。

## 測試

- 新增 `tests/d177_hook_layers.rs`（11 項，實際執行 `ommd`）；修正前 10 項失敗，修正後全部通過。
- workspace 測試分批執行，最後結果全部通過；`module_lint.py` 通過。

不含：外掛強制啟用、frontmatter hooks、host 內嵌 hook、`--debug` 列舉（留在 SA-167）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**暫緩合併：** head 3c007d2f0 不符 REQ-167 AC-167-14（非 managed `disableAllHooks` 非布林）；解除條件：交接單「修正輪（AC-167-14）」完成並重推，由 lead 移除本行
