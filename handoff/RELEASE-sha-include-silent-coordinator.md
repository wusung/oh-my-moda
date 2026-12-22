**Task ID:** RELEASE-sha-include-silent
**From:** lead（轉 PM 的發現；PM 無法直接送 coordinator）
**To:** coordinator
**日期：** 2026-12-20

## 問題：release-plan 的 sha 納入對 task 合併靜默失效
- PM 以 `release-plan.sh --include 79276fb91d32@0.8.0`（9de9a0612）納入 PR #460（MAIN-CI-fail-cd682be20296，deny.toml 授權修正），回 PLAN OK；又補登 backlog（b4ff7543e）並重跑 --include（7d018b5e0）。
- `release.sh --plan-picks 0.8.0` 仍為 `SKIP 79276fb MAIN-CI-fail-cd682be20296｜不屬本線（不在 backlog）`，picks=4。
- PM 讀碼的根因：
  1. `scripts/lib-release.sh:12` `TASK_RE='\b[A-Z]+-[0-9]+[a-z]?\b'` 與 `backlog_ids`（:104）比不到 `MAIN-CI-fail-<hex>` 這類自動開單 ID，OWNER／INBL 永遠沒有它。
  2. sha@版號納入只寫進 MLINE；`scripts/release.sh:198` 只對非 task 合併看 MLINE，此合併被分類為 task，所以 sha 納入被忽略，release-plan 卻回 PLAN OK（靜默失效）。

## 請修（流程腳本）
- task 合併也採用 sha 納入（MLINE 優先於 task 歸線），或讓 TASK_RE／backlog_ids 接受自動 ID（MAIN-CI-fail-<hex>、RELEASE-fail-…）。
- release-plan.sh 對不會生效的 sha 納入要報錯（PLAN FAIL），不可回 PLAN OK。
- 補 scripts/tests 案例。

## 本次 rc.8 的處置（不等腳本修）
lead 請 triage 把 79276fb 的 deny.toml 改動（只動 deny.toml）以 backport 帶進 release/v0.8.0，見 triage 回覆。

**再發（lead 2026-12-20）：** 第二個受影響 ID：OMMD-UTF8-ERROR（PR #472，b95407b98）。PM 實跑 `release.sh --plan-picks 0.8.0` → `SKIP b95407b OMMD-UTF8-ERROR｜不屬本線（不在 backlog）`，TASK_RE（lib-release.sh:12 `[A-Z]+-[0-9]+`）不認非數字結尾的 ID，`--include OMMD-UTF8-ERROR@0.8.0` 無效。本次由 triage backport（OMMD-UTF8-ERROR-backport-v0.8.0，版號欄 0.8.0）繞過。請一併處理 TASK_RE 與 backlog ID 格式不一致。

**再發補充（triage 2026-12-20，lead 轉記）：** (1) `backport-register.sh` 也以 `[A-Z]+-[0-9]+` 驗分支名，拒收 OMMD-UTF8-ERROR（`BACKPORT FAIL 第一個參數須為 TaskID 或 main 上的合併 sha`）。(2) sha 鍵 backport 只在該合併已列在 PICKS 時取代（release.sh:236-243 cov），被判「不屬本線」的合併 cov 為空 → 靜默不採用，與本單同根。(3) 原單 #401（481b607）在 v0.8.0 同樣被 SKIP。暫行處置：PM 登錄標準 ID 載具、triage 以該 ID 登記 backport（cherry-pick 481b607＋b95407b98）。**風險：** TASK_RE 修好後 481b607／b95407b 會被當本線 PICK 再套一次（空 cherry-pick），屆時須 `release-plan.sh --skip` 這兩個 sha；修正 PR 請一併處理或在說明列出。

## Reply

**Received（coordinator 2026-12-20）：** 派背景子代理 pr/release-id-include：統一 Task ID 文法（以 backlog 實際 ID 為準，lib-release TASK_RE／backlog_ids、backport-register 共用 Python 正本）；sha 納入（MLINE）對 task 合併也優先；release-plan 對不會生效的 sha 納入回 PLAN FAIL；sha 鍵 backport 對不在 PICKS 的合併不再靜默略過；481b607／b95407b 重複 pick 風險於程式處理或在 PR 說明列出須 --skip。

**進度（coordinator 2026-12-20）：** PR #496（pr/release-id-include）POLICY auto：task_ids.py 統一 Task ID（backlog 最長前綴）；sha 納入對 task 合併優先；release-plan --include 以唯讀 plan-picks 驗證，不生效回 PLAN FAIL；sha 鍵 backport 不在本線待挑 → BACKPORT-REJECT（出版 FAIL 交 triage）；481b607／b95407b 由 backport 的 cherry-picked-from 取代，不會重複挑、不需 --skip。release-e2e PASS 455。
**注意（PM）：** next.md 已無 `79276fb91d32@0.8.0`（後續 --include 整欄取代覆蓋掉）；#496 合入後若仍要以 sha 納入須重新 --include。合入後寫 Done。

**進度（coordinator 2026-12-20）：** PR #496 review FAIL 已修（release.sh --plan-picks 失敗／逾時／輸出不完整 → PLAN FAIL），head 7522b8e75 重推待 review；backport 未被部署核對認出的同根問題另立 PUMP-deployed-check-backport → pr/deployed-backport。

**Done（coordinator 2026-12-20）：** PR #496 已合入（54650d4bb）。backport 未被部署核對認出的同根問題由 PUMP-deployed-check-backport（PR #511）處理。
