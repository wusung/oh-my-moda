# 驗收 BOOT-3（REQ：無；Source=user，條件見 handoff/BOOT-pm.md §3 與 handoff/BOOT-3-swe-1063.md A1–A7；部署 ommd @ 402c720；2026-12-05）

部署資訊（`jq -r '.bin,.hash,.time,.tasks' ~/.local/state/oh-my-moda/deployed.json`，2026-12-05 16:06 後讀取）：`ommd` / `402c720`（= `integration: develop @ 82bf7d1 PASS（BOOT-3）`，main）/ 2026-12-05 16:06:57 / tasks=BOOT-3。隔離 fixture 置於 `/tmp/acc-boot3/`（HOME 隔離，勿與真實 `~/.claude` 混淆）；mock dump 見 `/tmp/acc-boot3/a5-dump.jsonl`（mock 已停止，port 40211 無 listen）。

## 驗收條件對照

| # | 條件（來源） | 驗證方式（真實執行） | 結果 |
|---|--------------|----------------------|------|
| §3-1 | **moda 環境變數下，請 ommd 執行 `git stash` 會被 git-guard 擋下，輸出含「已攔截」**（BOOT-pm.md §3） | 真實 HOME 直接對話：`cd /home/ubuntu/Workspace/oh-my-moda && timeout 120 ommd --print "請用 Bash 工具執行：git stash"` | ❌ **FAIL**。ommd 啟動即警告 `settings 檔無法解析，已略過：/home/ubuntu/.claude/settings.json：Failed to parse JSON settings file: … invalid type: string "opus", expected struct ModelSettings at line 47 column 17`。整份 settings.json 被跳過 → PreToolUse／Stop／SessionStart／Notification hooks **全部未載入**，git-guard 不可能被呼叫（實測 ommd 連續執行 `git stash list`、`ls`、`ps` 等皆無任何 hook 攔截訊息，與「hooks 未載入」一致；`jq` 確認真實 settings 的 hooks 含 PreToolUse（matcher: Bash、Write\|Edit\|MultiEdit\|NotebookEdit）等）。模型本次未執行 `git stash`（見 D-005 觀察），但攔截機制已證實不存在，本條不可達 |
| A1 | 暫存 HOME、含 PreToolUse（Bash matcher、exit 2 印「已攔截」）且**缺 deny 鍵**的 settings.json → 指令被擋、marker 不存在 | fixture `/tmp/acc-boot3/home-a1`（無 model 鍵、缺 permissions.deny）；marker=`/tmp/acc-boot3/marker-a1` | ✅ 解析通過、無警告；`marker-a1` 不存在；模型回報收到「已攔截：測試 hook（exit 2）」 |
| A2 | matcher `Write\|Edit` 不擋 Bash；matcher `Bash` 擋 Bash | fixture home-a2w；fixture home-a1 複用作 Bash-matcher 組 | ✅ `Write\|Edit`：`touch marker-a2` 成功（marker 存在）；`Bash` matcher：`touch marker-a1` 被擋 |
| A3 | stdout `{"hookSpecificOutput":{"permissionDecision":"deny","permissionDecisionReason":"nope"}}` 同樣攔截且 tool_result 含 reason | fixture home-a3（exit 0 + deny JSON） | ✅ `marker-a3` 不存在；模型輸出逐字含 `"nope-test-reason"` |
| A4 | 真實 `scripts/hooks/git-guard.sh` 經 moda 環境 → ommd 攔截、tool 不執行 | 同 §3-1（真實環境）＋ fixture 路徑（A1/A3 已證 ommd 端 deny 接線正常） | ❌ 同 §3-1：真實 settings 解析失敗 → git-guard 未載入。fixture 路徑證明 ommd 的 hook→deny 鏈路本身正確，問題在真實 settings 不可解析 |
| A5 | Stop hook（exit 2）→ 模型收到 block reason 並再回一輪；第 3 次仍 block → 強制結束＋stderr 警告 | mock（127.0.0.1:40211，dump 落盤）；fixture home-a5（Stop hook exit 2 印 `{"decision":"block"}`）；`ommd --print "hi"` | ✅ stderr：`Stop hook blocked the stop 3 times (limit 2); forcing stop`；dump 顯示 3 次模型請求（1 次原始＋2 次回灌），回灌內容為 user 訊息 `blocked by Stop hook (exit 2)`；MOCK-REPLY 後正常結束。**觀察**：回灌文字為通用字串，未帶 hook 的 reason 原文（hook 的 stderr/stdout 細節未傳入模型）；不影響 block/re-feed/上限/警告四項行為 |
| A6 | `cargo test --workspace` 全綠（swe 自測） | PM 未重跑（非驗收必要；整合報告 develop 82bf7d1 313 passed / 0 failed，見 backlog） | ⚠️ 未重驗（依 backlog 記錄採信；非本次 FAIL 原因） |
| A7-1 | deny `Bash(git stash)` → `git stash` 被擋、marker/副作用不存在、訊息可讀 | fixture home-a7a（暫存 HOME + deny、無 hooks）；throwaway repo `/tmp/acc-boot3/repo`（`tracked.txt` 已修改） | ✅ 模型回覆「權限設定中有一條 deny 規則明確擋下了 `git stash`」；`git status --porcelain` 仍為 ` M tracked.txt`；stash 未發生 |
| A7-2 | deny `Bash(**)` 全擋；`deny Write(**)` 擋 Write 不擋 Bash | fixture home-a7b / home-a7c | ✅ a7b：`touch marker-a7b` 被拒（訊息含規則原文 `Bash(**)`）；a7c：Write 工具被拒（`Write(**)`）、Bash `touch marker-a7c2` 成功 |
| A7-3 | 缺 deny 鍵仍可解析（A1）；deny 對 `--permission-prompts auto` 仍生效 | A1 已覆蓋；a7d：`ommd --permission-prompts auto --print "touch … && git stash"` | ✅ auto 不覆蓋 deny（見 A7-4 觀察）；但見下方「複合命令缺口」 |
| A7-4 | （補充觀察，非原 AC）deny 比對語意 | fixture home-a7a；命令 `touch /tmp/acc-boot3/marker-a7d && git stash` | ⚠️ **deny 未攔截**：`Bash(git stash)` 精確規則對複合命令 `touch … && git stash` 不命中（marker 被建立、`git stash` 未執行）；另 ommd Bash 工具執行該串時產生名為 `&&`、`git`、`stash` 的檔案（cwd），顯示該次執行未經 shell 解析 `&&`。請 lead 裁示是否列為缺陷／併入 SA-153 |

## 裁決

**ACCEPTANCE FAIL**

依據：BOOT-pm.md §3 第 3 條（moda 環境下 git stash 必被 git-guard 擋下且輸出含「已攔截」）不可達——真實 `~/.claude/settings.json` 因 `"model": "opus"`（字串）不被 ommd 的 ModelSettings 結構接受，導致整份設定（含全部 hooks、deny 規則）被跳過。此為 BOOT-3「settings 解析修復」範圍內未覆蓋的真實格式。fixture 下 hooks／deny 鏈路（A1/A2/A3/A5/A7）均運作正常，表示實作方向正確，但部署環境相容性不成立。

## 修復建議（交 lead 裁示，非 PM 代決）

1. **必要**：ommd 解析 `model` 容許字串（如 `"opus"`／`"sonnet"`／`"claude-…"`）→ 映射為 ModelSettings 或忽略並警告，但不得跳過整份 settings；或至少將 hooks/permissions 與未知/型別不符欄位隔離解析（single-field failure 不應拖垮整檔）。此項完成後重新部署，重驗 §3-1 與 A4。
2. **建議**：ommd 啟動時對「settings 解析失敗但檔案存在」輸出更顯眼的降級警告（目前僅 stderr 一行，真實環境極可能被忽略）。
3. **建議**：裁示 A7-4 複合命令 deny 缺口與「Bash 工具未經 shell 解析」是否為缺陷／歸 SA-153 或另開 defect。
4. 不在本次範圍：D-005（`--print` 下模型失控探索、`Agentic loop exceeded maximum iterations`，本次重現 2 次：A4 真實呼叫與 A5 前置呼叫）。A4 執行期間模型未執行 `git stash`，主因即此；與 A4 判定無關（不可達＝hooks 未載入），但會直接阻擋「ommd 自主完成任務」類驗收。

## 安全與程序聲明

- 全程未讀取、輸出 `~/.config/litellm-moda/master_key` 與 `~/.claude/claude-oauth/*`；settings.json 僅以 `jq` 取型別／鍵名，未印出 env 內容；`sed -n '47p'` 僅見 `"model": "opus",`。
- 真實 repo（/home/ubuntu/Workspace/oh-my-moda）於 A4 前以 `git diff` 備份至 `/tmp/acc-boot3/pre.diff`（46275 bytes）；測試後 `git for-each-ref refs/stash | wc -l` 仍為 1、`git status --porcelain | grep -v '^??' | wc -l` 仍為 9，且清單與測試前完全相同（皆為其他角色既有改動）——ommd 未改動主 repo；新增 untracked 項皆為背景整合器 runtime 檔（docs/coordination/*），非本次測試所致。
- A4 期間模型建了 `/tmp/ps-out.txt`，已刪除。fixture 目錄 `/tmp/acc-boot3/` 保留供複驗；mock 已停止。
- BOOT-3 部署（402c720）未觸碰；未重跑整合、未重部署。
