**Task ID:** D-152
**PR:** #640 https://github.com/wusung/oh-my-moda/pull/640
**分支：** D-152-swe-20262249
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-152-swe-20262249
**Head：** 74e35a37e5562f3f73412aaba154f604f5b05ee5
**標題：** D-152: EnterWorktree 預設設定可建立，baseRef 依規格生效
**開立：** task_pr.py 2026-12-23 02:46:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-152
**分支：** D-152-swe-20262249
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-152-swe-20262249

`EnterWorktree` 在預設設定下必定失敗（`fatal: invalid reference: `）。本 PR 修正三個原因，並讓 `worktree.baseRef` 依 REQ-189 FR-189-02／07 生效。

## 本次更新：併入 main，解衝突

- 唯一的衝突在 `settings/layer_merge.rs` 的 `merge_paths`：本 PR 的 `normalize_keys` 與 D-117 的 `guard.strip` 改到同一個 match 分支。
- 兩者都保留：先執行 `guard.strip`（須看到原始鍵名），再正規化 `defaultMode` 與 `worktree` 鍵名。
- 功能沒有其他改動。前一輪的筆記由 `oh-my-moda/docs/notes/swe/` 移到 `docs/notes/swe/D-152.md`，並補上本輪內容。

```
74e35a37e D-152: 併入 main，解 layer_merge.rs 與 D-117 的衝突
3aded5769 D-152: EnterWorktree 預設設定可建立，baseRef 依規格生效
```

**lint 注意：** `module_lint.py` 回報 `loop_.rs` 1170 行，超過基準 1166。該檔與 main 完全相同，超標來自 main，不在本 PR 修改。

## 原因與修正

| 原因 | 修正 |
|---|---|
| 設定檔沒有 `worktree` 區段時，`base_ref` 是空字串 | 手寫 `Default`，預設為 `fresh`；空字串與空白視為未設 |
| 設定鍵只認 `base_ref`，文件寫的 `baseRef` 被忽略 | 鍵名改為 `baseRef`，`base_ref` 仍可用 |
| `fresh` 取目前所在分支，與 `head` 沒有差別 | 改取預設分支，與 `/code-review` 共用 `default_base` |

- 使用者層與專案層可能分別用新舊鍵名，合併後會變成重複欄位而解析失敗，因此在逐層合併前先統一鍵名。
- `fresh`、`head` 傳給 git 的是 commit hash，新分支不會自動追蹤 `origin/<預設分支>`。
- repo 沒有任何 commit 時，錯誤訊息會說明原因。

## 行為變更

- `fresh`（預設）改以預設分支為基礎，不再是目前分支。順序：`origin/HEAD` 所指、`origin/main`、`origin/master`、`main`、`master`，都沒有時用目前 HEAD。不執行 `git fetch`。
- 需要以目前分支為基礎時，請設 `"worktree": {"baseRef": "head"}`。
- 先前寫了 `baseRef` 但被忽略的設定，現在會生效。

## 驗收條件

1. 無設定檔、沒有 `worktree`、`{}`、`fresh`、`head`、空字串，六種設定都能建立 worktree。
2. 以 commit hash 比對：`fresh` 類以主分支為基礎，`head` 以功能分支為基礎。
3. 有 `origin/HEAD` 時以它為準；沒有 remote 時用本機 `main`；都沒有時用 HEAD。
4. detached HEAD 下 `fresh` 與 `head` 都能建立。
5. 測試從設定檔載入，經由 `ommd` 執行檔呼叫工具。
6. `/code-review` 既有的預設分支測試全部通過。

## 測試

- 併入 main 後在本機執行：`cargo check --workspace --tests` 通過；全工作區測試 2247 passed、0 failed、2 ignored（分 `oh-my-moda-cli` 與其餘 crate 兩組並行）。
- 驗收條件 1～5 由 `crates/oh-my-moda-cli/tests/d152_enter_worktree_base.rs` 涵蓋，12 項全部通過；修正前 12 項中 10 項失敗。
- 設定與分支解析另有單元測試。

## 同 crate 的類似結構（只列出，未修改）

下列欄位有 `serde(default = …)`，結構卻用 `derive(Default)`，設定檔缺少整個區段時會拿到零值。實際影響尚未逐一驗證。

| 結構 | 欄位（預期預設 → 缺區段時的值） |
|---|---|
| `CheckpointSettings` | `max_checkpoints`（100 → 0）、`cleanup_period_days`（30 → 0） |
| `ContextSettings` | `summary_length`（30 → 0）、`preserve_remember`（true → false） |
| `PermissionsSettings` | `plans_directory`（`~/.moda/plans` → 空字串） |
| `SkillsSettings` | `auto_load`（true → false） |

另外，`CheckpointSettings.enabled` 的註解寫預設 true，實際預設是 false。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
