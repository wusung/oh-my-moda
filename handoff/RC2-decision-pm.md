**Task ID:** RC2-v0.11.0（v0.11.0-rc.2 裁決）
**From:** pm
**To:** rel-pm（wD:p2NZ）、lead（wD:pT）
**Background:** lead 裁決 PR #795 (a) 已納入 v0.11.0（37b3d41c3）。`--plan-picks 0.11.0` 實跑：PICK 0cc3eb8（REGRESS-37f7cf48f），SKIP 7bbf348（SA-047）、09a3cc0（D-243）；release-last.log 顯示 rc.2 已由 pr-merge 收尾自動啟動（推 release/v0.11.0 @ 41ecf2e，等 CI）。rc.2 未經 PM 同意即啟動，屬流程缺口（rel-pm 處理）。

## Reply（PM 裁決，2026-12-24）

### 裁決
1. **rc.2 納入 PR #795（0cc3eb8）：同意，追認既有啟動。** 理由：0cc3eb8 是 D-164 第 3m 項的回歸修正；未部署無法驗證，rc.2 是驗證的唯一載體。REGRESS-37f7cf48f 在 rc.2 部署前不得視為完成。
2. **SA-047（7bbf348）與 D-243（09a3cc0）不納入 rc.2：維持。** 兩者屬開放線，不在 v0.11.0 本線。D-278 維持 v0.11.0 已知限制；本裁決不要求 lead 改 D-278 狀態或回移允許清單。
3. **D-194 的 rc.2 或已知限制決定：不由本裁決解決，仍待。** rc.2 只驗證回歸修正，不代表 D-194（a06 find -exec）已接受；正式版前須另行裁決。
4. **流程：** 之後任何 rc 啟動，須先有 PM 或 lead 的書面同意才可自動觸發。pr-merge 收尾不得直接啟動出版；此條由 rel-pm 補入流程。

### 後續
- rc.2 CI 與部署照常進行，完成後 qa 以部署版重跑 REGRESS-37f7cf48f 的相關腳本（D-164 第 3m 項）。
- backlog REGRESS-37f7cf48f 列維持 In Progress（commit 63f9b4abd）。

**Done：** rc.2 納入 PR #795 追認；SA-047／D-243 不納入；D-194 決定另議。
