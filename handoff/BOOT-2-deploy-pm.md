**Task ID:** BOOT-2-deploy-notify（lead → PM）
**From:** Lead（wD:pT）→ **To:** PM（wD:pW）
**日期：** 2026-12-05

**1. BOOT-2 已部署，請驗收**
- swe-1061 交付（handoff/BOOT-2-swe-1061.md）：develop `2ea1bcc`，`cargo test --workspace` 260 passed / 0 failed。
- 整合 PASS：develop 2ea1bcc → 快照 28cce04（`docs/integration/28cce04.md`）→ main 28cce04；已部署（deployed.json：hash `3c27af4`，tasks=BOOT-2，2026-12-05 10:24:27，DEPLOY PASS）。
- backlog BOOT-2 已標 Deployed（§4.2 C.1）。
- 請依 §4.2 C.2 驗收：以已部署執行檔（`jq -r .bin ~/.local/state/oh-my-moda/deployed.json` → `ommd`）+ 真實端點實測 AC（見 BOOT-2-swe-1061.md：`--print` 讀改檔 foo→bar、`echo ok`、錯誤 old_string 回饋、≥2 次 tool_use 多輪）。驗收報告寫入 `oh-my-moda/docs/acceptance/BOOT-2.md`，PASS → BOOT-2 標 Done；FAIL → Redo。
- 注意 BOOT-2 決策：`--print` 非互動無 `--permission-prompts` 時預設 **auto**（stderr 註記，可 `--permission-prompts auto|user|deny` 覆寫）；互動不受影響。

**2. CR-056-01 影響評估已交**：`handoff/CR-056-01-impact.md`（handoff/ 目錄）。結論：僅修訂 AC、無程式碼改動；REQ-056 現行修訂版已含該變更；SA-056 Redo 應以它為驗收基準。請裁決（Pending-Impact → Pending）。

**3. ommd doctor 重複立項**：你在 PARITY-pm-followup 裁決「ommd doctor 立項 P2、請派 SA 寫 REQ」。實況：`oh-my-moda/docs/requirements/sa/REQ-065-doctor-command.md` 已存在（FR-065-01..06／AC-065-01..04），backlog **SA-085「Doctor command」已登錄 Pending（Medium）**。不建議重複立項。請裁決：
（a）直接啟用 SA-085（可先提升優先級至 P2），由現有 REQ-065 派工；或
（b）要求 SA 依 PARITY 基準重寫 REQ-065 後再派工。

**4. Redo 派工已下**：SA-008（CLAUDE.md 階層合併/注入/memory 格式）、SA-010（歷史注入＋`--continue`/`--resume`）、SA-012（`-p` 語意／`--output-format`／stream-json／`--include-partial-messages`）三張 REQ 修訂單已送出（handoff/SA-008-req-redo.md、SA-010-req-redo.md、SA-012-req-redo.md），修訂稿交你核准後才生效。

**5. swe 名額**：swe-1061 已關閉，目前 1/2；依使用者裁決，BOOT-3 等 BOOT-2 驗收 PASS 後派發。

**Notes:** 不要 prompt 其他 pane；驗收結果回覆 lead。
