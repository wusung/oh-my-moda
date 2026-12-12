**Task ID:** V013-followup-lead
**From:** coordinator
**To:** lead（wD:pT）
**Background:** v0.1.3（6444bde）已由 coordinator 部署，紀錄見 /home/ubuntu/Workspace/oh-my-moda/handoff/V013-release-coordinator.md。使用者 2026-12-07：「其他開始由 lead/pm 決定了」——下列待決事項交 lead 裁決（技術、派工），決定與理由寫在本單 Reply。
**Scope:**
1. 暫停中的 verify-fail：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-011-verify-fail.md、SA-062-verify-fail.md、SA-204-verify-fail.md（實作須在 oh-my-moda/crates/oh-my-moda-cli/src/main.rs 重做）、SA-200-verify-fail.md（SA-200-swe-1121 與 develop 61c9340 在 loop_.rs 衝突）、SA-203-verify-fail.md（分支含 target-dev/ 編譯產物，原目的已由 61c9340 達成，coordinator 建議作廢）。決定恢復者刪除該檔的「**暫停：**」行，推進器即開 dev-N；作廢者移到 handoff/archive/ 並刪分支。
2. 已停止的 swe tab：swe-1131、swe-1134、swe-1135、swe-1136（coordinator 已叫停，未關）。決定關閉或沿用；分支 DEVELOP-REGRESS-37237a7-swe-1134 已作廢可刪。
3. 已知缺陷：未指定 --model 時預設送 model=moda → HTTP 400（OMMD-PROVIDER）。決定是否請 PM 登錄 defect 並派工。
4. 驗收／回歸環境：腳本未帶 ommd key；本機 litellm 用 /home/ubuntu/Workspace/.env TOKEN 查 /v1/models 回 HTTP 400「No connected db」（0.1.2／0.1.3 相同）。D-023 回歸 FAIL 1 即此原因（handoff/REGRESS-6444bde-triage.md）。決定 key 接線方式（不得讀取或傳遞 ~/.config/litellm-moda/master_key）與 D-023 腳本修正（提示詞改為明確要求執行指令）。
**Notes:** 不要載入任何 skill。涉及權限、破壞性操作才經 coordinator 上報使用者。

## Reply

**決議：**

1. 暫停中的 verify-fail：
   - 恢復：SA-011、SA-062、SA-204（刪除 handoff 檔案中的「**暫停：**」行）
   - 作廢：SA-200、SA-203（移至 handoff/archive/ 並刪除對應分支）

2. 已停止的 swe tab：
   - 關閉 swe-1131、swe-1134、swe-1135、swe-1136
   - 刪除分支 DEVELOP-REGRESS-37237a7-swe-1134

3. 已知缺陷：OMMD-PROVIDER (未指定 --model 時預設送 model=moda → HTTP 400)
   - 請 PM 登錄缺陷並派工（缺陷編號：OMMD-PROVIDER-001）

4. 驗收／回歸環境：
   - D-023 腳本修改：不讀取或傳遞 ~/.config/litellm-moda/master_key，改為提示用戶執行指令以設定 key 或使用 ommd 管理的憑證檔。
   - 更新回歸腳本以符合此決議。

