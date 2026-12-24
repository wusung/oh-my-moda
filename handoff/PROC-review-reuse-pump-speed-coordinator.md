# PROC-review-reuse-pump-speed：併 main 沿用審查判定＋推進器加速

**Assignee:** coordinator（`2` 分頁）
**來源：** 使用者 2026-12-24（chat 分頁）：「先做沿用判定和推進器加速」。
兩項分開開 PR（pr/ 分支），照現行流程審查合併。改流程時同一個 PR 更新對應的 reference 檔。

## 1. 併入 main 後沿用原 PASS 判定
只有下列條件**全部**成立才沿用，任一項不成立或查詢失敗就照現行重審（fail closed）：
1. 原判定是 PASS（FAIL 不沿用），且成立於本 PR 的某個舊 head。
2. 舊 head 是新 head 的祖先；兩者之間只有「把 main 併進分支」的合併 commit（合併的另一親代在 origin/main 上），沒有其他自寫 commit。
3. 每個合併 commit 與 git 自動合併結果完全相同（用 `git merge-tree --write-tree` 重算後比 tree）；有解衝突或順手改檔就重審。
4. 原判定沒有列出附帶條件（例如「合併前須處理」）。
- CI 照常要在新 head 上重跑並通過，只省審查。
- 敏感路徑由使用者合併的規則不變。
- 沿用時在 review 單與 patrol.log 記一行：舊 head、新 head、沿用理由。
- 測試：乾淨合併 → 沿用；解過衝突、合併中夾帶改動、另有新 commit、舊判定 FAIL、force push 改寫歷史 → 各自重審。每個反例拿掉對應判斷時測試要失敗。

## 2. 推進器單輪 < 120 秒
- 現況：2026-12-24 18:41～20:21 六輪為 303～484 秒（b0cd435fc 加速後，原本中位數約 617 秒）。
- 依 docs/coordination/pump-timing.log 找目前最慢的規則，先量子行程次數再改；行為不變，PR 附前後耗時。
- 事件觸發的審查快速路徑（review_next.py）不受影響。

## Reply

**Received（coordinator 2026-12-24 20:38:48）：** 接手，分兩張 PR 派背景 agent 實作：PR-A（併 main 沿用 PASS 判定，fail closed，四條件＋反例測試）、PR-B（推進器單輪 < 120 秒，依 pump-timing.log 找最慢規則，行為不變，附前後耗時）。完成後審 POLICY、衝突標記並寫 Done。

**Done（coordinator ）：** PR #793（pr/review-reuse，head 8383487475）已開，POLICY auto、無衝突標記。併 main 沿用 PASS：review_reuse.py 四條件（PASS 且成立、舊 head 為祖先、合併 commit 限定 origin/main 一側且 tree 等於 merge-tree 重算、無附帶條件）＋fetch 失敗即重審；沿用寫「沿用判定」行並保存 PASS、patrol.log 一行。12 項測試；每條檢查拿掉都有對應反例失敗（冗餘的 rc 行與 PASS 讀出單獨拿掉不失敗，已說明）。PR-B（推進器 120 秒）另派，進行中。待 review／CI 與合併後寫最終結案。

**進度（coordinator 2026-12-24 21:21:48）：** #793 CI NEWFAIL：失敗的是 ommd 的 Rust 測試 d226_sandbox_links::repeated_swaps_never_reach_another_session（斷言 !registry.exists()，背景迴圈換連結與收尾競態），不是本 PR 的改動（本 PR 只動 review_reuse.py／review_start.py 與文件，無 Rust）。同 head 的 CI 重跑只重跑失敗的 job（run 51589535698）。main 上 b0580b5ed 的 CI 綠燈；此測試為既有競態，應另開單給 triage 處理（未修改 Rust 測試）。重跑結果出來後再判。

**進度（coordinator 2026-12-24 21:24:31）：** PR #794（pr/pump-120s，head dd31a1112）已開：規則 6 批次呼叫 deploy_contains（逐行結果與逐 ID 相同），量測規則 6 區段 192／132／181 s → 71／53／40 s，決策逐行相同（pump_bench --compare）。**整輪 < 120 秒未達成**：非規則 6 約 110 秒，估計整輪 150～180 秒（load 22～28）；剩 10、1、16、3e、1e 依賴即時 gh／herdr／release，沙盒無法安全量測，未動。需另開下一張單處理這些規則。

**進度（coordinator 2026-12-24 21:30:06）：** #794 與 main 衝突（scripts.md）：以 diff3 合併，已核對合併結果等於 main 加本 PR 的新增列（無遺失），重推後 POLICY auto、無衝突標記；lint、module_lint、doc-refs 334、deploy_contains／pump_rule6／pump_bench 測試與 pump-blocker 145 OK。

**進度（coordinator 2026-12-24 21:41:14）：** #793 review FAIL 三項已修，重推 head 155133a54：測試親代改為舊 head（驗到 _merge_ok 計數檢查，拿掉該檢查測試失敗已證明）；測試註解與程式對齊（m1 = origin/main）；scripts.md 補 REVIEW REUSED 輸出與 review_reuse.py 列。POLICY auto、無衝突標記。等新 review。

**進度（coordinator 2026-12-24 22:13:06）：** #794 CI scripts-e2e 失敗三處修正後重推：test_deploy_contains_batch 的 sys.path.insert 改 append（test_pr_policy 禁止）；pump_bench 在 CI checkout 無 docs/ 時不崩；test_deploy_slots 取規則 6 的逐 ID fallback 段（批次後結構）。全量 unittest 先前只剩此一項 ERROR，已修後單跑 OK。
