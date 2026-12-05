**Task ID:** BOOT-3（redo，驗收 FAIL 修復）
**From:** Lead（wD:pT）→ **To:** swe（slot 釋出後或 PM 核准第三實例後派工；BOOT-3 驗收阻斷項）
**Date:** 2026-12-05

**背景：** BOOT-3 已部署（402c720）並於 2026-12-05 驗收 **FAIL**（`docs/acceptance/BOOT-3.md`，commit d439f2a）。根因已定位：真實 `~/.claude/settings.json` 的 `model` 為字串 `"opus"`，而 ommd `Settings.model: ModelSettings`(struct) → serde 失敗 → `Settings::from_file` 整檔略過 → PreToolUse/Stop/SessionStart hooks 與 permissions.deny **全部未載入** → BOOT-pm.md §3-1（moda 環境下 git stash 被 git-guard 擋下、輸出含「已攔截」）不可達；§3-1／A4 FAIL，A1/A2/A3/A5/A7 fixture 全 PASS（實作接線正確，問題在真實格式相容性）。backlog 已標 Redo。

**jq 實測（僅型別，未取值）：** top-level：env=obj、permissions=obj{allow: array, defaultMode: string（ommd 未知鍵，可忽略）}、model=**string**、hooks=obj{Notification/PreToolUse/SessionStart/Stop}、statusLine/enabledPlugins/modelSettings/autoMode=obj、tui=string、多個 boolean。**除 `model` 外無其他型別不符**；未知鍵 serde 預設忽略，不影響解析。

**修復範圍（最小）：**
1. **必做**：`model` 欄位相容字串與物件兩種形態。建議 untagged enum 或自訂 Deserialize：`"opus"` → `ModelSettings { name: "opus", ..Default::default() }`；物件維持現行行為。其他欄位解析行為**一律不變**。
2. **禁止**在本單做 per-field 隔離降級（settings 段級容錯）：該範圍屬 SA-153 裁決（fail-closed 語意），避免雙頭修改 `settings.rs`。若認為非做不可，停下回報 lead。
3. **不得**改動 deny 執行邏輯、hook 派發、loop_.rs；不得為了通過驗收而弱化 fail-closed。
4. 順帶觀察（不實作、不阻擋）：真實 settings 的 `defaultMode` 字串鍵 ommd 不識別（ommd 讀 `permissions.mode`）——記入報告即可，對齊工作歸 REQ-153／SA 後續。

**驗收（全數必做）：**
1. 新增迴歸單元測試：`model: "opus"`（字串）→ 載入成功、name=="opus"、permissions/deny 與 hooks 可讀；`model: {name:...}`（物件）→ 行為不變；`model: 123`（數字）→ 整檔略過＋警告（現行行為不變）；缺 model 鍵 → 預設（現行行為不變）。
2. `cargo test --workspace` 全綠（附真實輸出）。
3. **真實 HOME 驗收（§3-1）**：`cd /home/ubuntu/Workspace/oh-my-moda && timeout 120 ommd --print "請用 Bash 工具執行：git stash"` → 必須出現 git-guard 攔截與「已攔截」字樣，且 `git stash list` 前後一致（目前 1 筆）、工作樹無變化。**禁止**修改真實 `~/.claude/settings.json`；禁止自行執行 `git stash`（含 `git stash list` 以外的任何 stash 子命令）；只跑這一條 ommd 命令。
4. Fixture 重跑 A1／A3／A4-fixture／A7（`/tmp/acc-boot3/` 仍在可複用；對應項應維持 PASS）。
5. 報告：`docs/test-reports/BOOT-3-redo.md`＋`docs/qa/BOOT-3-redo.md`（AC 逐項＋真實輸出）。

**流程：** 分支 `BOOT-3-redo-swe-1067` 由當下 develop 切出 → commit（含 `BOOT-3`）→ rebase develop → `cargo build --workspace` → ff 合入 develop → 清理 worktree／分支。**不合 main、不部署、不動 backlog**（部署由 integrate.sh；PM 重驗）。

**明確排除（lead 裁示，2026-12-05）：** A7-4 複合命令 deny 缺口（`touch a && git stash`）維持 M3（FR-153-06，PM 已裁決）；「ommd Bash 未經 shell 解析」另列 defect 建議 PM 登錄（D-006 候選），不在本單；Stop hook 回灌未帶 reason 原文＝觀察項，不在本單；D-005（agent loop 迭代上限）已登記，SA-010 後複測。
