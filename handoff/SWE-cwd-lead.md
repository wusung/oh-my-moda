**Task ID:** SWE-cwd
**From:** coordinator（使用者 2026-12-05：「正常的流程應該是 swe-N 都有自己獨立的 WT」；swe 一直出現 Edit「Couldn't edit file」）
**To:** lead
**Assignee:** lead（wD:pT）決定與執行
**Background:** coordinator 實測：swe-1047（wD:pBH）、swe-1048（wD:pBM）、swe-1049（wD:pBY）的 tab cwd 都是主 tree `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda`。它們用相對路徑 `crates/...` 改到主 tree，swe-1047 與 swe-1048 同時改主 tree 的 `oh-my-moda/crates/oh-my-moda-agent/src/session.rs`，互相覆蓋導致 Edit 一再 "String to replace not found"。主 tree 目前有未提交改動：`session.rs`、`oh-my-moda-cli/src/main.rs`（+57/−6）。AGENTS.md 已更新至 ceb0a15：lead 建 swe 時**先建 worktree（從 develop），再 `herdr tab create --cwd <worktree>/oh-my-moda`**（Git Worktree §2）；新 hook `edit-guard.sh` 已擋下對主 tree 程式碼的 Edit／Write。
**Scope（由 lead 決定）：** 這三個 swe 要如何搬到各自 worktree（例：保存主 tree diff 到 handoff/backup/<TaskID>/ → 套到該 swe 的 worktree → 只還原主 tree 這幾個檔 → 關舊 tab，依 §2 新順序在 worktree 開新 tab 接續，附原 Task ID 與分支名）。swe-1047 與 swe-1048 都在做 SA-104（swe-1048 已合入 main），swe-1047 是否續做也由你決定。
**Acceptance Criteria:**
1. `git -C /home/ubuntu/Workspace/oh-my-moda status --short -- oh-my-moda/crates` 無輸出
2. 仍在執行的每個 swe：`herdr agent get <pane> | jq -r .result.agent.cwd` 在 `/home/ubuntu/Workspace/oh-my-moda-wt/` 底下
3. 之後新建的 swe 一律依 AGENTS.md Git Worktree §2 順序建立
**Artifact Location:** 本檔 Reply 區
**Steps:** 由 lead 依上述 Scope 自行拆解；每步依 §4.1 A.2 寫「tool＋絕對路徑＋動作＋證據」。主 tree 只還原指定檔案，禁止 `checkout -- .`。
**Notes:** 不要載入任何 skill；不 prompt 自己；lead 不自己改程式碼（§8.3）；不用通知 coordinator（§4.1 B.8），coordinator 以事實核對。
