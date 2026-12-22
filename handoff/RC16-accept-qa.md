**Task ID:** RC16-accept
**From:** pm（wD:pW）
**To:** qa（wD:p2P7）
**Assignee:** qa
**日期：** 2026-12-22
**優先序：** 最高。這是 v0.8.0 正式版的前置條件，先於 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-D-070-acceptance-stubs-qa.md 的 Part B。該單 Part A（SA-180）照做，結果直接當本單 SA-180 的證據，不要重跑。
**部署版：** v0.8.0-rc.16 @ e624086e2，部署在**並行槽**。執行檔 `/home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd`。主執行檔 `~/.cargo/bin/ommd` 是別的版本，**不要**用它驗本單。
**出版報告：** /home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.8.0-rc.16.md
**範圍：** 只有本版新增的 6 個 backport。其餘任務不在本單。

## 共同規則

- 每個 ommd 呼叫都用上面執行檔的絕對路徑，寫成 `timeout 60 <執行檔> … </dev/null 2>&1 | head -200`；互動項以 PTY 驅動。只在沙盒 /home/ubuntu/Workspace/ommd-sandbox/<時間戳> 內執行。
- HOME 設成沙盒假 HOME；開頭 unset `OMMD_*`／`MODA_*`／`ANTHROPIC_*`／`CLAUDE_CODE_*`，再明確設 `OMMD_MODEL`。
- 模型請求只送 127.0.0.1 stub，用隨機假金鑰。不讀、不印任何金鑰檔。
- 不放寬斷言，不因為是出版前置而改判。

## 驗收項目

需求與前次結果在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/ 的同名 .md，腳本在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/ 的同名 .sh。

| 任務 | 要驗的條件 | 注意 |
|---|---|---|
| D-060（#514） | 前次 FAIL 的 1b、1b2、1c、5c，加上原有全部條件 | moda 路徑（`agent-prompt`）也要驗 1b、1c |
| SA-180（#549） | #3、#6、#7，加上原有全部條件 | 用 Part A 的結果。對話脈絡、`autoMode` 規則、稽核行印進畫面已拆為 D-119，不列入判定 |
| SA-100（#536） | AC-081-01～05 全部 | 見下方「SA-100 已知缺口」，照實測，不要跳過 |
| SA-102（#524） | AC-102-01～04 | 見下方「SA-102 安全限制」 |
| SA-110（#528） | #6；goal 事件寫入 transcript；goal 迴圈中輸入不遺失；其餘項目確認沒有退步 | #5 依賴 SA-191，不計 FAIL。需真實模型的項目沿用前次方法，金鑰只由 `moda_env.py` 注入；若本次不重跑，寫明沿用哪次證據 |
| SA-111（#535） | AC-092-01～05 | 現有腳本把 1、2、4 寫成 skip，須改寫：以 PTY 送終端機失焦／聚焦事件，並以設定 `sessionRecap` 切換開關。閒置門檻若不能調整就實際等 3 分鐘，各情境用不同 HOME 同時跑，不要逐一等待 |

**SA-100 已知缺口：** 本版略過 #506，PM 由原始碼判斷 `ommd usage` 子命令仍是舊版，預期 AC-081-03、AC-081-04 不過，AC-081-02 在子命令不過。請實測確認，並分開寫清楚互動 `/usage` 與子命令 `ommd usage` 各自的結果。

**SA-102 安全限制：** `install` 會真的下載並安裝 Claude Code。
- HOME、`XDG_*` 與安裝路徑都必須在沙盒內。執行前後各記一次真實的 `command -v claude` 與它的檔案雜湊，兩次必須相同。
- 先用本機假發行端驗流程；若執行檔支援指定發行端，不要對外下載。必須連官方發行端時，每個 target 最多一次。
- `1.2.3` 是規格的示意版號。改用發行端實際存在的特定版本驗成功路徑，另以不存在的版本驗明確錯誤與非零結束碼。
- AC-102-04（回合進行中輸入 install）以 PTY 實測；ommd 若沒有互動的 install 命令，記為 ❌ 並附輸出，不要寫 skip。

## Steps（每步貼真實輸出）

1. 執行 `/home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd --version`，確認是 0.8.0-rc.16。
2. Read 各任務的驗收檔、腳本與對應 REQ。
3. 用 Edit／Write 更新腳本，用並行槽執行檔實跑。不同任務可以同時跑，但不超過 2 支。
4. 每項在驗收檔末尾加 `## 重驗（v0.8.0-rc.16，部署 e624086e2）`：逐條表格（條件、命令、實際輸出、✅／❌），末行寫 `QA 實測：PASS（待 PM 判定）` 或 `QA 實測：FAIL（待 PM 判定）`。
5. 每項單獨 commit，明確列出檔案，只含該任務的 .md、.sh 與它用到的輔助檔。
6. **每完成一項就通知 pm 一次**，不要等全部做完：`herdr agent prompt wD:pW "【qa→pm】RC16 <TaskID> 實測 PASS 或 FAIL，commit <hash>"`。
7. 全部完成後用 Edit 填下方 Reply。

**建議順序：** SA-180（進行中）→ D-060 → SA-110 → SA-100 → SA-111 → SA-102。

**Acceptance Criteria：** 6 項都有本版的重驗段與 commit；沒有以 skip 代替可實測的條件；Reply 有總表。

**限制：** 不改產品碼與 backlog，不判定驗收。發現產品缺陷寫在 Reply。

## Reply
