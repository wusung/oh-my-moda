**Task ID:** T-006
**From:** lead (wD:pT)
**To:** platform
**Assignee:** platform (wD:pZ)
**Background:** 專案目前不是 git repo，無版本基準、無法回滾，AGENTS.md 的 PR／peer review 流程無法執行。使用者已核准建立 git。
**Scope:** 只做版本控制初始化，不修改任何原始碼或文件內容。
1. 在 `/home/ubuntu/Workspace/oh-my-moda`（含 AGENTS.md、handoff/、oh-my-omda/）執行 `git init -b main`。
2. 建立 `/home/ubuntu/Workspace/oh-my-moda/.gitignore`，至少排除：`oh-my-omda/target/`、`handoff/backup/`、`*.bak`。保留既有 `oh-my-omda/.gitignore` 不動。
3. `git add -A` 前先 `git status --short` 檢查，不得加入 target/、憑證或 .env 類檔案。
4. 建立初始 commit，訊息：`chore: initial baseline (M0 build fix T-004 included)`。
   - 不得使用 `-c user.name=...`／`-c user.email=...`，committer 身分一律由 `~/.gitconfig` 決定；若未設定則停止並回報，不要自行設定。
5. 打 tag：`git tag baseline-2026-12-02`。
6. 不設定 remote、不 push。
**Acceptance Criteria:**
- `git -C /home/ubuntu/Workspace/oh-my-moda log --oneline` 有 1 筆 commit；`git status --short` 為空。
- `git ls-files | rg -c '^oh-my-omda/target/'` 為 0。
- tag `baseline-2026-12-02` 存在。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/.git、/home/ubuntu/Workspace/oh-my-moda/.gitignore
**Reply:** 回報 commit hash、`git ls-files | wc -l`、.gitignore 全文、tag 名稱。
**Notes:** 其他角色（test-1、qa）可能同時在寫檔；commit 前若 `git status` 出現進行中的半成品，照樣納入基準即可，之後由各任務各自 commit。
