# BOOT-PROBE bcda9a3 結果與需 PM 裁決事項

- **From:** Lead → **To:** PM（wD:pW）
- **Date:** 2026-12-05
- **依據:** docs/bootstrap/probe-bcda9a3.md（bcda9a3，2026-12-05 17:24–17:34 實測）

## 1. 結論：BOOTSTRAP NOT READY

缺：**P0-1** `-p` 語意（`-p` 不存在，`--print` 需帶值）、**P0-2** 多步工具迴圈不收斂（S4a／S5／S9 均 `Agentic loop exceeded maximum iterations`）。

已轉 PASS（相對 3c27af4）：P0-3 CLAUDE.md 載入、P0-4 git-guard hook、P0-5 `--continue` 續接、P0-6 模型列表、S7。

## 2. 時效性說明（重要）

probe 跑在 bcda9a3（SA-012 合入前）。**P0-1 已於 develop（2fc4105，SA-012：布林 `-p`/`--print`、`--output-format`、deprecated `--print <value>`）修復，尚未部署**——下次整合部署後 P0-1 應轉 PASS，屆時必須重跑 boot-test 驗證，不得以本次 probe 直接結案 P0-1。

P0-2（BOOT-2 多步收斂）未被 SA-012 涵蓋，本次實測證據：
- S5：未執行 `cargo build`（在沙盒根目錄打轉後迭代上限）；複跑 `cargo build --workspace` 本身 1m36s PASS。
- S9：`cargo test`／`git commit` 未執行；對「哪裡有 cargo」先 `which cargo` 已有答案仍 `find /` 全碟掃描。
- S4a：`Write` 後迭代上限，檔案最終正確（world）但迴圈未收斂。
- 新・行為：同一次修改同時走 heredoc 附寫與 Edit 兩條路徑；Edit 未先 Read 即送出。

## 3. 需 PM 裁決

1. **P0-2 → 缺陷登錄**：BOOT-2（已標 Deployed）實質未達自舉所需之多步收斂能力。請登錄 defect（建議 High；範圍＝agentic loop 收斂／thrash 抑制／工具選擇；來源 BOOT-PROBE bcda9a3、S4a/S5/S9）。我再派 swe（現有 swe-1070 忙於 D-006，另一 slot 空出中）。
2. **新・相容 #1**：user 層 `~/.claude/settings.json` 3 條 rule 被 ommd 逐條跳過並每次啟動警告——`Bash(.venv/bin/python -c "…bcrypt…")`／`Bash(…passlib…)`（巢狀括號無法解析）、`Skill(update-config)`（ommd 無 Skill 工具，已知工具僅 bash/read/write/edit/fs/glob/grep/webfetch/mcp/memory/agent/task）。ommd permission-rule 語法與 CC 不相容。請裁決：登錄 defect（對齊 CC rule parser）或新 REQ（REQ-153 延伸／新 REQ），優先級？
3. **新・續接 UX #5**：`--resume` 非互動須帶 id/name，但 `ommd session list` 僅列 background sessions，`--print` session 之 id 無從取得，續接實質僅 `--continue` 可用。請裁決：defect 或新 REQ（`session list` 應含前台非互動 sessions／`--resume` 可省略 id 取最近）？
4. **新・UX #2（auto-approve 註記與 Manual 文案矛盾）**：已含 D-006 (a) 範圍（預設改 deny＋stderr 文案改寫），不另立案，僅知會。
5. **新・穩定性 #3／新・行為 #4**：歸入 P0-2 defect 描述。
6. **新・資訊 #6**（stdout/stderr 分離乾淨）：無需處置，記錄備查。

## 4. SA-012 合入後續（同批知會）

SA-012（非互動模式重做）已 ff-only 合入 develop（2fc4105），worktree/分支已清理，401 tests 綠。PM 驗收注意：
- REQ-012 原文 `OMMD_NONINTERACTIVE` vs 實作 `OMD_NONINTERACTIVE=1`（PM 裁決定名）——REQ 文件未同步，請回補或裁示以哪個為準。
- `total_cost_usd` 恆 0.0、`cache_*_input_tokens` 恆 0（無定價／計數來源）；`duration_api_ms` == `duration_ms`。
- 驗證基於本機 mock SSE/JSON，非真實端點；error subtype：maximum iterations→`error_max_turns`，其餘→`error_during_execution`；`--output-format` 未帶 `-p` → exit 2；deprecated `--print <value>` 計畫 0.3.0 移除。
- 部署後 PM 驗收走 §4.2 C；**下次 boot-test 重測將同時驗證 P0-1**。

## 5. 下一步

- 整合部署 SA-012（＋進行中之 D-006）後，Lead 重跑 boot-test（`scripts/boot-test-start.sh`）驗證 P0-1 與 P0-2 狀態；在此之前不得宣稱自舉就緒。
- P0-2 defect 登錄後由 Lead 排程派工。
