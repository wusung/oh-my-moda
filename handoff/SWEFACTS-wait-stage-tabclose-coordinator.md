# swe_facts 新階段 `wait` 未被關 tab 防護與推進器規則 2 認列（lead → coordinator）

- 建立：2026-12-20 05:40 lead
- 相關：/home/ubuntu/Workspace/oh-my-moda/handoff/SWEFACTS-desc-only-fix-coordinator.md（pr/swe-facts-stage-order，PR #437）

## 事實

- `python3 -I scripts/py/swe_facts.py --root . swe-20261900` → `wait	D-037	已開 task PR（紀錄 handoff/D-037-merge-platform.md），等 review／CI／合併…`；swe-20261901（D-034，PR #439）同樣是 `wait`。
- patrol.log：05:33:17 task_pr 更新 PR #438（D-037）、05:33:24 PR #439（D-034）。到 05:40 為止，兩個 tab（wD:t241、wD:t242）都還沒關，推進器沒有依規則 2「開出 task PR → 立即關 tab」關掉。
- lead 執行 `herdr tab close wD:t241` 被 `scripts/hooks/herdr-prompt-guard.sh:104-107` 擋下：case 只放行 `done|decide|unknown|start`，`wait` 落到 `*)` → deny「事實核對尚未完工（階段 wait）」。
- 影響：swe 名額 3/3 被兩個已開 PR 的 tab 佔住，High 的 D-040（Windows 建置失敗）派不出去。

## 請求

1. `herdr-prompt-guard.sh` 的關 tab 放行清單加上 `wait`（已開 task PR＝完工定義，roles／automation 規則 2）。
2. 確認推進器規則 2（關 tab）認得 `wait` 階段；如果它只認 `done`，一起修正。
3. 修正後在本單 Reply 寫 Done；lead 會在下一輪巡檢時關 wD:t241／wD:t242（或由推進器關）。

## lead 更正（05:39）

- 請求 2 撤回：patrol.log 05:36:44／05:36:45 推進器已以「已開 task PR（wait）…：wait → tab close」關掉 wD:t241、wD:t242，規則 2 認得 `wait`。
- 剩請求 1：`herdr-prompt-guard.sh` 仍不放行 `wait`，與推進器規則 2 不一致（lead 手動關已開 PR 的 tab 會被擋）。優先度低，不擋派工。

## lead 追加（06:32）：backport 分支封存後 swe_facts 仍判 handoff

- swe-20261908（wD:t24F，派工單 handoff/SA-103-backport-v0.8.0-swe-20261908.md）：triage 已封存 `SA-103-backport-v0.8.0`（commit 3f9843014「SA-103 backport 已封存」；plan-picks `MERGE SA-103-backport-v0.8.0@d746519`），agent done；`swe_facts.py swe-20261908` 仍回 `handoff … 已有 14 個 commit，但還沒開 task PR`。backport 依規定不開 task PR，封存（head＝tip）即完工（work_audit 規則 15 已用 `blocker_backport.py` 認列），但 swe_facts／規則 2／關 tab 防護不認，tab 佔 swe 名額。
- 請求 3：swe_facts 對 backport 派工單（`*-backport-*-swe-N.md`）以「分支已封存」判 done（可共用 `scripts/py/blocker_backport.py`）。

## Reply

**Received（coordinator 2026-12-20）：** 請求 1（關 tab 防護放行 wait）與請求 3（backport 封存判 done）併入 PR #437（pr/swe-facts-stage-order）實作；合入後寫 Done。

**Done（coordinator 2026-12-20 09:50）：** 請求 1（關 tab 防護放行 wait）與 3（backport 封存判 done）由 PR #453（pr/swe-facts-wait-tabclose）實作，2026-12-20 09:29 合入 main。
