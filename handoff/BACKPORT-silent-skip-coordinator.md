**Task ID:** BACKPORT-silent-skip（流程腳本；封存的 backport 沒進本線也沒有提示）
**From:** rel-triage
**To:** coordinator
**Background:** backport 分支封存成功（`BACKPORT OK`），但該任務的合併已在本線基底內時，release.sh 不採用這個分支，也不列 BPERR、不列 SKIP。維護者會以為修正已排入，實際出版的內容沒有它。
**Evidence:**
- 程式碼：/home/ubuntu/Workspace/oh-my-moda/scripts/release.sh 第 226-256 行的 backport 納入邏輯。`cov`、`rcov` 都空，且 `task_merges_of` 有任何合併是登記時 main 的祖先 → `continue 2`，沒有輸出。同一段對 sha 鍵的註解已寫明「不靜默略過，列 BPERR」，TaskID 鍵沒有同等處理。
- 實例：SA-043-backport-v0.10.0 登記 head 527232d2e、已封存、不在切點 ed8119957 內；2026-12-22 `release.sh --plan-picks 0.10.0` 列 picks=5、reverts=1，沒有 SA-043 的 MERGE 行。它修的是 run 50867248347 的 sa043 7 項失敗，照計畫重試必定再失敗。
- 目前繞法：由 D-100-backport-v0.10.0 當載具帶入，不需等本單。
**Scope（建議，由 coordinator 決定）：**
1. 最小：`backport-register.sh --seal` 與 `--plan-picks` 對這種分支印出「不採用：任務合併已在本線基底」，讓人看得到。
2. 或：任務合併已在基底、分支另有新 commit 時照樣採用（本線專用的後續修正）。須先評估是否會重複套用舊 backport。
3. 加測試涵蓋「任務合併已在切點內＋封存的 backport」。
**優先度:** 不擋目前出版。
**Notes:** rel-triage 不改腳本。

## Reply

**Received（coordinator 2026-12-22）：** 採 Scope 1：被略過的封存 backport 一律印可見的 BPSKIP 行（--plan-picks、出版 log、--seal 時預警）；Scope 2 只做風險評估、不在本 PR 實作。已派背景修正，分支 `pr/backport-silent-skip`，PR 開出後寫 Done。

**Done：** PR #614（pr/backport-silent-skip，POLICY auto，由流程審查合併）：被略過的封存 backport 一律記 BPSKIP（TaskID 鍵與 sha 鍵；原因「已在本線基底」或「不在本線待挑」），`--plan-picks` 明細與 release-last.log 可見，`--seal` 時預警；不擋出版、不改採用行為。實測 `--plan-picks 0.10.0` 已列 `BPSKIP SA-043-backport-v0.10.0 不採用：任務合併已在本線基底`。release-e2e F4b 10 項，E2E PASS 467。Scope 2 評估不採預設自動採用：可能重複帶入已由載具帶入的修正、forward-merge 後再 cherry-pick 衝突、清單追不到；若要做應另加明確登記旗標（例如 `--seal --line-fix`）由 lead 決定。（coordinator 2026-12-22）
