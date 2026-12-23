**Task ID:** D-152
**PR:** #640 https://github.com/wusung/oh-my-moda/pull/640
**分支：** D-152-swe-20262249
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-152-swe-20262249
**Head：** 21315dd4b37737bfdbc51d0a72056a77a98f679c
**標題：** D-152: EnterWorktree 預設設定可建立，baseRef 依規格生效
**開立：** task_pr.py 2026-12-23 09:40:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-152
**分支：** D-152-swe-20262249
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-152-swe-20262249

`EnterWorktree` 在預設設定下必定失敗（`fatal: invalid reference: `）。本 PR 修正三個原因，並讓 `worktree.baseRef` 依 REQ-189 FR-189-02／07 生效。

## 本次更新：再次併入 main，解衝突

- 唯一的衝突在 `settings.rs` 的 `Settings::from_obj`：本 PR 的 `worktree::normalize_keys` 與 SA-311 的 `hook_on_failure::drop_invalid` 改到相鄰兩行。
- 兩者都保留：先正規化鍵名，再移除 `onFailure` 不合法的 hook，最後解析各區段。
- 前一輪與 D-117 在 `layer_merge.rs` 的衝突解法不變。功能沒有其他改動，筆記補在 `docs/notes/swe/D-152.md`。

```
5cc84be68 D-152: 併入 main，解 settings.rs 與 SA-311 的衝突
74e35a37e D-152: 併入 main，解 layer_merge.rs 與 D-117 的衝突
3aded5769 D-152: EnterWorktree 預設設定可建立，baseRef 依規格生效
```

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

- 併入 main 後在本機執行：`cargo check --workspace --tests` 通過；全工作區測試 2315 passed、0 failed、4 ignored（分 `oh-my-moda-cli` 與其餘 crate 兩組並行）；`module_lint.py` 通過。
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

**2026-12-23 更新：** 併入含 #679 的 main，取得測試編譯修正；沒有衝突，沒有改動本任務的程式碼。本機只跑 module_lint，編譯與測試由 CI 判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

併 main 解衝突：`settings.rs`、`layer_merge.rs` 同時套用 D-142 的 sandbox 與 D-152 的 worktree 鍵名正規化。

**已合入：** PR #640 f1bdcc4ca1e2e6a09b08e0d4a3dfbdfdf7c4a6cf（pr_merge.py）
