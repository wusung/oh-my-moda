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

### 第二輪：lead 裁決 (1)～(4) 完成（2026-12-31）

- changelog：`f54e8a889`（`docs/changelog.md` +243／-1，併入 main）。
- usage.md 狀態列行數欄位：`c0450131f`（訊息含 D-090，只改一句，起始版本 v0.12.0）。

### 比對範圍與數量

基準是 `v0.11.0-rc.3` 與 main 的 merge-base `37f7cf48f`（v0.11.x 沒有不帶 `-rc` 的正式版 tag）。扣掉 changelog 已有條目、已隨 rc.3 出版、`pr/*` 流程分支後，待判讀 146 個代號：寫入 126 個（含 SA-365），不寫 20 個。另用 `gh pr list` 交叉核對，merge 提交沒涵蓋到的只有 #910（流程工具）。

SA-365 寫入 #1033、#1060、#1078 的使用者可見行為；並改寫 D-330 原本「不能切換到另一個供應商」那條已知限制。

### 不寫的代號與理由

- 純測試：D-047、D-107、D-190、D-286、D-298、D-306、FLAKY-d226-repeated-swaps、MAIN-CI-fail-12a727893512、MAIN-CI-fail-39782aaff0a6
- 純搬移：D-305
- 純文件：D-054、SA-184
- 流程／開發工具：D-304、D-334-work-time
- 已還原：D-044（#901 由 #902 撤回）
- 已被取代：D-204（由 SA-347 取代）
- 只修尚未出版功能的合入回歸：D-187-fix-version-stderr、D-301、REGRESS-46185a534
- 已在 v0.11.0-rc.3 段落：D-053
- `pr/*` 流程分支 53 個（沒有產品 `.rs` 改動）：architect-role-2、audit-ruled-queued、cargo-limit-2、cargo-limit-3、ci-cancel-cache、ci-diff-base、close-marker-bullet、d125-verdict、deploy-contains-reverted、done-audit-rename-path、flow-tools-v2、handoff-msg-ommd-exempt、hook-redo-next-empty-cache、hook-tab-create-timeout、lead-opus、main-direct-merge、msg-channel、no-release、ommd-live-2、ommd-read-timeout、ommd-status-shell-2、park-busy-d187、park-no-redispatch、park-scan-fix、pkill-guard、proc-hidden、pump-120s、quick-check-local、quick-test、quick-test-dispatch、rc-consent-gate、rc-consent-policy、readme-jet、redo-clarify、regress-reap、repeat-d197、review-bar-model、review-bind-isolation、review-nim、review-parallel3、review-reuse、skill-exception-rust-build-hygiene、swe-cap-auto、swe-cap-queue、swe-fix-ommd-worktree、swe-hold、swe-ommd-reload-v2、team-decides、tla、watch-files-throttle、watch-guard、work-time、work-time-15m

### 引句抽查

- 本輪子代理的 82 條引句，用腳本比對全部出現在所引 PR 的說明中（忽略空白、反引號、星號）。這只證明引句存在，不證明摘要正確。
- 對照程式（只搜尋原始碼與測試，未執行）11 項相符：D-118、D-175、D-191、D-238、D-281、D-314、D-331、SA-318、SA-347、SA-354、SA-365。
- 引句偏弱、屬判讀：SA-303、SA-316（白名單）、SA-359（背景連線）、SA-381、D-292。
- 第一輪（39 個）的引句沒有做這項腳本比對。

### 另發現（未改）

子代理回報 `docs/usage.md` 另有過期段落，rel-pm 未複核：MCP「尚未支援推送串流與重試」（約 1347 行）、SA-383 外掛「沒有提示、無法安裝」、D-292「子代理沒有 MCP 工具」。請 lead 裁決是否派文件單。

**完成：** 2026-12-31 rel-pm（第二輪）

### 第三輪：2026-12-31 合入 PR 核對，沒有缺漏

- 範圍：`gh pr list --state merged --base main` 中台北時間 2026-12-31 合入的 56 個 PR。`patrol.log` 以字串比對抓到 10 個合入編號，都在其中。
- 非 `pr/*` 的任務代號，在 v0.12.0 段落都有條目或列在第二輪的「不寫」清單；`pr/*` 分支也都在流程分支清單。
- 最晚合入時間 22:00（台北），早於第一輪 changelog 提交 22:29。
- 只核對代號層級，沒有逐 PR 重讀內容。changelog 未改。

**待辦（SA-063）：** PR 尚未合入（backlog In Progress），本次不寫。合入後補條目時，須寫明「先前版本 `plugin uninstall` 會刪除使用者的同名技能目錄」（lead 指示；寫入前對照合入的 PR 說明確認版本範圍）。
