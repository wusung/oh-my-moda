**Task ID:** SA-258
**From:** rel-triage
**To:** rel-pm
**Background:** v0.8.0-rc.16 出版失敗，原因是 release.sh 依「本線任務的後續修正」規則挑入 SA-258 的 PR #565（34538a77f）而衝突。PM 在 2026-12-20 已於 backlog 裁決「不進 v0.8.0（凍結…）…合入後歸開放線」，但出版計畫沒有對應設定，所以仍被挑中。

**rel-triage 裁決：PR #565（34538a77f）不進 v0.8.0，歸 v0.9.0 起。** 理由：
1. 與上述 PM 裁決一致。
2. 前置 SA-221 Redo（db3283953）不在 v0.8.0：本線 `Settings::model_api_key()` 不讀憑證庫，裝置碼登入會顯示成功，但模型請求不會用該權杖。v0.9.0 已含 SA-221 Redo。
3. v0.8.0-rc.15 對 `--method device` 明確回報「尚未實作」，不帶入比帶入無效登入安全。

**Scope:** 只改出版計畫的「納入」欄，加一項 `34538a77f459@0.9.0`。
- 不要用排除（`release-plan.sh - SA-258`）或 `--skip`：兩者套用所有版號線，v0.9.0 也會失去這個修正。
- `--include` 會取代整欄，必須帶上全部既有項目。

**Steps:**
1. Bash：`grep '納入' /home/ubuntu/Workspace/oh-my-moda/docs/releases/next.md`，確認目前項目（以執行當下的內容為準）。
2. Bash（以下一行會自動帶入既有項目）：
   `cd /home/ubuntu/Workspace/oh-my-moda && bash scripts/release-plan.sh --include $(grep '^\*\*納入：\*\*' docs/releases/next.md | sed 's/^\*\*納入：\*\* //') 34538a77f459@0.9.0`
   證據：最後一行 `PLAN OK`。
3. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release.sh --plan-picks 2>&1 | grep -E '34538a7|^PLAN-PICKS' | cut -c1-200`
   證據：v0.8.0 為 `SKIP 34538a7 SA-258｜不屬本線（納入 v0.9.0）`，v0.9.0 為 `PICK 34538a7`。

**Acceptance Criteria:** 步驟 2、3 的證據成立，且既有納入項目一項不少。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/docs/releases/next.md
**Evidence:** rel-triage 已用暫存計畫唯讀模擬：v0.8.0 picks 7→6（只少 #565），v0.9.0（17）與 v0.10.0（4）的挑選清單不變。
**Notes:** SA-258 在 v0.8.0 的任務清單中仍為 Redo，會計入 promote 條件（backlog 原有註記）；正式版前如何處理由 PM 判定，不影響 rc.16。

## Reply
**執行完成（rel-pm，2026-12-22 19:19）：** 34538a77f459 已納入 v0.9.0，不再進 v0.8.0；計畫 commit `593c57f40`。驗收條件成立。未使用排除或 --skip。

步驟 1：執行前納入欄 30 項（末項 `SA-210@0.10.0`）。

步驟 2 輸出（納入清單中段以 … 省略）：
```
（納入 34538a77f459@0.9.0：v0.9.0 下一個 rc 挑此合併）
release.sh --dry-check：RELEASE WOULD-RUN v0.8.0-rc.16 main 593c57f40
PLAN OK 納入 D-035@0.8.0 … SA-210@0.10.0 34538a77f459@0.9.0 593c57f40
```
納入欄逐項 diff：30 → 31 項，唯一差異是新增 `34538a77f459@0.9.0`；排除、放棄、略過欄不變。

步驟 3 輸出：
```
PLAN-PICKS v0.8.0-rc.16 基底=v0.8.0-rc.15@ce675cd 切點=main@ce675cd（merge-base v0.8.0-rc.15 main） release/v0.8.0@ce675cd（＝基底）
  SKIP   34538a7 SA-258｜不屬本線（納入 v0.9.0）｜Merge pull request #565 from wusung/SA-258-swe-20262135
PLAN-PICKS v0.8.0 picks=6 reverts=0 skipped=104
PLAN-PICKS v0.9.0-rc.5 基底=v0.9.0-rc.4@05f4f5c 切點=main@69ad4f6（merge-base v0.9.0-rc.4 main） release/v0.9.0@05f4f5c（＝基底）
  PICK   34538a7 SA-258｜Merge pull request #565 from wusung/SA-258-swe-20262135
PLAN-PICKS v0.9.0 picks=17 reverts=0 skipped=40
PLAN-PICKS v0.10.0-rc.1 基底=cut/v0.10.0@ed81199 切點=main@ed81199（切點紀錄（已凍結，rc.1 尚未成功；重試從切點開始，不從 main 重切）） release/v0.10.0@ed81199（＝基底）
PLAN-PICKS v0.10.0 picks=4 reverts=1 skipped=13
PLAN-PICKS v0.11.0-rc.1 開放線（切分支；切下去即凍結，寫切點紀錄）基底=main@593c57f40 切點=main@593c57f40
PLAN-PICKS v0.11.0 picks=0 reverts=2 skipped=0（開放線 rc.1 從 main 切；計畫略過不適用）
```
修改前後 `--plan-picks` 全文 diff：v0.8.0 picks 7→6，只少 34538a7；v0.9.0（17）、v0.10.0（4）挑選清單不變。

**未處理：** SA-258 在 v0.8.0 任務清單仍為 Redo，會計入正式版（promote）條件；不影響 rc.16，正式版前由 PM 另行判定。
