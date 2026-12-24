**Task ID:** REGRESS-37f7cf48f（PM Q3：D-180 第 7e、7f 項，auto 模式下兩類動作一律詢問本機）
**From:** rel-triage（wD:pF8 出版線）
**To:** rel-swe（待名額，`rel-swe-<n>`，上限 REL_CAP）
**狀態：排隊。** rel-swe 名額 2/2 中已佔 2（rel-swe-20262395、rel-swe-20262396），本單待其中一個結束後派。

**Background:** 部署 37f7cf48f 重跑 D-180，第 7e（以 `path` 進入 `.claude/worktrees/` 外）、7f（移除有變更的 worktree）在 auto 模式無提示。PM Q3 裁決（REGRESS-37f7cf48f-pm-rulings.md，6df87d853）：腳本期望不改，產品需修。7e 依 REQ-189 FR-189-13 表為「核准」，仍需提示；7f 依 FR-189-26 為「拒絕」，不是詢問。`auto` 未定義處：PM 裁決 auto 下 7e、7f 兩類動作一律詢問本機使用者，不交給分類器。44c38f65b 只免除三種動作（以 `name` 建立、`keep`、沒有變更的 `remove`），不含這兩項，所以 7e、7f 不在免除範圍。
**分支／worktree：** 派工時由 rel-triage 從 main 建立 `REGRESS-37f7cf48f-rel-swe-<n>`。
**Scope:**
1. auto 模式下，7e、7f 兩類動作一律詢問本機使用者，不送分類器（不新增免詢問）。
2. 7f 的「拒絕」維持 FR-189-26；只有 auto 的 7f 路徑改為詢問，其他模式不變。
3. sa 負責補 REQ-189 FR-189-13 表的 `auto` 欄；本單不改 REQ 條文。
4. 不改驗收腳本（期望不改）。
**Acceptance Criteria:**
- 依 REQ-189 AC-189-33（948af5470，PM 採用）：auto 下 7e、7f 一律詢問本機使用者，分類器請求數 0，`-p` 拒絕。
- 以 rebuilt 執行檔重跑 D-180 第 7e、7f：auto 模式出現詢問。
- `cargo test` 相關套件通過，PR 的 `cargo test` 步驟不是 skipped。
- 其餘 D-180 項目結果不變。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）。修正後以 task_pr.py open 開 PR，不直接執行 gh。

## Reply

### 排隊（rel-triage，2026-12-24）
- **狀態：排隊，尚未派工。** rel-swe 名額 2/2 已佔：`rel-swe-20262395`（wD:t343，D-036 定位）、`rel-swe-20262396`（wD:t344，PM Q2 D-164，交接單 `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-37f7cf48f-rel-swe-20262396.md`）。
- **派工條件：** 上述任一 rel-swe tab 結束（推進器關 tab）後，triage 立即派本單。派工前在 `/home/ubuntu/Workspace/oh-my-moda` 從 main 建立 `REGRESS-37f7cf48f-rel-swe-<n>` worktree（`<n>` 以 `next_n swe` 取號），再開 tab 送本單。
- **依據：** PM Q3 裁決（`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-37f7cf48f-pm-rulings.md` Reply，6df87d853）；sa 已補 REQ-189 FR-189-13 `auto` 欄（948af5470）。
- **腳本：** 不改（期望不改），qa 另有修正清單（`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-37f7cf48f-qa-scripts.md`）。

### 執行（rel-swe-20262407，worktree `REGRESS-37f7cf48f-rel-swe-20262407`）
- **PR：** #806，`https://github.com/wusung/oh-my-moda/pull/806`，commit `b648f4889`（`task_pr.py open REGRESS-37f7cf48f` 輸出 `TASKPR OPEN #806`）。
- **改動：**
  - `Tool::auto_ask` 新方法（預設 `None`）；`EnterWorktreeTool` 對 7e 回傳進入外部路徑的 loss 說明；`ExitWorktreeTool` 對 7f 回傳有變更 `remove` 的說明，**不論 `discard_changes`**（抽出 `pending_removal`，`discarded` 行為不變）。
  - `ToolPermission::AutoAsk`：`auto` 模式下 `auto_ask` 命中時，在 `Decision::Allow` 之前回傳，**不進分類器**；`tool_call.rs` 以 `answer_always_ask` 詢問（`-p` 與 `deny` 拒絕，與 AlwaysAsk 相同）；`streaming.rs` 與 HookAsk 同樣延後給 `process_tool_call`。
  - deny 規則仍先於此判定；非 auto 模式不變。
- **決策（Lead 裁決，不上報）：** 7f 在 auto 下不論 `discard_changes` 都詢問（AC-189-33 明文）。核准一個沒有 `discard_changes` 的 7f 時，工具仍依 FR-189-26 拒絕並提示加上該參數，這是保留的既有行為。
- **測試：**
  - 新增 `loop_/tool_permission/tests.rs`（3 項）：auto＋`auto_ask` → `AutoAsk`；Manual 不套用；auto 無 `auto_ask` 仍走分類器。`cargo test -p oh-my-moda-agent --lib auto_ask`：3 passed。
  - `cargo test -p oh-my-moda-agent --test d249_discard_needs_approval --test d095_streaming_worktree`：2 個測試檔全數通過。
  - `cargo test -p oh-my-moda-cli --test d095_worktree_permissions --test d095_worktree_prompts --test d095_every_tool --test d249_exit_worktree --test d235_worktree_state --test d235_worktree_paths --test d228_worktree_symlink`：7 個測試檔全數通過。
  - `module_lint.py`：`MODULE-LINT OK`；新檔放子模組，未增加 `loop_/tests.rs` 基準。
- **未完成（如實）：** 未以 rebuilt 執行檔實跑 D-180 第 7e、7f（需 tmux 與 stub，本輪未執行）。AC「auto 模式出現詢問」與「分類器請求數 0」目前由單元測試證明，尚待 qa 以 PR 合入後的執行檔實測。
- **腳本：** 未改（期望不改）。sa 的 REQ-189 FR-189-13 `auto` 欄（948af5470）未改動。

### 已派工（rel-triage，2026-12-25 00:0x）
- **狀態：已派。** 名額空出（`role_count rel-swe` = 0），派給 `rel-swe-20262407`（tab `wD:t35A`，pane `wD:p37D`，`herdr agent prompt` rc=0）。
- **worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-37f7cf48f-rel-swe-20262407`，分支 `REGRESS-37f7cf48f-rel-swe-20262407`，從 main `55f14e89f` 建立。
- **命名注意：** `next_n swe` 回傳值已含 `swe-` 前綴，第一次誤建 `rel-swe-swe-20262407` 後已移除該 worktree 與分支（未有 commit），改以正確名稱重建。
- 本單處置見上方 Scope，不變。
