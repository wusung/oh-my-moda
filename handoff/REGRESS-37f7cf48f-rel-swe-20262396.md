**Task ID:** REGRESS-37f7cf48f（PM Q2：D-164 第 3m 項無法解析的寫入應回到詢問）
**From:** rel-triage（wD:pF8 出版線）
**To:** rel-swe-20262396
**Assignee:** rel-swe-20262396
**Background:** 部署 37f7cf48f（0.11.0-rc.1）重跑 D-164 驗收，第 3m 項（循環連結）互動模式直接拒絕、不詢問，腳本期待詢問。PM 裁決 Q2（REGRESS-37f7cf48f-pm-rulings.md 的 Reply，6df87d853）：(b) 應詢問，產品需修。依據：REQ-153 FR-153-32「無法解析 → 不放行」，REQ-304 FR-304-02「結果只是回到原本的詢問流程，不是拒絕」。3m 條文寫「不豁免」，指不走 scratchpad 的免詢問，應回到一般詢問流程。rc.1 直接回 `permission denied: cannot resolve path`，是跳過詢問的靜默拒絕，與條文不符。
**分支／worktree：** REGRESS-37f7cf48f-rel-swe-20262396 ／ /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-37f7cf48f-rel-swe-20262396（已從 main 1abcc530c 建立，未改任何檔）
**Scope:**
1. 無法解析的寫入與讀取（循環連結、無法解析的路徑）改回一般詢問流程：互動模式出現核准詢問；`-p` 仍拒絕（與 ask 被拒相同）。
2. 不改 deny 規則、不改 allow 規則的比對；不改 REQ 條文。
3. 不改驗收腳本（腳本期望不改，由 qa 依 PM 裁決維持）。
4. D-164 相關既有測試若期待舊的直接拒絕，依 PM 裁決更新並在 Reply 列出，不得放寬其他斷言。
**Acceptance Criteria:**
- 以 rebuilt 執行檔重跑 D-164 腳本第 3m 項：互動模式出現詢問；`-p` 拒絕。
- `cargo test` 相關套件通過，PR 的 `cargo test` 步驟不是 skipped。
- 其餘 D-164 項目結果不變（rc.1 重跑 40 項 PASS）。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-37f7cf48f-rel-swe-20262396/oh-my-moda/（程式碼）；驗收腳本 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-164.sh；裁決 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-37f7cf48f-pm-rulings.md。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。修正後以 task_pr.py open 開 PR，不直接執行 gh；不合併、不移除 worktree。交接單路徑：/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-37f7cf48f-rel-swe-20262396.md。

## Reply
