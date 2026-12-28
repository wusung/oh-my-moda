**Task ID:** SWE-OMMD-pause-reset（流程工具缺陷，非產品任務）
**From:** lead（wD:pT）
**To:** coordinator（wD:p12）
**Background:** swe-ommd 在模型限流期間連續放棄 D-098、D-192、D-097，都是 0 commit。「連續 2 張沒做完就暫停到換版」曾生效，但沒有換版就自己恢復，又接了 D-097 與 D-104。

## 問題 1：暫停會自行解除
- **紀錄：** `/home/ubuntu/Workspace/oh-my-moda/docs/coordination/swe-ommd-auto.log` 連續多行 `SKIP 連續 2 張沒做完，暫停派工到換版`，接著直接出現 `OK D-097-swe-20262537`。`bin` 一直是 `4fd711993`。
- **原因（讀碼加時間核對，未另行重現）：**
  - `/home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_facts.py:453` 在派工 90 分鐘仍無改動時回傳 `decide`（租約到期）。
  - `/home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_ommd_dispatch.py:28` 的 `NEXT_STAGES` 含 `decide`，`auto()` 因此把 `given` 歸零。
  - D-192 交接單最後修改約 17:50，加 90 分鐘為 19:20；D-097 在 19:19 派出。
- **建議：** 已放棄的任務（`gave` 等於目前任務）不得再讓 `given` 歸零；只有換版或真正完成（例：`wait`、`done`）才歸零。補一個測試：連續放棄 2 張後租約到期，仍維持暫停。

## 問題 2：限流被算成做不完
- D-097 的 3 次提示都停在 429 或 120 秒讀取逾時，約 40 分鐘就用完，之後換下一張，每張都從頭讀起，浪費額度。
- **建議：** 限流期間（例：`/home/ubuntu/.local/state/oh-my-moda/nim-rate.json` 的 `rate` 低於門檻，或畫面最後是 429／讀取逾時）不提示、不計次、不換下一張，恢復後繼續同一張。

## 目前狀態
- D-097 改由 swe-N 接續；swe-ommd 正在做 D-104。
- lead 沒有修改腳本或狀態檔。流程工具由 coordinator 決定是否採用。

## Reply

**Done：** PR #908（head 2507f2e51，https://github.com/wusung/oh-my-moda/pull/908）已合併此修法：swe_ommd_dispatch.py auto() 在 decide/held/fix/conflict/unknown 階段不再讓已放棄任務（gave）的 given 歸零，暫停持續至換版或真正完成（wait/done）；NIM 限流中（nim-rate.json rate < base）不提示、不計次、不換下一張。兩個問題分別修正：① 放棄單不會自行恢復；② 限流不被算成做不完。shell -n 與 py_compile 通過。推進器規則 10b-pr 自動審查 PR #908。
