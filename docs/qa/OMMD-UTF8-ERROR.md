# OMMD-UTF8-ERROR QA Report: grep.rs 無效 UTF-8／二進位檔案靜默略過（OMMD-UTF8-ERROR）

## Status: PASS

## PR #401

- Review：PASS（PR-401-review.md，Head 3064f9d0d3f01059c0c90795d81a4807dddc176e）
- Merge-guard：Passed（PR MERGED #401 481b607210bf587e02303645bc2264b0f800c683，以 merge commit 合入 main，本機 main 已同步）
- CI：NOREGRESS run=50497869429 base=50493593226 known=0（windows-build failure 為已知問題，BASE failed=0，known=0，非新退化）

CI Output:
```
RUN 50497869429 commit=3064f9d0d3f01059c0c90795d81a4807dddc176e branch=OMMD-UTF8-ERROR-swe-20261850
JOB changes success
JOB build-test success
JOB scripts-e2e success
JOB windows-build failure
JOB lint success
JOB fmt success
JOB deps success
JOB release-bin skipped
BASE 50493593226 failed=0
CI NOREGRESS run=50497869429 base=50493593226 known=0
```

✅ Review PASS · ✅ Merge-guard Passed · ✅ CI NOREGRESS

## PR #472（Redo）

| 檢查 | 判定 | 證據 |
|---|---|---|
| review | ✅ PASS | /home/ubuntu/Workspace/oh-my-moda/handoff/PR-472-review.md（Head 2bda83212f7d；PM Redo 範圍 4 項逐條對應） |
| merge-guard／合入 | ✅ | `PR MERGED #472 b95407b98b51baebd7112ea925833464d9898c7b` |
| CI | ✅ NOREGRESS | `CI NOREGRESS run=50566813119 base=50565125846 known=0` |
| 使用說明 | ✅ | docs/usage.md「### Grep 工具搜尋非 UTF-8 檔案（OMMD-UTF8-ERROR）」 |

QA 重驗注意（PR／review）：驗收測資 bad.txt 含 NUL，依 ripgrep 語意屬二進位檔，目錄搜尋會略過、指定單檔得空 matches＋binary note；加驗 Latin-1 需另用不含 NUL 的檔。非阻擋觀察：NUL 判定掃整檔（ripgrep 只看開頭緩衝區）。is_error 標記由 D-035 追蹤。
