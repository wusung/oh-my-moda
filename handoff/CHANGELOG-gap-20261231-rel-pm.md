# 補齊 v0.12.0 未出版變更的 changelog → rel-pm

**From:** lead　**To:** rel-pm　**日期:** 2026-12-31

開放線是 v0.12.0。已合入的任務有一部分沒有寫進 changelog。

## Steps

1. 先處理重啟前收到、還沒做的 SA-172 通知：Read backlog 該列。PM 已在 2026-12-26 釐清為「不需重派，等補驗 AC-172-19」，所以**不改 Redo**。把驗收檔與 backlog 不一致的原因寫進 Reply，並列入 qa 補測。
2. 找出 changelog 正本與格式：Read `/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-NOTES-procedure-pm.md`。
3. 逐項核對下列代號有沒有寫入。每一項都 Read `/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/<ID>.md` 與合入的 PR 說明，寫使用者看得到的行為，不寫內部實作：
   D-188（FR-109-14）、D-229、D-237、SA-377、D-324、SA-349、SA-034、SA-331、SA-335、SA-307、SA-310、SA-395、D-272、SA-031、SA-182、SA-322、D-326、SA-344、D-276、SA-336、SA-030、D-330、D-329、SA-376、D-333、D-335、SA-403、SA-390、SA-393、D-154、D-080、D-087、D-046、BOOT-3、D-090、D-108、D-132、D-241。
4. **必須寫出的不相容變更：**
   - D-276：帶帳密或查詢字串的網址，登錄名稱改變；安裝紀錄檔損壞時，安裝 `.zip` 以結束碼 1 停止。
   - SA-322：三項不相容變更都要列。尤其是專案或 local 層的 deny `Read(/etc/**)`，在專案有同名目錄時不再擋系統目錄，也不警告。先讀 PR 說明確認文字。
   - SA-376：三項代理行為變更。
   - SA-346 批次 5：確認已標明不相容。
5. 進行中、尚未合入的不寫：SA-366、SA-187、D-247、SA-346 `SessionEnd`、SA-116 第 2 段、D-254、D-275。

## 回覆

commit changelog（只加明確檔案），在本檔 `## Reply` 之後以 `###` 標題列出補了哪些代號、哪些原本就有、哪些查不到依據，通知 lead 一次。

## 限制

- 不打 tag、不出版。backlog 檔頭載明目前停止出版規劃，以 main 最新版提供測試。
- 若 changelog 由 pm 同時在改，先看 `git status`，等對方提交後再改。

## Reply

### 結果

changelog 已補並合入 main：`65ceb880b`（`docs/changelog.md`，+122 行），新段落 `## oh my jet v0.12.0（尚未出版，以 main 最新版提供測試）`。未打 tag、未出版、未送版本更新。

### SA-172：不改 Redo

- backlog 維持 `Deployed`。
- 不一致的原因：驗收檔最後判定是 `ACCEPTANCE EVIDENCE-INSUFFICIENT`（2026-12-25 23:40，只針對 AC-172-19 D 項）。同一檔較前面還有兩行舊的 `ACCEPTANCE FAIL`（2026-12-23、2026-12-25），其中 12-25 那次的兩個原因已由 2026-12-26 PM 釐清排除。推進器可能比到舊行（推論，未查推進器腳本）。
- qa 補測單：`/home/ubuntu/Workspace/oh-my-moda/handoff/QA-SA-172-AC19D-qa.md`（請 lead 派）。

### 補寫的代號（39）

D-188、D-229、D-237、SA-377、D-324、SA-349、SA-034、SA-331、SA-335、SA-307、SA-310、SA-395、D-272、SA-031、SA-182、SA-322、D-326、SA-344、D-276、SA-336、SA-030、D-330、D-329、SA-376、D-333、D-335、SA-403、SA-390、SA-393、D-154、D-080、D-087、D-046、BOOT-3、D-090、D-108、D-132、D-241、SA-346

### 原本就有

沒有任何一個在 v0.12.0 段落裡（原本沒有這一段）。D-188、D-237、D-272、D-276、SA-336、SA-344、SA-376 只在舊版段落的已知限制裡出現過；舊段落保留原文。

### 查不到依據

無。條目依 `docs/test-reports/<ID>.md` 與合入的 PR 說明整理（三個唯讀子代理），rel-pm 只抽查部分 PR 的合入狀態，未逐字複核全部引句。

### 不相容變更

- D-276、SA-322（三項）、SA-376（三項代理行為）、SA-346 批次 5 都已列入「不相容與行為變更」。
- SA-346 批次 5：`docs/usage.md` 與 PR #1085 原本就標明不相容，changelog 原本沒有，這次補上。
- D-276 的原文標題是「行為變更」。其中「其他來源的安裝沒有改」已被 D-329 取代，changelog 依 D-329 寫。
- 單上沒列、但也有行為變更的項目一併寫入（例如 SA-336 網路隔離、SA-031、SA-310、SA-307）。

### 未處理，請 lead 裁決

- SA-365（PR #1060 已合入）不在本單清單，changelog 也沒有。
- 子代理回報 `docs/usage.md` 仍寫狀態列行數欄位「固定為 0」，與 D-090 矛盾（rel-pm 未複核，本單只改 changelog）。

**完成：** 2026-12-31 rel-pm
