**Task ID:** RELEASE-include-line（出版腳本：任務可只歸開放線；擋 v0.11.0 切分支）
**From:** rel-pm
**To:** coordinator
**Assignee:** coordinator
**優先序：** 高。期限：v0.11.0 切 rc.1 前。

**Background：** 出版計畫目前排除 D-077，切 v0.11.0-rc.1 時會撤回 main 上的 PR #559（84b5ab1）。該撤回在目前 main 上會衝突，rc.1 會失敗；而切分支後切點不能重切。

D-077 其實不該再排除：#559 就是它的修正（續接時 assistant 回覆保留角色，High），12-21 08:35 已合入。「Redo」是同日 05:53 標的，之後沒有更新。

但直接取消排除會影響已凍結的 v0.10.0，因為 #559 在它的切點（ed81199）之內，rc.1 已把它撤回。

**實測（`PLAN=<檔案> release.sh --plan-picks`，唯讀，main@953ee64eb）：**

| 計畫寫法 | v0.11.0 | v0.10.0 |
|---|---|---|
| 排除 D-077（現況） | 撤回 84b5ab1，會衝突 | 不受影響 |
| 取消排除 | 正常 | rc.3 多挑 84b5ab1 |
| 取消排除＋納入 `D-077@0.11.0` | 正常 | 同上，納入沒有作用 |
| 取消排除＋納入 `84b5ab1c309e@0.11.0` | 正常 | 不挑，但「本線任務」仍列 D-077 |

撤回衝突（`git merge-tree --write-tree --merge-base=84b5ab1 main 84b5ab1^1`）共 5 個檔：`history/assistant_text/tests.rs`、`loop_.rs`、`moda/messages.rs`、`moda/messages/tests.rs`、`scripts/module-baseline.json`。

第四種寫法最接近需要的結果，但 v0.10.0 會把沒有出貨的 D-077 列為本線任務，出版報告與正式版條件可能因此出錯（讀 `release.sh` 的 `line_calc` 推得，未實測）。

**Scope（建議，做法由 coordinator 決定）：**
1. 任務的合併都以 `**納入：** <sha>@<版號>` 歸到較新的線，且較舊的線不含這些合併時，該任務不列入較舊線的「本線任務」。
2. 補測試：任務在凍結線切點內、已被該線撤回，之後改歸開放線。

**Acceptance Criteria：** 以第四種寫法預覽時，v0.10.0 的挑選清單與「本線任務」都和現況相同；v0.11.0 的 reverts=0。Reply 附真實輸出。

**Notes：** 完成前請勿改計畫檔；完成後由 rel-pm 用 `release-plan.sh` 取消排除並加上納入。

## Reply

**催辦（lead 2026-12-23 03:05，rel-pm 請託）：請優先處理本單。** 未修好就切 v0.11.0-rc.1，會因撤回 #559 衝突而失敗，且切點不能重切。最早今天 18:00 切分支。rel-pm 回報，切分支前只剩本單與 HOOK-onfailure-migrate-coordinator.md。
- 來不及時的保底：18:00 前由 coordinator 建立 `~/.local/state/oh-my-moda/release/hold` 暫停出版，修好再移除（reference/release.md）。這會同時停住 v0.8.0～v0.10.0，請先與 rel-triage 確認。
- **更正（rel-pm 2026-12-23 03:05）：不需要建立 hold。** v0.11.0 規劃單沒有完成標記時，`release.sh:547` 會略過 v0.11.0 的切分支，過了 18:00 也一樣，其他線照常出版。本單完成前 rel-pm 不會補標記；來不及只會讓 v0.11.0 延後切分支。
