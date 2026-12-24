"""scripts/py/main_push.py（推進器規則 11b：本機 main 領先 origin/main 超過寬限 → push-remote.sh，2026-12-23）。

拋棄式 bare origin＋主 tree clone＋另一個 clone（模擬 GitHub 端合入）；主 tree 的 scripts/push-remote.sh 換成假腳本
（FAKE_PUSH＝ok 真的推 main／skip／fail，每次呼叫記一行到 calls 檔）。以 subprocess 實跑，驗 stderr 狀態行、stdout 通知行。
執行：python3 -I -B -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import time
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
SCRIPT = SCRIPTS / "py" / "main_push.py"
ENV = {"GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1", "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
       "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid"}
FAKE = """#!/usr/bin/env bash
echo "$FAKE_PUSH" >> "$FAKE_CALLS"
case "$FAKE_PUSH" in
  ok) git push -q origin main:refs/heads/main 2>&1 || { echo "PUSH FAIL git push"; exit 1; }; echo "PUSH OK aaaaaaa..bbbbbbb（1 個 commit）" ;;
  skip) echo "PUSH SKIP pr-land.sh 執行中（.pr-land.lock 被持有；等 pr-land 同步）" ;;
  *) echo "PUSH FAIL gitleaks 在 x 發現疑似憑證：1"; exit 4 ;;
esac
"""


class MainPush(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        t = pathlib.Path(self.tmp.name).resolve()
        self.calls = t / "calls"
        self.env = {**os.environ, **ENV, "FAKE_PUSH": "ok", "FAKE_CALLS": str(self.calls), "MAIN_PUSH_GRACE": "120"}
        for k in ("MAIN_PUSH_RETRY", "MAIN_PUSH_DIVERGE"):
            self.env.pop(k, None)
        self.origin, self.root, self.gh = t / "origin.git", t / "repo", t / "gh"
        self.g("init", "-q", "--bare", "-b", "main", str(self.origin), cwd=t)
        self.g("clone", "-q", str(self.origin), str(self.gh), cwd=t)
        self.write(self.gh, "a.txt", "a\n")
        self.write(self.gh, ".gitignore", "docs/coordination/\nscripts/push-remote.sh\n")
        self.commit(self.gh, "base", age=3600)
        self.g("push", "-q", "origin", "main", cwd=self.gh)
        self.g("clone", "-q", str(self.origin), str(self.root), cwd=t)
        self.write(self.root, "scripts/push-remote.sh", FAKE)

    def tearDown(self):
        self.tmp.cleanup()

    def g(self, *a, cwd=None, env=None):
        return subprocess.run(["git", *a], cwd=cwd or self.root, env=env or self.env, capture_output=True, text=True, check=True).stdout.strip()

    def write(self, base, rel, text):
        p = pathlib.Path(base) / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8")

    def commit(self, base, msg, age=0):
        d = f"@{int(time.time()) - age} +0000"
        env = {**self.env, "GIT_COMMITTER_DATE": d, "GIT_AUTHOR_DATE": d}
        self.g("add", "-A", cwd=base, env=env)
        self.g("commit", "-qm", msg, cwd=base, env=env)
        return self.g("rev-parse", "HEAD", cwd=base)

    def local_commit(self, age):
        self.write(self.root, "docs/changelog.md", f"x {age}\n")
        return self.commit(self.root, "changelog", age=age)

    def run_push(self, **env):
        r = subprocess.run([sys.executable, "-I", "-B", str(SCRIPT), "--root", str(self.root)],
                           env={**self.env, **env}, capture_output=True, text=True, timeout=120)
        return r.returncode, r.stderr.strip().splitlines()[-1], [x for x in r.stdout.splitlines() if x]

    def ncalls(self):
        return len(self.calls.read_text().splitlines()) if self.calls.exists() else 0

    def origin_main(self):
        return self.g("rev-parse", "main", cwd=self.origin)

    def test_not_ahead(self):
        self.assertEqual(self.run_push(), (0, "MAIN-PUSH OK up-to-date", []))
        self.assertEqual(self.ncalls(), 0)

    def test_within_grace(self):
        self.local_commit(age=10)
        rc, last, out = self.run_push()
        self.assertEqual(rc, 0)
        self.assertTrue(last.startswith("MAIN-PUSH SKIP grace"), last)
        self.assertEqual((self.ncalls(), out), (0, []))

    def test_past_grace_pushes(self):
        c = self.local_commit(age=300)
        rc, last, out = self.run_push()
        self.assertEqual((rc, out), (0, []))
        self.assertTrue(last.startswith("MAIN-PUSH OK"), last)
        self.assertEqual((self.ncalls(), self.origin_main()), (1, c))
        self.assertEqual(self.run_push()[1], "MAIN-PUSH OK up-to-date")
        self.assertEqual(self.ncalls(), 1)

    def test_push_skip_logged(self):
        self.local_commit(age=300)
        rc, last, out = self.run_push(FAKE_PUSH="skip")
        self.assertEqual((rc, out), (0, []))
        self.assertIn("MAIN-PUSH SKIP PUSH SKIP pr-land.sh 執行中", last)
        log = (self.root / "docs/coordination/patrol.log").read_text(encoding="utf-8")
        self.assertIn("[main-push] SKIP PUSH SKIP pr-land.sh", log)

    def test_push_fail_notifies_once(self):
        c = self.local_commit(age=300)
        rc, last, out = self.run_push(FAKE_PUSH="fail")
        self.assertEqual(rc, 1)
        self.assertIn("MAIN-PUSH FAIL push-remote.sh exit 4", last)
        self.assertEqual(len(out), 1)
        k, q, p, m = out[0].split("\t")
        self.assertTrue(k.startswith("coord-mainpush-fail-"), k)
        self.assertNotIn(c[:12], k)   # key 不帶 sha（PR #708 review）
        self.assertEqual((q, p), ("1800", "wD:p12"))
        self.assertIn("gitleaks", m)
        rc, last, out2 = self.run_push(FAKE_PUSH="fail")   # 同一 sha：RETRY 內不再執行 push-remote.sh
        self.assertEqual((rc, self.ncalls()), (0, 1))
        self.assertIn("上次推送失敗", last)
        self.assertEqual(len(out2), 1)   # PR #708 第 3 輪：SKIP 仍以同一 key 重送（pump push 冷卻去重，coordinator 忙碌不遺失）
        self.assertEqual(out2[0].split("\t")[:3], [k, q, p])
        self.assertIn("gitleaks", out2[0].split("\t")[3])

    def test_push_fail_new_commit_no_retry(self):
        """PR #708 review：FAIL 後規則 11 再 commit（sha 改變），RETRY 內仍不重跑 push-remote.sh（不再推 triage）、不再通知。"""
        c1 = self.local_commit(age=300)
        rc, _, out = self.run_push(FAKE_PUSH="fail")
        self.assertEqual((rc, len(out), self.ncalls()), (1, 1, 1))
        key = out[0].split("\t")[0]
        for i in range(3):
            self.write(self.root, f"handoff/X-{i}.md", f"{i}\n")
            c = self.commit(self.root, f"handoff {i}", age=300)
            self.assertNotEqual(c, c1)
            rc, last, out = self.run_push(FAKE_PUSH="fail")
            self.assertEqual((rc, self.ncalls()), (0, 1), last)
            self.assertEqual([x.split("\t")[0] for x in out], [key])   # 只重送同一 key，不產生新 key
            self.assertIn("上次推送失敗", last)

    def test_push_fail_key_stable_after_retry(self):
        """RETRY 過後同一原因再失敗：sha 與 commit 數都變，通知 key 不變（pump 冷卻沿用）。"""
        self.local_commit(age=300)
        k1 = self.run_push(FAKE_PUSH="fail", MAIN_PUSH_RETRY="0")[2][0].split("\t")[0]
        self.write(self.root, "handoff/Y.md", "y\n")
        self.commit(self.root, "handoff", age=300)
        rc, _, out = self.run_push(FAKE_PUSH="fail", MAIN_PUSH_RETRY="0")
        self.assertEqual((rc, self.ncalls()), (1, 2))
        self.assertEqual(out[0].split("\t")[0], k1)

    def test_skip_after_fail_logged_once(self):
        """PR #708 第 3 輪：失敗後間隔 ≥1 秒連跑兩次，patrol.log 的 [main-push] SKIP 只有一行（訊息不含經過秒數）。"""
        self.local_commit(age=300)
        self.run_push(FAKE_PUSH="fail")
        for _ in range(2):
            time.sleep(1.1)
            self.assertEqual(self.run_push(FAKE_PUSH="fail")[0], 0)
        log = (self.root / "docs/coordination/patrol.log").read_text(encoding="utf-8")
        self.assertEqual(sum("[main-push] SKIP" in x for x in log.splitlines()), 1, log)
        self.assertEqual(self.ncalls(), 1)

    def test_fail_state_cleared_when_synced(self):
        self.local_commit(age=300)
        self.run_push(FAKE_PUSH="fail")
        self.g("push", "-q", "origin", "main")   # 人工推上
        self.assertEqual(self.run_push()[1], "MAIN-PUSH OK up-to-date")
        self.assertFalse((self.root / "docs/coordination/.pump/main-push-fail").exists())

    def test_cause_key_ignores_sha_and_counts(self):
        sys.path.append(str(SCRIPTS / "py"))
        import main_push
        a = main_push.cause_key("PUSH FAIL 敏感路徑須走 PR：origin/main..main（3 個 commit）abc1234def5678 的 x.sh")
        b = main_push.cause_key("PUSH FAIL 敏感路徑須走 PR：origin/main..main（4 個 commit）0123456789abcdef0123 的 x.sh")
        self.assertEqual(a, b)
        self.assertNotEqual(a, main_push.cause_key("PUSH FAIL gitleaks 在 x 發現疑似憑證：1"))

    def test_non_ff_notifies(self):
        self.local_commit(age=300)
        self.write(self.gh, "b.txt", "b\n")
        self.commit(self.gh, "github merge", age=300)
        self.g("push", "-q", "origin", "main", cwd=self.gh)
        before = self.g("rev-parse", "main")
        rc, last, out = self.run_push(MAIN_PUSH_DIVERGE="0")
        self.assertEqual((rc, out), (0, []))   # 第一次只記錄、等規則 0 同步
        self.assertIn("不是本機 main 的祖先", last)
        rc, last, out = self.run_push(MAIN_PUSH_DIVERGE="0")
        self.assertEqual(rc, 0)
        self.assertEqual(len(out), 1)
        self.assertTrue(out[0].startswith("coord-mainpush-nonff-"), out[0])
        self.assertEqual(out[0].split("\t")[2], "wD:p12")
        self.assertEqual((self.ncalls(), self.g("rev-parse", "main")), (0, before))   # 不推、不 pull／merge

    def test_non_main_branch(self):
        self.g("checkout", "-q", "-b", "feature")
        self.local_commit(age=300)
        self.g("checkout", "-q", "main")
        self.g("merge", "-q", "--ff-only", "feature")
        self.g("checkout", "-q", "feature")
        rc, last, out = self.run_push()
        self.assertEqual((rc, out, self.ncalls()), (0, [], 0))
        self.assertIn("不在 main", last)

    def test_throttle(self):
        self.assertEqual(self.run_push()[1], "MAIN-PUSH OK up-to-date")
        r = subprocess.run([sys.executable, "-I", "-B", str(SCRIPT), "--root", str(self.root), "--every", "3600"],
                           env=self.env, capture_output=True, text=True, timeout=60)
        self.assertEqual(r.stderr.strip(), "MAIN-PUSH SKIP throttled")


if __name__ == "__main__":
    unittest.main()
