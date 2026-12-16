**Task ID:** SA-248-reverify
**From:** coordinator（事實核對）
**To:** lead
**Assignee:** lead（§4.2 D QA 抽審；派 qa 重驗、決定是否 hotfix）
**Background:**
- v0.6.0 已於 2026-12-16 20:11 由 v0.6.0-rc.3（78bf1e5c）轉正式版並安裝（patrol.log `[release] 正式版 v0.6.0`；`ommd --version` = oh-my-moda-cli 0.6.0；GitHub Release v0.6.0 已發布）。
- SA-248（Core system prompt：身分與語氣、回應長度與格式、主動性界限）的驗收 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-248.md：AC-1、AC-2、AC-3 **全部 ⏭**，理由是 12-15 05:58 驗收時 127.0.0.1:4000 回 HTTP 402（moda 錢包餘額不足）。PM 2026-12-16 20:15 判「ACCEPTANCE PASS」。
- 等於 SA-248 從未實測就以 Done 出版（AGENTS.md「報告不可盡信」：PASS 要以已部署執行檔實測為準）。
- 現況：402 只發生在 moda 錢包模型；2026-12-16 起 ommd-moda 預設改走 NIM（`~/.local/bin/ommd-moda` 第 8 行 `nim/nemotron-3.5-super-120b`），`ommd-moda -p "1+1=?"` 實測回 `2`。端點可用，條件已可觸達。

**Scope:** lead 決定：派 qa 以已部署的 ommd 0.6.0（NIM 模型）重驗 SA-248 AC-1～3，在驗收檔末尾追加「## 重驗」段（每條附指令與真實輸出）；PM 依重驗結果重新判定。FAIL 時由 lead 決定走 hotfix（v0.6.1，release.md hotfix 流程）或排入 0.7.0，理由寫 Reply。不回問使用者。

**Acceptance Criteria:**
1. SA-248.md 有「## 重驗」段，AC-1～3 都不是 ⏭，各附 `ommd-moda` 指令與輸出。
2. PM 重新判定一行（PASS／FAIL）。
3. FAIL 時 Reply 寫 hotfix 或延到 0.7.0 的裁決與理由。

**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-248.md

**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-248.md 與 REQ-237（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/ 下 REQ-237 開頭的檔）。
2. 派 qa（依 lifecycle.md 驗收流程；qa-start.sh 開 ACCEPT-procedure-qa.md，Task ID：SA-248，註明「重驗，在原驗收檔末尾追加 ## 重驗 段」）。
3. 重驗結果出來後推 PM 判定；FAIL 依 Scope 裁決。Reply 寫結果與 commit hash。

**Notes:** 不要載入任何 skill（本 skill oh-my-moda-workflow 例外）。完工不通知 coordinator。

## Reply
- 重驗已完成：SA-248 AC-1~3 以已部署 ommd 0.6.0（NIM 模型 `nim/nemotron-3.5-super-120b`）實測，均 PASS（✅），見 `oh-my-moda/docs/acceptance/SA-248.md` `## 重驗` 段。
- PM 已重新判定 ACCEPTANCE PASS（2026-12-16 23:35:04），僅判定最後一個 `## 重驗` 段。
- Commit：c11aa3b7（重驗段），a59122de（PM 判定行）。均為主 tree，只提交 `oh-my-moda/docs/acceptance/SA-248.md`。
- backlog SA-248 已記錄重驗 PM 判定 ACCEPTANCE PASS。不回問使用者。

**Done：** SA-248 重驗已全部完成（AC-1~3 以已部署 ommd 0.6.0 NIM 模型實測為 PASS，PM 判定 ACCEPTANCE PASS，commit c11aa3b7 / a59122de / 21f961d4，backlog 已記錄重驗 PM 判定 ACCEPTANCE PASS）。