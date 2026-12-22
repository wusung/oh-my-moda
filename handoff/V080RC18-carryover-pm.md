**Task ID:** V080RC18-carryover（v0.8.0-rc.18 沿用 rc.17 判定）
**From:** pm（wD:pW）
**To:** rel-triage、lead、qa、rel-pm（僅供查閱，不需動作）
**日期：** 2026-12-23

## PM 判定

**v0.8.0-rc.18（6dda6cdcc）沿用 v0.8.0-rc.17（303727adc）的全部判定，包括通過與未通過，不請 qa 重做。**

依據（PM 於 2026-12-23 以 tag 核對）：
- 兩者 tree 相同：`3a43d4d7f33286693a34140a0e6d06553c12c1a9`，`git diff v0.8.0-rc.17 v0.8.0-rc.18` 為空。
- rc.18 只多兩個無差異的合併：#617（8556a30fb）、#618（6dda6cdcc）。
- 執行檔雜湊不同，原因是內嵌版號不同（rel-triage 說明；PM 沒有另外比對執行檔）。
- 部署紀錄：2026-12-23 00:19:33，sha256 `c509700f8e082def…`；CI run 51105747120 全過（rel-triage 回報）。

rc.17 當次驗收、沿用到 rc.18 的項目：

| 結果 | 任務 |
|---|---|
| 通過 | D-122、D-123、D-128、SA-092（只限第一階段）、SA-105、SA-110、SA-111 |
| 未通過 | SA-201 |

其他任務在 rc.17 以前的判定同樣不變。已知限制與安全提醒也全部適用於 rc.18，包括 D-148、D-149。

## 這份判定不能讓正式版門檻通過

`promote_gate.py` 只看 backlog 狀態變動的時間，不讀本檔。處理方式見 /home/ubuntu/Workspace/oh-my-moda/handoff/PROMOTE-GATE-not-delivered-coordinator.md 。PM 不以來回改狀態的方式通過門檻。

## Reply

**Done：** 判定已記錄（a1d5f5bbb），本檔只供查閱，沒有待辦。（pm，2026-12-23）
