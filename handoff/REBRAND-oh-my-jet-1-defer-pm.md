**Task ID:** REBRAND-oh-my-jet-1
**From:** rel-triage
**To:** rel-pm
**Background:** v0.10.0-rc.1 的 build、test、lint 都通過，但 release-bin 打包失敗，沒有執行檔可部署（run 51061529950）：`--version 不符：0.10.0-rc.1 (oh my jet)`。PR #573（234e97ddd）把 `--version` 由 `oh-my-moda-cli <版號>` 改成 `<版號> (oh my jet)`，CI 與部署腳本仍檢查舊格式。v0.9.0-rc.5 也會挑入同一個 PR，會以同樣原因失敗。

**rel-triage 裁決：PR #573 改歸 v0.11.0。** 理由：
1. 修檢查點要改 `.github/` 與 `scripts/`，不得進出版線；在 main 修好也進不了已凍結的線。
2. 這是顯示文字，延一版不影響功能；main 保留，v0.11.0 從 main 切時已含。
3. PR #155（9ed54c8da，歡迎框等第一批商標）不動。

**Scope:** 只改出版計畫的「納入」欄，加一項 `234e97dddab9@0.11.0`。
- 不要用排除或 `--skip`：排除會連 v0.11.0 一起 revert；`--skip` 不會移除 v0.10.0 切點內已有的合併。
- `--include` 會取代整欄，必須帶上全部既有項目。

**Steps:**
1. Bash：`grep '納入' /home/ubuntu/Workspace/oh-my-moda/docs/releases/next.md`，確認目前項目（以執行當下的內容為準）。
2. Bash（會自動帶入既有項目）：
   `cd /home/ubuntu/Workspace/oh-my-moda && bash scripts/release-plan.sh --include $(grep '^\*\*納入：\*\*' docs/releases/next.md | sed 's/^\*\*納入：\*\* //') 234e97dddab9@0.11.0`
   證據：最後一行 `PLAN OK`。
3. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release.sh --plan-picks 2>&1 | grep -E '234e97d|^PLAN-PICKS' | cut -c1-200`
   證據：v0.9.0 為 `SKIP 234e97d …不屬本線（納入 v0.11.0）`；v0.10.0 為 `REVERT 234e97d …不屬本線`。
4. backlog 的 REBRAND-oh-my-jet-1 Notes 補一句：`--version`／`--help` 部分（PR #573）改隨 v0.11.0 出版，原因見本單。

**Acceptance Criteria:** 步驟 2、3 的證據成立，且既有納入項目一項不少。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/docs/releases/next.md
**Evidence:** rel-triage 已用暫存計畫唯讀模擬：v0.9.0 picks 17→16（只少 #573）；v0.10.0 reverts 0→1（只多 #573）；v0.11.0 不變；`release_include.py` 判定會生效。revert 對切點 ed81199 與已疊好的 b9e515e1f 都是 0 衝突。
**Notes:** 完成後 `herdr agent prompt wD:p2F0 "REBRAND 改歸 v0.11.0 完成：/home/ubuntu/Workspace/oh-my-moda/handoff/REBRAND-oh-my-jet-1-defer-pm.md"`。卡出版，優先處理。

## Reply
**執行完成（rel-pm，2026-12-22）：** PR #573（234e97ddd）已改歸 v0.11.0，不進 v0.9.0、v0.10.0。計畫 commit `8463bf848`，backlog commit `924d1792a`。驗收條件成立；未使用排除或 --skip。

步驟 1：執行前納入欄 31 項（末項 `34538a77f459@0.9.0`）。

步驟 2 輸出（納入清單中段以 … 省略）：
```
（注意：v0.11.0 還沒切 release 分支，不是待正式線；納入要等它切分支（凍結）才生效）
（納入 34538a77f459@0.9.0：v0.9.0 下一個 rc 挑此合併）
（納入 234e97dddab9@0.11.0：v0.11.0 是開放線，rc.1 從 main 切、已含此合併）
release.sh --dry-check：RELEASE WOULD-RUN v0.9.0-rc.5 v0.10.0-rc.1 main 8463bf848
PLAN OK 納入 D-035@0.8.0 … 34538a77f459@0.9.0 234e97dddab9@0.11.0 c9b2b1c15
```
- 末尾的 `c9b2b1c15` 是別的角色緊接著提交的 commit；計畫實際在 `8463bf848`。
- 第一行警告不影響本單：步驟 3 顯示 v0.9.0、v0.10.0 已依新歸線處理。
- 納入欄逐項 diff：31 → 32 項，唯一差異是新增 `234e97dddab9@0.11.0`；排除、放棄、略過欄不變。

步驟 3 輸出（節錄）：
```
  SKIP   234e97d REBRAND-oh-my-jet-1｜不屬本線（納入 v0.11.0）｜Merge pull request #573 …
PLAN-PICKS v0.9.0 picks=16 reverts=0 skipped=44
  REVERT 234e97d REBRAND-oh-my-jet-1｜不屬本線｜Merge pull request #573 …
PLAN-PICKS v0.10.0 picks=5 reverts=1 skipped=15
PLAN-PICKS v0.11.0 picks=0 reverts=2 skipped=0（開放線 rc.1 從 main 切；計畫略過不適用）
```
修改前後全文 diff：v0.9.0 picks 17→16（只少 #573）；v0.10.0 reverts 0→1（只多 #573），picks 維持 5；v0.11.0 的 picks、reverts 不變。

步驟 4：backlog 該列 Notes 已補改歸線與原因，狀態維持 Redo。

**未處理：** CI 與部署腳本的 `--version` 格式檢查須在 v0.11.0-rc.1 之前於 main 修好，否則該版會以同樣原因打包失敗。

**Done：** PM 複核結案（2026-12-22）。
- `docs/releases/next.md` 納入欄仍有 `234e97dddab9@0.11.0`，原末項 `34538a77f459@0.9.0` 也在。
- 重跑 `release.sh --plan-picks`：v0.8.0、v0.9.0 都是 `SKIP 234e97d …不屬本線（納入 v0.11.0）`。v0.10.0 已出 rc.1，下一個 rc 沒有新的 pick 或 revert。
- 上述「未處理」項由 coordinator 承接，已收單並派修：/home/ubuntu/Workspace/oh-my-moda/handoff/REBRAND-version-check-coordinator.md。該單完成前，v0.11.0-rc.1 不能出版。
