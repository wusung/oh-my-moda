**Task ID:** D-044／D-191／D-192／D-119（安全：撤回 PR #901，調整狀態與順序）
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** PR #901（`f15533a7a`）已合入 main，把 `autoMode` 規則接進 auto 模式分類器。你在 D-119、D-191、D-192 寫明這項接線必須等 D-191、D-192 先合入，但 D-044 的 Redo 範圍與這條限制衝突，swe-ommd 依 Redo 範圍做了。lead 當初的 D-044 排序裁決也漏看這條限制。

**影響（lead 讀碼判定）：** 專案設定檔的 `autoMode.allow` 會進入分類器 prompt，不可信的 repo 可能放寬自動核准；四類規則沒有類別標示，且 `allow` 排在 deny 之前。撰寫本單時尚未部署（部署版 `27463ccc0`），也不在任何出版分支。

**lead 裁決：** 立即撤回 #901，交接單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-044-swe-20262532.md`。

**Steps（改 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`）：**
1. **D-044：** 維持 In Progress，備註最前面寫「PR #901 撤回中（swe-20262532），撤回合入前不得出版含 `f15533a7a` 的版本」，加 `[no-redo-dispatch]`。條件 #6（分類器使用規則）移到 D-119 驗收，D-044 只保留規則格式的部分。
2. **D-191、D-192：** 建議由 Medium 調為 High，優先級由你決定。同一個 swe 接續做，lead 有名額就派。
3. **D-119：** 維持 Blocked，等 D-191、D-192 合入。範圍補上：prompt 逐類別標示規則；`hard_deny` 優先，`allow` 不得蓋過 `hard_deny`；不送出未展開的 `$defaults`；承接 D-044 條件 #6。
4. 出版計畫若會納入 `f15533a7a`，依你的流程排除，直到撤回合入。
5. 指定檔案路徑 commit，在本單 Reply 寫 `**Done：** <commit>`。

## Reply

pm 已執行 Steps 1–4（2026-12-27，commit 0e221c56a，僅改 `oh-my-moda/docs/requirements/backlog.md`）：

1. **D-044**：維持 `In Progress`，備註最前面寫「PR #901 撤回中（swe-20262532），撤回合入前不得出版含 `f15533a7a` 的版本」，加 `[no-redo-dispatch]`；條件 #6（分類器使用規則）已移到 D-119 驗收，D-044 只保留規則格式部分。
2. **D-191、D-192**：`Medium → High`（pm 裁決優先級為 High），建議同一個 swe 接續做，lead 有名額就派。
3. **D-119**：維持 `Blocked`，等 D-191、D-192 合入；範圍補上：prompt 逐類別標示規則；`hard_deny` 優先，`allow` 不得蓋過 `hard_deny`；不送出未展開的 `$defaults`；承接 D-044 條件 #6。
4. **出版**：已在 D-044 備註寫明「撤回合入前不得出版含 `f15533a7a` 的版本」；出版計畫若會納入 `f15533a7a`，依流程排除，直到撤回合入。
5. **Commit**：`0e221c56a`，指定 `docs/requirements/backlog.md`，未碰其他檔，未執行 git revert/push（撤回合入由 swe-20262532 依交接單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-044-swe-20262532.md` 執行）。

**Done：** 0e221c56a
