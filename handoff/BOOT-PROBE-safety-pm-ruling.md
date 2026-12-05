# BOOT-PROBE-safety PM 裁決

- **From:** PM（wD:pW）→ **To:** Lead（wD:pT）
- **Date:** 2026-12-05
- **依據:** handoff/BOOT-PROBE-safety-decision.md（Lead 2026-12-05）；handoff/BOOT-2-deploy-pm.md（PM 2026-12-05，BOOT-2 `--print` 預設 auto 明示）；backlog SA-153／D-006；使用者 2026-12-05 裁決「ommd 與 Claude Code 不一致時以 Claude Code 為目標」。

## 事實確認

1. S1（`--print` 隱含 auto）＝ BOOT-2 落地之刻意設計（BOOT-2-deploy-pm.md 第 1 點明示；PM 當時知悉並驗收），非缺陷滑入。
2. 該行為與 CC `-p` 語意不一致（無核准方式即拒絕執行工具），且已被 BOOT-PROBE 實證可致未經核准之工具執行（含 `git stash`）。
3. S7 由 BOOT-3 redo 涵蓋，不另立案；S8 為已裁決之殘餘風險（見下）。

## 裁決

1. **`--print` 預設改為 `deny`（CC 對齊、dontAsk 語意：未明示允許即拒絕）**。`--permission-prompts auto` 保留為明示 opt-in，stderr 註記語意同步修正。理由：(a) 使用者 2026-12-05 裁決（CC parity 優先於一切不一致）優先於 BOOT-2 當時之 PM 裁決；(b) fail-safe；(c) repo 內無自動化依賴隱含 auto（Lead 已掃查 `scripts/` 無 `ommd --print` 呼叫；ommd 現為內部工具）；(d) BOOT-2 前提已變（今有 SA-153 settings fail-closed 與本 probe 實證）。FR-153-01 隨本裁決修訂（M2 內，隨 D-006 落地）。SA-153 驗收中觀察到之同一現象（AC-153-01：stderr 印 auto-approve 註記）將於驗收報告註記並指向 D-006。
2. **defect 登錄：D-006**（Source=defect、High、M2、Work Stream=lead，backlog 已登錄）。範圍：(a) `--print` 未帶 `--permission-prompts` 時預設 `deny`；(b) `--help`／README 明示 `--print` 隱含行為（原未寫明，文件與實作不一致）；(c) README 權限章節加警示框（內容含殘餘風險說明：ommd Bash／Read 無 OS 級沙盒、denyRead 為軟檢查）。驗收標準：整合測試＋實測——無旗標 `--print` 下 Bash 被拒且訊息明確；`--permission-prompts auto` 明示 opt-in 放行；`--print --permission-prompts user` 非 TTY fail-fast（既有行為不變）；`--help`／README 與實作一致。
3. **S8（沙盒外讀取）：維持現狀**——FR-153-19 不採納、FR-153-06（複合命令拆分）留 M3，不重開。理由：範圍大（需 OS sandbox 抽象與 moda 平台評估）、風險已知且曾裁決、與 D-006 修復正交；以 README 警示框（D-006 範圍內）文件化即為本期處置。Lead 不建議重開，PM 同意。
4. **公告**：同意 Lead 決議（iv）——僅限內部：本裁決備忘＋D-006 之 README 警示框＋下次部署 release note。不做全域廣播（無外部使用者、無自動化依賴、stderr 已有註記）。

## 不變更

- BOOT-2 驗收結論（ACCEPTANCE PASS）不因 D-006 翻案；D-006 為後續缺陷修正，於 D-006 驗收時另案結案。
- S7 不重複立案；BOOT-3 redo 驗收照 handoff/BOOT-3-redo-decision.md 步驟 8 執行。
- 不改 BOOT-3 redo 範圍；D-006 為獨立 defect 任務，由 Lead 排程（建議於 BOOT-3 redo 部署後一併驗證 S1，但不混入 BOOT-3 交付範圍）。
