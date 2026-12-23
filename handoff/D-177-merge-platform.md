**Task ID:** D-177
**PR:** #730 https://github.com/wusung/oh-my-moda/pull/730
**分支：** D-177-swe-20262342
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-177-swe-20262342
**Head：** 68e31f8d39a176d65e38d606b78d529eb066475e
**標題：** D-177: 合併各層 hooks，disableAllHooks 與 allowManagedHooksOnly 生效
**開立：** task_pr.py 2026-12-23 22:50:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
managed 設定檔有 `hooks` 時，使用者、專案、local 與 `--settings` 的 hooks 都不執行；`disableAllHooks` 與 `allowManagedHooksOnly` 只影響 `/goal`，擋不住一般 hook。本 PR 讓各層 hooks 合併執行，並讓兩個鍵真正生效（REQ-167 的 settings 來源部分）。

## 本次更新（上一輪 review FAIL 的修正）

`disableAllHooks` 不是布林時，改為符合後來定案的 REQ-167 FR-167-08、AC-167-14（`06b5e2ca5`）：

| 寫在哪裡 | 上一版 | 現在 |
|---|---|---|
| managed | 警告並忽略這個鍵 | 啟動失敗，指出檔案與鍵名 |
| 其他檔，有 PreToolUse 但沒有 `permissions` | 只警告，工具照常執行 | fail-closed |
| 其他檔，有 PreToolUse 與 `permissions` | fail-closed，但 `permissions` 被移除 | fail-closed，`permissions` 照常採用 |

另外併入 main 並解決與 #715（D-198）的衝突：保留排隊行為，`/goal` 使用啟動時的 hook 政策。

## 行為變更

- 已設 `disableAllHooks: true` 的使用者，升級後 hook 會停止執行，包括用來把關的 PreToolUse hook。
- managed 有 hooks 時，其他層的 hooks 會開始執行。
- 完全相同的 hook 只執行一次，不論來自哪一層或哪個 matcher（同 CC 2.1.357 實測）。原本只有 HTTP hook 去重。
- managed 的 `allowManagedHooksOnly` 或 `disableAllHooks` 不是布林時，啟動失敗並指出檔案與鍵名（AC-167-07、14）。
- 其他檔的 `disableAllHooks` 不是布林時，同檔的 hooks 不載入，其他設定照常。同檔有 PreToolUse 時 fail-closed：`-p` 直接拒絕，互動模式逐次詢問（AC-167-14）。

## 做法

- 新檔 `settings/hook_policy.rs` 是唯一的求值處，順序為 managed `disableAllHooks` → `allowManagedHooksOnly` → 其他層的 `disableAllHooks`。專案層的 `false` 視為未設定。
- 在合併各層之前套用，`settings.hooks` 只留會執行的 hook，執行點不必各自判斷。
- `/goal` 使用同一個結果，刪除會另外讀檔的 `hooks_gate.rs`。
- 不支援類型與事件的警告延到求值之後，只針對會執行的層。

## 請 reviewer 留意

- `onFailure`、`type`、HTTP 欄位不合法時的行為（REQ-145 FR-145-07，移除同檔 `permissions`）沒有改變。
- fail-closed 沿用既有機制，所以互動模式回答 `y` 仍可執行（PM 裁決 `79220ebae`）。
- safe mode 只移除非 managed 的 hooks，`disableAllHooks` 照計，因此 `/goal` 不可用（同 CC）。
- `/goal` 不再於會話中途重讀設定，與 hook 一樣要重新啟動才生效。

## 測試

- `tests/d177_hook_layers.rs` 共 12 項，實際執行 `ommd`，涵蓋 `-p` 與互動模式。
- 併入 #715 前，workspace 測試分批跑完；1 項效能計時測試在高負載下失敗，重跑通過。
- 併入 #715 後，重跑 `cargo check`、agent 與 config 全部測試、CLI 單元測試，以及 D-177、D-198、`/goal` 相關整合測試，全部通過。其餘 CLI 整合測試由 CI 判定。
- `module_lint.py` 通過。

## 驗收條件

REQ-167 AC-167-01～03（不含 `--debug`）、05、07、10～14；REQ-004 AC-004-13。

不含：外掛強制啟用、frontmatter hooks、host 內嵌 hook、`--debug` 列舉（留在 SA-167）。

Task ID：D-177；分支 `D-177-swe-20262342`；worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-177-swe-20262342`

```
68e31f8d3 D-177: 合併 main（#715 排隊行為），/goal 沿用啟動時的 hook 政策
62b2c0c6e D-177: disableAllHooks 不是布林時依 AC-167-14 處理
36bf11516 Merge branch 'main' into D-177-swe-20262342
3c007d2f0 D-177: 修正啟動失敗的測試、補文件與筆記
081838198 D-177: 合併 main
c1a28bd7e D-177: 合併各層 hooks，disableAllHooks 與 allowManagedHooksOnly 生效
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)


**已合入：** PR #730 06c3dc655987c2872e67e637681062c17e6609e2（pr_merge.py）
