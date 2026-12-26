**Task ID:** D-290
**來源：** 任務分支 `D-290-swe-20262466` 的 PR #848 review agent FAIL（head 7ec9b5d1558553dc7cb24230af3a0bcc0ef97bb7），PR https://github.com/wusung/oh-my-moda/pull/848
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-290｜實作缺陷｜代理主機名含大寫字母時修正失效。輸入 `ALL_PROXY=http://NoHost-D290.invalid:3128`（DNS 失敗，走 `reqwest` 自行讀取分支）:`proxy_hosts()` 經 `Url` 正規化存成 `nohost-d290.invalid`（oh-my-moda/crates/oh-my-moda-model/src/tls/proxy_guard.rs:204）；`reqwest` 端以 `http::Uri` 解析並原樣傳入 `NoHost-D290.invalid`（hyper-util 0.1.22 client/proxy/matcher.rs:336、client/legacy/connect/http.rs:580）；proxy_guard.rs:220 的 `*h == host` 區分大小寫而不相符，回傳原始 DNS 錯誤。結果:訊息沒有 `ALL_PROXY` 與正確格式，且進入重試，未達 AC-327-09 K5 與 D-290 的「不重試並說明變數名」。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-290` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
