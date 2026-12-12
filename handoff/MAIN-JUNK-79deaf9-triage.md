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
**AGENTS.md:** hash=18263396104f2a51c4732fefc4571c7c8e66b1bceb7d45e1f4434a4a0eaa3e97, 行數=45
**Decision:** 需要刪除。commit 79deaf9（Merge GitHub main / PR #5 batch-20261207-1140 舊版，使用者裁決接受）將 11 個巢狀／備份檔案併入 main：oh-my-moda/handoff/（D-023-merge-platform.md、FIX-CI-MAIN-001-merge-platform.md、SA-011-merge-platform.md、SA-204-merge-platform.md，正本在根目錄 handoff/）與 oh-my-moda/oh-my-moda/ 下的 .rs 與 docs（cli_session_store.rs、tool_render.rs、main.rs、SA-049/SA-063/SA-061 等）。這些檔案不屬於任何 crate、不會被編譯，屬 main 被非批次變動。merge-guard.sh 已於 commit 2ce2af2b (SA-011) 修復，能正確偵測 crates/ 外的 .rs 並 GUARD FAIL，防止未來再發生。現有 11 個殘留檔案仍需從 main 刪除。
**派給誰:** swe-N（從 main 開分支，git rm 上述 11 個巢狀殘留檔案並 commit，走批次合入；swe 名額滿時排隊，擋部署者優先）
**不需修:** 否（需從 main 刪除 11 個巢狀殘留檔案）
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-JUNK-79deaf9-triage.md
**預計驗證方式:** 
- 確認 `git ls-files | grep -E '^oh-my-moda/oh-my-moda/|^oh-my-moda/handoff/'` 無輸出（巢狀殘留已刪除），
- 確認 merge-guard.sh 對新分支可正確偵測 crates/ 外的 .rs（GUARD FAIL），
- 確認刪除分支經批次合入 main 後 main 建構仍正常，
