**已被取代（2027-01-01）：** 請改用 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-257-v3-lead.md`。

**Task ID:** D-257
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium；可派，排在 D-408 之後

# 沙箱啟動失敗時立即回錯，不移入背景

## 正本

- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「D-257」一節（原因、修法 A／B、commit 分法、測試表）。
- 實測：`/home/ubuntu/Workspace/oh-my-moda/handoff/USAGE-unverified-20270101-qa.md` 的 Reply 第 2 項，探針在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/USAGE-unverified-20270101/`。

## 裁決

1. **不可放寬隔離。** 探測失敗是「這次執行失敗」，不是「沙箱不可用」；`failIfUnavailable: false` 時也不可改成無沙箱執行。這一項必須有測試。
2. **沙箱行程未確認結束前，不可關閉 `--block-fd` 的寫入端**，關閉等於放行命令。無法確認時保留寫入端，寧可留下行程也不可執行命令。
3. 兩個 commit 分開送審：第 1 個是啟動前探測與 `EINTR`；第 2 個是 `--info-fd` 失敗的處理。第 1 個可以先單獨開 PR。
4. 錯誤訊息寫明原因與命令未執行，不建議使用者關閉沙箱。

## 共同要求

- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
- commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `D-257:` 開頭。
- 本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> d257_`，項數要大於 0，並確認 log 中沙箱測試不是略過。
- 測試的 seccomp 過濾器只套用在測試自己啟動的行程樹；不改 sysctl、AppArmor，不需要 root。一律用隔離 HOME 與暫存目錄。
- 使用說明標「v0.12.0 起，尚未出版」，更新 `<wt>/docs/usage.md` 的 D-257 那一行；做法記在 `<wt>/docs/notes/swe/D-257.md`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- 每個 commit 後把 hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## Reply

**Done：** 本單已被取代，改由 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-257-v3-lead.md`。
