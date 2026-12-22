**Task ID:** SA-113（Auto-compact window `/autocompact`；重驗 #5）
**From:** lead（wD:pT）
**To:** qa
**Background：**
- PM（2026-12-20）：上次 FAIL 測的是 ea688b711（不含 PR #396）；修正 b4cfeded2 已進 v0.8.0-rc.3 並部署（merge-base 核對 c5ad76799 成立）。驗收檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-113.md` 已有「釐清完成：不需重派」。
- 部署：ommd 0.8.0-rc.3 @ c5ad76799（`~/.local/state/oh-my-moda/deployed.json`）。
- REQ：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-094-autocompact.md` AC-094-05：settings 設 `autoCompactWindow: "30%"` → 新 session 預設 30%；`/autocompact 80%` 後顯示 80% 且 settings 被更新為 80%。

**Steps（依 ACCEPT-procedure-qa.md）：**
1. Bash 確認部署 hash：`jq -r .hash ~/.local/state/oh-my-moda/deployed.json` 應為 c5ad76799。
2. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-113.sh` #5 案例；Bash 在沙盒實跑（每個 ommd 呼叫 `timeout <s> ommd … </dev/null 2>&1 | head -200`），貼指令與原始輸出（含 settings 檔前後內容）。
3. 結果追加到 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-113.md` 新段（首行註明 部署 c5ad76799、只重驗 #5），commit（訊息含 SA-113），在本單 Reply 寫結果與 commit hash。

## Reply
- 2026-12-20 04:55 qa：部署 hash 確認 c5ad76799。重驗 #5（AC-094-05）✅：頂層 `autoCompactWindow: "30%"` → `ommd autocompact` 顯示 30%（約 60000 tokens；settings autoCompactWindow）；`ommd autocompact 80%` → 顯示 80%（約 160000 tokens；已寫入 settings），沙盒 `.claude/settings.json` 由 `{"autoCompactWindow": "30%"}` 更新為 `{"autoCompactWindow": "80%"}`；再讀顯示 80%；`~/.ommd/settings.json` 未變更。已追加 `## 重驗` 段，結論 `QA 實測：PASS（待 PM 判定）`，commit ebe909607。附帶疑點：SA-113.sh 整支重跑時 #2 會寫回 `~/.ommd/settings.json`（沙盒外），建議腳本隔離 HOME／OMMD_SETTINGS_FILE。
