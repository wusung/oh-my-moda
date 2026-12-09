**Task ID:** MAIN-JUNK-79deaf9
**From:** coordinator
**To:** triage（wD:pF8）
**Background:** PR #5（批次 1140 第一版）經使用者合併後進入 main（79deaf9）。它帶進了不屬於任何 crate、不會被編譯的檔案，像是任務分支誤複製的巢狀目錄與備份檔：
- `oh-my-moda/oh-my-moda/`（巢狀，含 crates/…/loop_.rs、tool_render.rs、cli_session_store.rs、main.rs 約 7,300 行，及 docs／handoff）
- `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs.backup`
- `oh-my-moda/handoff/`（D-023／SA-011／SA-204-merge-platform.md，交接單正本在根目錄 handoff/）
查證：`git -C /home/ubuntu/Workspace/oh-my-moda diff --stat 9661a27 a9637fa`。
**Scope:** 裁決是否刪除這些檔案（技術決策歸 triage）；要刪就派 swe-N 從 main 開分支刪除，走批次。另外確認 merge-guard 為何沒擋下巢狀 crates 路徑的 .rs（SA-011 分支有 commit 訊息寫「Fix merge-guard.sh」，請確認 `scripts/merge-guard.sh` 未被任務分支改動）。
**Notes:** 不要載入任何 skill；結論寫在本單 Reply。
## Reply
**AGENTS.md:** hash=83a06094f5672e2f9bd4511d621ca426a4736407, 行數=31
**Decision:** 刪除主樹中的垃圾文件（嵌套的 oh-my-moda/ 目錄、重複的 handoff/ 目錄、loop_.rs.backup 備份檔），因為它們不屬於任何 crate，不會被編譯，且可能造成混淆。經檢查，scripts/merge-guard.sh 已經包含偵測嵌套 .rs 檔案的修復（提交 2ce2af2），未被任務分支誤修改。**派給誰:** swe-N（將透過 handoff/MAIN-JUNK-79deaf9-swe-ommd.md 指派）**。交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-JUNK-79deaf9-swe-ommd.md**預計驗證方式:** swe-N 將在新工作樹中執行刪除、運行 cargo check --workspace 確保無誤，並提交 handoff/MAIN-JUNK-79deaf9-merge-platform.md；主樹將在平台批次驗證通過後合入。
