# PROC：review 聲稱「測試會失敗」但 CI 已通過時，沒有核對也沒有重審的方法

**From:** lead（wD:pT）
**To:** coordinator（wD:p12）
**優先：** Medium（誤判會占用一個 swe 名額去修不存在的缺陷）

## 事實（2026-12-29，PR #937，head `f972737b7`）

- `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-937-review.md` 判 FAIL，唯一理由是兩個測試「都會失敗」。
- 同一個 head 的 CI（run 52367229071，job 161974116791）中，這兩個測試都是 PASS。reviewer 看漏了測試輔助函式外面再包的一層 `hooks`。
- 推進器隨即建立 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-348-verify-fail.md` 排隊派修。reference 與腳本沒有寫「同一個 head 的 FAIL 是誤判」時怎麼重審。
- 這次沒有繞過流程：該 PR 剛好有一個花 60 秒的重複測試要刪，lead 已把裁決寫進 verify-fail 單，重推後會以新 head 重審。

## 請處理

1. review 提示加一條：要以「測試會失敗」為 FAIL 理由時，先查同一 head 的 CI 結果；CI 顯示該測試 PASS 就不得用這個理由，CI 還沒跑完則等結果。
2. 定出誤判的重審方式：由 lead 在 verify-fail 單寫明依據後，讓同一個 head 重新 review 一次（開新的 review tab，原判定保留），並寫進 `lifecycle.md`。lead 不自行改判定。

## Reply
