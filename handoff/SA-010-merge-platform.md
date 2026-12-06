**Task ID:** SA-010
**From:** swe-ommd (SA-010-swe-1081)
**To:** platform
**Assignee:** platform
**Background:** Resolving merge conflict in backlog.md between SA-010-swe-1081 branch and develop. The conflict was due to differing statuses for SA-010 (Redo in branch vs Deployed in develop) and missing newer entries from develop in the branch.
**Scope:** Updated backlog.md to incorporate newer requirements from develop (SA-200, SA-204, SA-202, SA-203, CC-ALLTOOLS, SA-201) while maintaining correct status for SA-010 based on work completed (In Progress, reflecting ongoing work to fix the --resume not-a-uuid issue).
**Acceptance Criteria:** (from REQ-010 AC-010-01~12)
AC-010-01: `ommd --continue` 於有歷史 session 的目錄（上次活動於 T）執行 → 續接該 session（`--print "剛才我們在討論什麼？"` 的回答須反映先前內容）；`--print` 路徑與互動路徑皆須通過。
AC-010-02: `ommd --resume <valid-id> --print "..."` → 輸出含載入該 session 的證據（如 `Session: <id> (loaded)`）且回答反映歷史；`ommd --resume <unknown-uuid>` → stderr `session not found: <id>`、exit 1；`ommd --resume not-a-uuid` → 格式錯誤、exit 2。
AC-010-03: 先以 `--session-id <uuid> --print "記住代號是 X-123"` 建立，再以 `--session-id <uuid> --print "代號是什麼？"` 詢問 → 回答 `X-123`（驗證歷史注入，兩輪皆 `--print`）。
AC-010-04: 歷史超過注入上限時，截斷標記出現在注入內容中，且最近 N 則訊息完整保留（以可觀察的除錯輸出或行為驗證，如詢問最早與最新事實，最新可答、最早回答「不知道/已省略」）。
AC-010-05: 無任何 session 的目錄執行 `ommd --continue --print "hi"` → stderr `no recent session to continue`、exit 1；差異 cwd 間不互相續接。
AC-010-06: `ommd --resume`（無參數）非互動 → stderr 提示需提供 ID、exit 2；互動模式 → 出現清單且可選取（以 pty 測試）。
AC-010-09: 注入位置驗證：以除錯輸出或 hook 擷取實際送出的訊息陣列，確認 system prompt 之後、當前輸入之前為歷史訊息，且無插入其他區塊。
AC-010-10: （背景會話）`ommd --bg` 在背景啟動會話並打印 session ID；`ommd --bg --resume <session-id>` 在相同 ID 續接或說明副本行為（沿用 FR-010-03/04，維持原範圍）。
AC-010-11: 互動路徑：`--resume` 選單顯示 ID 前綴＋時間＋摘要，選取後進入該會話；`/resume` 選擇器與 REQ-056 顯示名稱一致（FR-056-03 聯動驗收）。
AC-010-12: 截斷以訊息組為單位：構造含 tool_use/tool_result 的歷史使預算不足，驗證 tool_result 不與 tool_use 分離（無孤立 tool_result）。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-1081/oh-my-moda/oh-my-moda/docs/requirements/backlog.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-1081/oh-my-moda/oh-my-moda/docs/requirements/backlog.md
2. Edit 同檔：old_string 從步驟 1 的 Read 輸出逐字複製 行 29-34
3. Read /home/ubuntu/Workspace/oh-my-moda-wt/develop/oh-my-moda/docs/requirements/backlog.md offset 29 limit 5
4. Edit 同檔：old_string 從步驟 3 的 Read 輸出逐字複製 1～3 行
5. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-1081/oh-my-moda/oh-my-moda && cargo check --workspace 2>&1 | tail -5，貼真實輸出
6. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-1081 && git log --oneline develop..HEAD，貼真實輸出
7. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-1081 && git diff --name-only HEAD~1 HEAD，貼真實輸出
8. Edit 同檔：old_string 從步驟 1 的 Read 輸出逐字複製 行 32（SA-010 entry）
**Notes:** 
- Branch name: SA-010-swe-1081
- Worktree path: /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-1081/oh-my-moda
- Original handoff path: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-010-merge-platform.md
- cargo check last 5 lines: 
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
- git log develop..HEAD:
bce742b SA-010: Resolve merge conflict in backlog.md by incorporating new requirements from develop and updating status based on work completed
8543dfd SA-010: Resolve merge conflict in backlog.md by incorporating new requirements from develop and updating status based on work completed
471f0c6 Update SA-010 merge-platform handoff file
d6cdcb7 Merge branch 'main' into SA-010-swe-1081
4e92dbc handoff: 自動提交 1 張交接單（pump 規則 11）
48491e7 handoff: 自動提交 4 張交接單（pump 規則 11）
1c169ad TOOLS-PARITY: ommd 0.1.0 (8a95f74) tool parity report and gap handoff
5e4893d REQ-204: update changelog to mark OQ-5 and OQ-6 as decided per PM ruling Co-Authored-By: Claude Code <noreply@anthropic.com>
e1aba1c REQ-203: apply PM rulings on OQ-1 and OQ-6, update changelog Co-Authored-By: Claude Code <noreply@anthropic.com>
5c5053b handoff: 自動提交 4 張交接單（pump 規則 11）
1bf280f REQ-176: add AC-176-13 for plan file cleanup Co-Authored-By: Claude Code <noreply@anthropic.com>
376903f OMMD-WATCH: lead 裁決撤回 SA-197 改派 moda swe；00:21 崩潰根因（推進器 UTF-8 截斷）
518ebb1 handoff: 自動提交 4 張交接單（pump 規則 11）
a926152 swe 上限 2→4、批次等待 30→10 分鐘（使用者 2026-12-06）
eab545c backlog: SA-203/SA-204 採用 SA 落地之 Lead 裁決（REQ-203/REQ-204）；註記 OQ-1/OQ-6 已由 PM 裁決
65929f0 docs(sa): REQ-203/REQ-204/REQ-176 落地 Lead 裁決（OQ 已裁決、FR-176-12 plan 檔清理）
6824ddf backlog: SA-176 採用 REQ-176 FR-176-12（plan 檔隨 cleanupPeriodDays sweep；REQ-203 OQ-5 裁決落地）
a0a87d7 backlog: 記錄 Lead 2026-12-06 裁決（SA-204/SA-203 OQ 全數裁決、SA-201 之前）
284acaa handoff: CC-ALLTOOLS——實作 Claude Code 全部工具（使用者 2026-12-06）
a7a235d handoff: 自動提交 4 張交接單（pump 規則 11）
bbe691f backlog: 登錄 SA-204（REQ-204 內建工具預設停用）
25b83b7 docs(sa): 新增 REQ-204（內建工具預設停用、--tools 沿用 CC 語意；修訂 REQ-202 FR-202-01/02）
81d4bd2 pump 規則 9：qa 報告判定排除 ommd-watch.md（避免監控紀錄 commit 誤關 qa tab）
6a576aa OMMD-WATCH: ommd 崩潰（stream did not contain valid UTF-8）
919f446 handoff: TOOLS-PARITY-qa（專用工具對齊 Claude Code 測試，使用者 2026-12-06）
34f91de backlog: BUILTIN-TOOLS-OFF 參數裁決——沿用 Claude Code --tools
c5a6ef4 backlog: 登錄 REQ-203（plan mode）與 BUILTIN-TOOLS-OFF；裁決排序
1c4a408 handoff: BUILTIN-TOOLS-OFF 使用者裁決沿用 --tools
1c1c8a0 OMMD-WATCH: 00:19 ommd 閒置 9 分鐘，SA-197 零進度逾 70 分鐘
c5b6870 handoff: BUILTIN-TOOLS-OFF 補 Claude Code --tools 機制
2b11be7 handoff: 自動提交 3 張交接單（pump 規則 11）
d3304cb accept: SA-010 ACCEPTANCE FAIL（AC-010-02）→ Redo
5929d1c docs(sa): 新增 REQ-203（plan mode 差距分析：EnterPlanMode／ExitPlanMode／plan 檔案／審批切換）
- Changed files: 
  docs/requirements/backlog.md
  oh-my-moda/docs/requirements/backlog.md
- Changes: Resolved merge conflict by incorporating newer entries from develop (SA-200, SA-204, SA-202, SA-203, CC-ALLTOOLS, SA-201) and updated SA-010 status from Redo to In Progress to reflect ongoing work to fix the --resume not-a-uuid issue (AC-010-02 requires exit 2 for format errors, not exit 1).
