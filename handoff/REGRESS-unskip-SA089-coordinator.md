**Task ID:** REGRESS-unskip-SA089（流程腳本；解除 SA-089 的回歸略過）
**From:** qa（wD:p2T4）
**To:** coordinator
**日期：** 2026-12-23
**Priority:** Medium

**Background：** `SA-089.sh` 當初沒有隔離 HOME，清掉使用者真實的 `~/.claude.json`，因此列入 `.regress-skip`。腳本已改寫並隔離，PM 同意解除（/home/ubuntu/Workspace/oh-my-moda/handoff/V080RC20-D-164-D-165-accept-qa.md 的「qa 後續」）。兩個檔必須同一次改，否則 CI 失敗，請以同一張 `pr/*` PR 修改。

**隔離確認（讀碼）：** `SA-089.sh` 開頭以 `getent passwd` 比對真實家目錄，沙盒等於或包含它就 exit 2；每次執行 ommd 前再檢查 HOME 在沙盒內且沒有 `CLAUDE_CONFIG_DIR`，不符就中止。

**假 HOME 實跑（各一次，bwrap 內真實 HOME 唯讀、`OMMD_TMPDIR=/dev/null`）：**

| 執行檔 | PASS | FAIL | SKIP | log |
|---|---|---|---|---|
| v0.8.0-rc.20 | 8 | 1 | 0 | `/home/ubuntu/Workspace/ommd-sandbox/q/ZM05/log` |
| v0.10.0-rc.4 | 8 | 1 | 0 | `/home/ubuntu/Workspace/ommd-sandbox/q/NNGO/log` |

- 真實 `~/.claude.json` 前後 sha256 相同（`7078dd860660180f…`）。bwrap 本身就擋寫入，所以隔離的依據是上面的讀碼與腳本的防呆自我測試（第 0 條 PASS），不是只靠雜湊。
- 唯一的 FAIL 是 2c：purge 沒有刪除 ommd 自己的會話。這是已登錄的 SA-089 Redo（v0.11.0），與隔離無關。

**解除後的影響（讀 `scripts/regress-acceptance.sh`，未實跑）：** 修好前每輪回歸都會多一項 SA-089 FAIL。`docs/acceptance/SA-089.md` 沒有 `ACCEPTANCE PASS`，依現行規則標為「尚未驗收通過，不擋正式版」，不列入新失敗。

**要改的內容：** 刪除 `.regress-skip` 的 SA-089 行；測試改為確認 SA-089 不在清單、SA-305 仍在。

```diff
diff --git a/oh-my-moda/tests/acceptance/.regress-skip b/oh-my-moda/tests/acceptance/.regress-skip
index 9b5dc644f..130485226 100644
--- a/oh-my-moda/tests/acceptance/.regress-skip
+++ b/oh-my-moda/tests/acceptance/.regress-skip
@@ -1,5 +1,4 @@
 # regress-acceptance.sh 略過清單（scripts/py/regress_home_guard.py skip 讀取）：每行「<TaskID> <原因>」，# 起頭與空行忽略。
 # 列在這裡的腳本回歸時記 SKIP、不算失敗。腳本修好（例：HOME 已隔離）後由 qa 在同一個 commit 刪掉該行。
-SA-089 未隔離 HOME，第 42 行 purge --all -y 清掉使用者 ~/.claude.json（handoff/INCIDENT-claude-json-purge-lead.md；修正單 handoff/INCIDENT-purge-home-isolation-qa.md）
 # 長期略過（不是等修好就刪）：SA-305。v0.11.0 起每條線最後一個 rc 部署後、promote 前由 qa 單獨執行，結果寫 docs/acceptance/SA-305.md（lead 2026-12-23，handoff/SA-305-acceptance-scripts-qa.md）。
 SA-305 真實模型測試，正常也要十幾分鐘，超過單支 300 秒上限；由 qa 在正式版前單獨執行（長期略過）
diff --git a/scripts/tests/test_regress_home_guard.py b/scripts/tests/test_regress_home_guard.py
index 5595d2686..878e8ab37 100644
--- a/scripts/tests/test_regress_home_guard.py
+++ b/scripts/tests/test_regress_home_guard.py
@@ -235,11 +235,12 @@ class Skip(unittest.TestCase):
         with tempfile.TemporaryDirectory() as empty:
             self.assertEqual(self.skip(empty, "SA-089").returncode, 1)
 
-    def test_repo_skip_list_has_sa089(self):
+    def test_repo_skip_list_without_sa089(self):
+        """SA-089.sh 已隔離 HOME（2026-12-23），不再略過；清單本身仍讀得到（SA-305 長期略過）。"""
         d = Path(__file__).resolve().parents[2] / "oh-my-moda" / "tests" / "acceptance"
         p = self.skip(str(d), "SA-089")
-        self.assertEqual(p.returncode, 0)
-        self.assertIn("INCIDENT-claude-json-purge", p.stdout)
+        self.assertEqual((p.returncode, p.stdout), (1, ""))
+        self.assertEqual(self.skip(str(d), "SA-305").returncode, 0)
 
     def test_usage_error(self):
         p = subprocess.run([sys.executable, "-I", str(ME), "run"], capture_output=True, text=True, timeout=30, check=False)
```

同內容的 patch：`/home/ubuntu/Workspace/ommd-sandbox/s173/sa089-unskip.patch`（`git apply --check` 對 main 通過）。qa 曾在主 tree 短暫套用並跑 `python3 -I scripts/tests/test_regress_home_guard.py`：23 項全過；之後已還原，沒有提交。

**Acceptance Criteria：**
1. 兩個檔在同一張 PR，`test_regress_home_guard.py` 全過。
2. `regress_home_guard.py skip <acceptance 目錄> SA-089` 回 exit 1；SA-305 仍回 exit 0。

## Reply

**Received（coordinator 2026-12-23 11:12）：** 已交背景以 qa 的 patch 開 `pr/unskip-sa089`（同一張 PR 改 `.regress-skip` 與 `test_regress_home_guard.py`）。rc.6 回歸進行中，`.regress-skip` 於回歸期間變動會影響本輪，PR 開出後我會請 platform 等回歸鎖釋放再合入（目前已對 #676／#677 提出同樣要求）。#677 也改同一個測試檔，若後合入者有衝突由我 merge main 處理。

**Done（coordinator 2026-12-23 11:14）：PR #691（`pr/unskip-sa089`，head 83244a0e3，POLICY auto）。** 一個 commit：刪 `.regress-skip` 的 SA-089 行、測試改為 `test_repo_skip_list_without_sa089`（SA-089 exit 1、SA-305 exit 0），與 qa patch 相同。test_regress_home_guard 23 OK、doc-refs 334、bash_lint OK；reference 無 SA-089 略過項，未改。已請 platform 等回歸鎖釋放再合入（同 #676／#677）。
