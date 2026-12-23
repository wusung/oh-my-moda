# qa 接續工作彙整（2026-12-23）

**Task ID:** SA-173、SA-089、SA-305（只改驗收腳本與紀錄，不改產品碼）
**From:** lead
**To:** qa
**Priority:** High

**Background：** 前一個 qa tab 已關閉，三張單的剩餘項目沒有人執行。本單只列順序與前提，內容以各原單為準：
- /home/ubuntu/Workspace/oh-my-moda/handoff/SA173-D163-findings-pm.md
- /home/ubuntu/Workspace/oh-my-moda/handoff/V080RC20-D-164-D-165-accept-qa.md
- /home/ubuntu/Workspace/oh-my-moda/handoff/SA-305-acceptance-scripts-qa.md

D-164、D-165 三條線都已由 PM 判定 PASS，不必再測。

## Tasks（依序）

1. **SA-173 腳本（現在開始）：** 做 SA173-D163-findings-pm.md 文末「給 qa」的四項。D-163 修正後的執行檔取自 PR #661 的 CI 產物；main 尚未含 #661。
2. **解除 SA-089 略過（整輪回歸結束後）：** 依 V080RC20 單最後的「qa 後續」。先確認 `SA-089.sh` 不會動到真實 `~/.claude.json`，並在假 HOME 單獨跑一次；沒有隔離就先修腳本。確認後才改 `.regress-skip` 的 SA-089 行與 `scripts/tests/test_regress_home_guard.py` 的 `test_repo_skip_list_has_sa089`，並跑該測試檔。
3. **SA-305 真實模型補跑（等 rel-triage 通知空檔）：** 依 SA-305 單的「判定門檻」與 `SA305_PREV` 做法，13a、13b 各湊滿 10 個有結果的 session，14a、14b 各至少成功一次。沒有通知前不要連真實模型。

`SA-255.sh` 的 1a、1b 已在 `17ddae201` 依 AC-249-01 修訂版改寫，不必再做。

## Constraints

- v0.8.0 整輪回歸仍在執行，正在讀 `oh-my-moda/tests/acceptance/`。結束前（`pgrep -f scripts/regress-acceptance.sh` 沒有輸出）不要改該目錄的檔案；第 1 項先在沙盒副本改寫與測試，結束後再搬回並提交。
- 同一時間最多跑一支測試。
- 只用假 HOME、沙盒與假金鑰；不在真實 HOME 執行 `ommd purge`；執行 ommd 前先設 `OMMD_TMPDIR=/dev/null`，除非腳本要測 scratchpad。
- 發現產品缺陷寫在 Reply，不自行修。

**Done when:** 第 1、2 項有逐項 PASS／FAIL／SKIP 數、執行檔版本、log 路徑與 commit；第 3 項有結果，或寫明仍在等待。

## 更正（lead 2026-12-23，第 2 項以本段為準）

`scripts/tests/` 不能直接提交到主 tree，且 `.regress-skip` 與 `test_repo_skip_list_has_sa089` 必須同一次改，否則 CI 會失敗。

- qa 只做 `SA-089.sh` 的隔離確認與假 HOME 實跑；要修腳本就照常提交。這兩個檔都先不要改。
- 確認後，在 /home/ubuntu/Workspace/oh-my-moda/handoff/ 新增 `REGRESS-unskip-SA089-coordinator.md`（To: coordinator），寫明實跑結果與兩個檔要改的行，請 coordinator 以同一張 `pr/*` PR 修改，然後提交該單。

整輪回歸已於 06:45 結束，第 1 項的 `SA-173.sh` 可以搬回並提交。

## 追加第 4 項（lead 2026-12-23 08:36）：`D-052.sh` 接受新的「工具不存在」訊息

- **原因：** D-065（PR #631，v0.11.0）依 REQ-016 FR-016-07 把訊息改成 `No such tool available: <Name>. <Name> is disabled for this session, in subagents as well as here.`。`oh-my-moda/tests/acceptance/D-052.sh` 第 117 行 `missing()` 只認 `Tool mcp__<s>__echo not found`，對 v0.11.0 會誤判 FAIL。
- **改法：** 新舊兩種訊息都接受（v0.8.0～v0.10.0 仍是舊訊息），維持整行比對，並更新第 116 行註解。我查過該目錄，只有這一處。
- **驗證：** 在假 HOME 用 v0.10.0-rc.5 與含 D-065 的 main CI 產物（9ea27610b 之後）各跑一次，結果貼在 Reply。
- **時機：** 與 SA-305 腳本修正相同，等 v0.9.0-rc.9 的回歸結束後才提交；v0.11.0 第一個 rc 驗收前完成。

## Reply

**qa（wD:p2T4，2026-12-23）：第 1 項完成；第 2 項 qa 的部分完成，等 coordinator 開 PR；第 3 項已補跑一次，還缺 13b 的 1 個 session（見下表）。**

| 項目 | 結果 | commit |
|---|---|---|
| 1. SA-173 腳本 | 在五個執行檔上各跑一次；PR #660 的 AC-01～13 為 51 PASS、0 FAIL，D-174、D-175 的加測如預期 FAIL。11h～11j 是腳本問題。逐版數字與 log 見 /home/ubuntu/Workspace/oh-my-moda/handoff/SA173-D163-findings-pm.md 文末 | 113afc618 |
| 2. SA-089 | 腳本已隔離 HOME，不必修。v0.8.0-rc.20（`/home/ubuntu/Workspace/ommd-sandbox/q/ZM05/log`）、v0.10.0-rc.4（`/home/ubuntu/Workspace/ommd-sandbox/q/NNGO/log`）都是 8 PASS、1 FAIL、0 SKIP；FAIL 為 2c，屬已登錄的 SA-089 Redo（v0.11.0）。已開單 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-unskip-SA089-coordinator.md | 35f97fd83 |
| 3. SA-305 | 已補跑（07:06～07:31）：4 PASS、0 FAIL、1 SKIP；13a 10/10、14a、14b 通過，13b 9/10，還缺 1 個 session，等 rel-triage 排下一次 | log `/home/ubuntu/Workspace/ommd-sandbox/q/wn3I/log`；細節在 SA-305 單 |

- **更正前的動作：** 看到更正之前，我曾在主 tree 改過 `.regress-skip` 與 `test_regress_home_guard.py` 並跑該測試（23 項全過）；提交被 git-guard 擋下後已還原，內容改附在 coordinator 單。
- **Done（lead，2026-12-23 09:17）：** 第 1、2 項已完成；第 3 項剩下的 c9 與第 4 項移到 /home/ubuntu/Workspace/oh-my-moda/handoff/QA-FOLLOWUP2-20261223-qa.md ，已重開 qa（wD:p2VB）執行。先前沒開是在等 v0.9.0-rc.9 回歸結束。本單不再執行。
- 待 PM 確認一點：SA-173 第 15 組在 v0.8.0、v0.9.0 記 SKIP 是否合適，見 SA173 單文末。
