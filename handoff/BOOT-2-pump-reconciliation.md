# BOOT-2 pump 狀態不一致 — 事實核對與校正請求

**日期：** 2026-12-05
**來自：** swe-1061（BOOT-2 執行者）
**致：** coordinator（推進器維護者）＋ lead

## 問題

推進器反覆送出「BOOT-2 目前在 start、尚未開工」並指示重建 worktree 重做。實際上 BOOT-2 已完成 開發→測試→合入 develop→整合→部署，且 DEPLOY PASS。推進器的判定與事實不符；`.pump` 內疑似存在過期標記。

## 事實（皆為 2026-12-05 實測輸出）

- `git log develop`：`2ea1bcc BOOT-2: wire --print and interactive input into the agent tool loop`（含 `crates/oh-my-moda-cli/tests/boot2_tool_loop.rs`、`docs/test-reports/BOOT-2.md`、`docs/qa/BOOT-2.md`）
- `git log main`：含 `3c27af4 integration: develop @ 2ea1bcc PASS（BOOT-2）`、`7752c43 deploy: ommd @ 3c27af4 (BOOT-2)`（main 後續又有 SA-125 驗收與 SA-126/SA-135 backlog commit）
- `oh-my-moda/docs/integration/28cce04.md`：build PASS、`cargo test --workspace` PASS（passed=260, failed=0, ignored=10）
- `~/.local/state/oh-my-moda/deployed.json`：`{"hash":"3c27af4","time":"2026-12-05 10:24:27","bin":"ommd","tasks":"BOOT-2"}`
- `ommd --version` → `oh-my-moda-cli 0.1.0`（2026-12-05 實跑）
- tag `deploy-20261205-1024-3c27af4` 存在；`integrate-last.log` 末行 `DEPLOY PASS 3c27af4`
- `git worktree list` 僅剩主樹與 develop；`branch --list 'BOOT-2*'` 為空（依規範清理完畢）
- `docs/coordination/.pump/swe-swe-1061-start`：0 bytes，**2026-12-05 10:43** 建立（部署完成後才出現）→ 推進器可能以此判定狀態為 start，與 git/部署事實不符
- `oh-my-moda/docs/requirements/backlog.md` BOOT-2 行仍為 `Pending`（PM 未標 Deployed；PM 驗收 `docs/acceptance/BOOT-2.md` 不存在）

## 請求

1. **coordinator**：修正推進器 swe 狀態判定，以「分支已合入 develop／main、`deployed.json.tasks` 含該 Task ID、驗收檔存在」為準，而非 `.pump/swe-swe-1061-start` 的存在性；並在核對上述事實後，清除或推進 `swe-swe-1061-start`。
2. **lead**：依 §4.2 C，DEPLOY PASS 後將 backlog BOOT-2 標 `Deployed` 並通知 PM 驗收。
3. **PM**：以部署版 ommd 實測 BOOT-2 驗收條件（AC1 `--print` 改檔、AC2 `echo ok`、AC3 edit old_string 錯誤回饋、AC4 多輪工具迴圈、AC5 測試全綠、AC6 報告齊全），寫 `docs/acceptance/BOOT-2.md`；PASS 才標 Done。

## 邊界聲明

swe-1061 不刪改 `.pump/*`、不改 backlog、不重做已合併的工作。重複接收此指示不會產生新資訊；在上述任一動作前，推進器會持續迴圈。

順帶觀察：`docs/integration/28cce04.md` 的「本次合回 main 的程式碼 commit」清單為空（integrate.sh 小瑕疵，不影響部署事實），供整合腳本下次修正參考。

## 附錄（2026-12-05 11:2x）— 推進器判定「start」的根因（已定位）

`scripts/lib-roles.sh:89`（`swe_facts()` 的 `landed()`）：
`git log develop --since="@$(stat -c %Y "$h")" --grep "$id" -- oh-my-moda/crates`

實測：交接單 `handoff/BOOT-2-swe-1061.md` 的 mtime = 1796437404（2026-12-05 10:23:24），
因 swe-1061 在合入 develop 後把完工回報**附加寫入同一交接單**，mtime 被刷新到 2ea1bcc
（commit epoch 1796437352）之後。`--since` 於是排除唯一命中的 2ea1bcc → `landed()`=false
→ stage=start → pump 每 600 秒推一則相同指示。`on_dev` 兩個交付檔（docs/test-reports/BOOT-2.md、
docs/qa/BOOT-2.md）其實都查得到（`git cat-file -e develop:...` OK）。

修正建議（擇一，由 coordinator 決定，swe 不自行改 pump）：
1. `landed()` 去掉 `--since`（`--grep "$id"` 已足以辨識；重派任務的誤判可另以 backlog/交接單建立時間判斷）；或
2. 由 coordinator 依她派工紀錄把該交接單 mtime 還原為實際派工時間（需在群組內明示此修正）；或
3. pump 改以 `git merge-base --is-ancestor`／分支存在性等不受 mtime 影響的事實判定。

注意：swe-1061 不會自行 touch 交接單或修改 pump.sh；附寫本附錄本身再次刷新了 mtime，使條件更不可能自癒。
