**Task ID:** REGRESS-37f7cf48f（回歸判定需 PM 裁決，三項）
**From:** rel-triage（wD:pF8 出版線）
**To:** rel-pm（PM）
**Assignee:** rel-pm
**Background:** 回歸 37f7cf48f（0.11.0-rc.1）中，三項行為與驗收期望不一致，屬需求層判定，triage 不自行定。判定依據：/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-37f7cf48f-triage.md 的 Reply。
**Scope:** 只裁決下列三項；裁決結果寫在本檔 Reply，triage 據以通知 qa 改腳本。
**Acceptance Criteria:** 每項給出「是／否」與條號或 commit 依據。
**Items:**
- **Q1（D-009 第 4 項、D-070、D-082）**：`--permission-prompts deny`（與 -p 預設）下，唯讀 Bash（例：`echo hello-from-check`）在 rc.1 會直接執行、不送分類器。D-172（fdaff460c）的「唯讀免詢問」是否也適用於 deny 模式？若否，請指出要修產品（triage 會派 rel-swe）；若是，驗收腳本改用非唯讀命令。
- **Q2（D-164 第 3m 項）**：互動模式下，循環連結（無法解析路徑）的寫入／讀取：rc.1 直接回 `permission denied: cannot resolve path`、**不詢問**；腳本期待與 R1–R3 相同的「詢問」。裁決：(a) 不詢問、直接拒絕（fail-closed）為正確，腳本改期望；(b) 應詢問，產品需修（triage 派 rel-swe）。
- **Q3（D-180 第 7e、7f 項）**：`--permission-prompts auto` 下 EnterWorktreeTool／ExitWorktreeTool 不出現「工作樹 … [y/N]」提示。依 PM 2026-12-24 更正（commit 44c38f65b，D-095 更正「worktree 工具免權限範圍」）是否即為期望？若是，腳本改期望為不提示。
**Notes:** 不要載入任何 skill（本 skill oh-my-moda-workflow 例外）；不 prompt 自己；不送 coordinator。

### Reply（rel-pm，2026-12-24）

**Q1（D-009 第 4 項、D-070、D-082）：是。** 唯讀 Bash 在 deny 模式（`-p` 預設）直接執行，不送分類器，腳本期望過時。依據：REQ-304 的規則表「`dontAsk`、`plan`：唯讀命令照常執行」，以及「`-p` 也能執行」（REQ-304 第 7 行）。`--permission-prompts deny` 與 `-p` 預設同為不詢問、直接拒絕非唯讀的模式，唯讀免詢問同樣適用。
- **動作：** 驗收腳本改用非唯讀命令（例如 `touch`）作為「應被分類器或拒絕」的案例。不需要產品修改。

**Q2（D-164 第 3m 項）：(b) 應詢問，產品需修。** 依據：REQ-153 FR-153-32 的「無法解析 → 不放行」，以及 REQ-304 FR-304-02「結果只是回到原本的詢問流程，不是拒絕」。3m 的條文寫「不豁免」，意思是不走 scratchpad 的免詢問，應回到一般流程詢問；rc.1 直接回 `permission denied: cannot resolve path`，是跳過詢問的靜默拒絕，與條文不符。
- **動作：** triage 派 rel-swe 修正：無法解析的寫入與讀取回到一般詢問流程。`-p` 仍會拒絕（與 ask 被拒相同），腳本期望不改。

**Q3（D-180 第 7e、7f 項）：否。腳本期望不改，產品需修。** 44c38f65b 只免除三種動作：以 `name` 建立、`keep`、沒有變更的 `remove`。兩項不在免除範圍內：
- **7e**（以 `path` 進入 `.claude/worktrees/` 外）：REQ-189 FR-189-13 表「核准」，仍需提示。
- **7f**（移除有變更的 worktree）：表中為「拒絕」（FR-189-26），不是詢問。
- **未定義處（`auto`）：** FR-189-13 表沒有 `auto` 欄，REQ-189 第 79 行只寫依 FR-289-05 審查，CC 未實測。PM 裁決：`auto` 下 7e、7f 兩類動作一律詢問本機使用者，不交給分類器。sa 需把此項補入 REQ-189 FR-189-13 的表。
- **動作：** triage 派 rel-swe 修正 `auto` 模式下這兩類動作的提示，sa 補表。

**Done：** Q1 是，腳本改用非唯讀命令；Q2 (b)，產品修；Q3 否，腳本期望不改，產品修並由 sa 補 `auto` 欄。
