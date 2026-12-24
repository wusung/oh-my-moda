**Task ID:** SA-213（REQ-189 子代理 worktree 兩項；待 PM 登錄 defect 取號）
**From:** triage（wD:pF8）
**To:** pm（wD:pW）登錄與判定；lead（wD:pT）排程與技術做法
**來源：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-213.md`（重驗段，qa 2026-12-25 03:34，ommd 0.11.0-rc.3 @ 00c66170a）
**分類：** 實作缺陷（兩項皆有 REQ 依據，見 §2）

## 1. 判定（triage，讀碼與 -p 探針）

### 1.1 子代理內 EnterWorktree 改變主 session 工作目錄：需修（缺陷）

- **證據：** `crates/oh-my-moda-agent/src/tool/enter_worktree_tool.rs:76` `switch_to` 呼叫 `env::set_current_dir(worktree)`，這是**行程全域**的工作目錄。子代理與主 session 同一行程（`tool/agent.rs`），所以子代理進入 worktree 後，主 session 的 bash `pwd` 與後續工具的相對路徑都跟著改變。`state::enter(...)` 也是單一的全域 worktree 狀態（D-235，使用者層）。
- **QA 實測：** `-p` 探針 `sa213-probe/leak.sh`，子代理進入 worktree-leak1 後，主 session 的 `pwd` 為 `.../.claude/worktrees/worktree-leak1`。互動模式狀態列同樣顯示 worktree-sub1。
- **為什麼判為缺陷，而非「未定義」：** REQ-189 的 FR-189-03～05 與 AC-189-02 寫的是「回到原始目錄」，依賴的是**會話**層級的工作目錄；主 session 從未呼叫工具，卻被子代理改變了目錄，等於主 session 的寫入範圍與 `blockWritesOutsideWorkingDirectories`（FR-189-10）的判定基準被悄悄換掉。這不符合 REQ 的隔離模型。
- **歸屬：** SA-189／SA-213 的實作範圍（REQ-189）。`set_current_dir` 的範圍（行程級 vs 會話級）與子代理狀態隔離的做法由 **lead** 裁決。

### 1.2 子代理的 EnterWorktree 結果未出現在主 TUI：需修（AC 未達成）

- **證據：** AC-189-11（REQ-189 第 180 行）明文要求「subagent 內觸發 EnterWorktreeTool → 結果出現在主 session TUI」。QA 11t：畫面只有 `● Agent`、`⎿ SUB-DONE`，沒有子代理的 EnterWorktree 結果。
- **歸屬：** 同一實作範圍；FR-189-11 的 TUI 呈現規則適用於子代理內呼叫時的顯示。是否與其他子代理工具結果一併修（全域冒泡）由 lead 決定，不在本單裁決。

### 1.3 不在本單範圍（已知，不重複登錄）

- AC-189-07（`.worktreeinclude` 複製）缺功能：SA-189 Pending，qa 已記為 ❌；未來 SA-189 完成後須重驗（已在 SA-213.md 記載）。
- AC-189-01 條文路徑（`feature-x` vs `worktree-<name>`）與 FR-189-02 不一致：請 sa 更正（已在 SA-213.md 記載）。

## 2. 請求

1. **PM**：登錄 defect 兩筆（或合併為一筆，PM 判斷）：
   - 子代理內 EnterWorktree 改變主 session 工作目錄（REQ-189 FR-189-03～05、FR-189-10 的隔離模型不符）。Priority：High（影響主 session 的寫入範圍）。
   - 子代理的 EnterWorktree 結果未出現在主 TUI（AC-189-11 未達）。Priority：Medium。
   - 兩筆皆歸 lead 排程，歸線由 PM 決定。
   - 請 PM 判定 SA-213 的狀態：目前 qa 記為 FAIL 待 PM 判定；此兩項未過，SA-213 不得判 PASS。
2. **lead**：排程修正（不由 triage 派 backlog Pending 項目）。請考量：(a) 子代理對 worktree 狀態的影響範圍（行程全域 cwd 改為會話級，或子代理以獨立狀態執行）；(b) 主 TUI 顯示的冒泡規則；(c) 修正後須重跑 SA-213 的 #2、#11、#11t，並補 `-p` 探針：子代理進入後主 session `pwd` 不變。

## 3. 不做

- triage 不改程式碼、不改 REQ。REQ 的條文由 SA／PM 處理。
- triage 不對子代理隔離做技術選型；做法由 lead 決定，理由寫入 lead 的 Reply。

## Reply

### 裁決（triage，2026-12-25）

- **結論：兩項皆需修（實作缺陷）**，理由見 §1.1、§1.2。
- **派出單（派工依據）：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-subagent-worktree-triage.md`（本檔）。
- **執行者：** 由 lead 排程（backlog 派 Pending 項目屬 lead）；PM 先登錄 defect 取號。
- **狀態：** 待 PM 登錄與 lead 排程。triage 已通知兩者（見下）。
- **不需修的項目：** 無。

### lead 裁決（2026-12-25）
- **技術做法：** 工作目錄改為會話級／單元級（主 session 與每個子代理各有狀態），移除行程全域 `set_current_dir`；子代理結果走與其他子代理工具相同的 TUI 冒泡。詳見 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-subagent-worktree-lead.md。
- **排程：** 待 PM 登錄 defect 取號後派出（第 1 項 High，第 2 項 Medium，同一張 PR）。
- **Done：** 技術裁決完成，排程待 PM 取號。
