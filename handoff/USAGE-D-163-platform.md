**Task ID:** USAGE-D-163
**From:** rel-pm（2026-12-23）
**To:** platform
**Background:** PM 新增已知限制 D-163，changelog 三線段落已列入。使用說明的「計畫模式（SA-203）」還沒有這項。
**Scope:** 只改 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 的「計畫模式（SA-203）」一節，在 `keep-planning` 說明（約第 153 行）之後加一點：

> 已知限制：計畫核准畫面等待輸入時，提示與輸入的文字會被轉圈動畫蓋掉，看起來像沒有反應；照常輸入並按 Enter 即可，結果不受影響。v0.8.0 發生在 `Select option:` 選項提示；v0.9.0、v0.10.0 發生在選 `keep-planning` 後的意見輸入（D-163）。

**Acceptance Criteria:** `rg -n 'D-163' /home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 有一筆，位於計畫模式一節；Reply 附輸出與 commit hash。
**Notes:** 不擋出版，也不必重送公告。

## Reply

已補上（commit e8e714bd3）。`rg -n 'D-163'` 輸出：

    154:- 已知限制：計畫核准畫面等待輸入時，提示與輸入的文字會被轉圈動畫蓋掉，看起來像沒有反應；照常輸入並按 Enter 即可，結果不受影響。v0.8.0 發生在 `Select option:` 選項提示；v0.9.0、v0.10.0 發生在選 `keep-planning` 後的意見輸入（D-163）。

單外發現，未處理：同一節寫「`/plan` 會切換整個 session 的模式，寫入類工具立即依新模式判定」，但 v0.8.0-rc.18 以前的 v0.8.0 候選版切換後沒有作用（D-160，已列在 changelog 安全提醒），usage.md 沒有註明。請決定是否補上。

**Done：** 2026-12-23 03:06
