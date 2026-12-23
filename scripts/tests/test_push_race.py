import json
import os
import sys
import tempfile
import unittest

sys.path.append(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "py"))
import push_race  # noqa: E402

SHA = "08e0cca5639039b5f9d49b83608d6a2f239e8d88"
HINT = ("hint: Updates were rejected because the remote contains work that you do not\n"
        "hint: have locally.\nhint: See the 'Note about fast-forwards' in 'git push --help' for details.\n")
FETCH_FIRST = f"To https://github.com/o/r.git\n ! [rejected]        {SHA} -> main (fetch first)\nerror: failed to push some refs\n" + HINT
NON_FF = f"To /tmp/o.git\n ! [rejected]        {SHA} -> main (non-fast-forward)\nerror: failed to push some refs\n" + HINT
# 2026-12-23 02:45:35 patrol.log 實際輸出
LOCK = (f"To https://github.com/o/r.git\n ! [remote rejected]     {SHA} -> main (cannot lock ref 'refs/heads/main': "
        "is at 6f33dcb113b2dbc7fdffce7471e9eb017244366b but expected 9d7860cc389e6636ef5cca934c400aba4703d672)\n"
        "error: failed to push some refs to 'https://github.com/o/r.git'\n")
TAG = " ! [rejected]        v1.0.0 -> v1.0.0 (already exists)\nerror: failed to push some refs\n"
HOOK = f" ! [remote rejected] {SHA} -> main (pre-receive hook declined)\nerror: failed to push some refs\n"
NET = "fatal: unable to access 'https://github.com/o/r.git/': Could not resolve host: github.com\n"
CRED = "remote: Invalid username or token.\nfatal: Authentication failed for 'https://github.com/o/r.git/'\n"


class Classify(unittest.TestCase):
    def test_race(self):
        self.assertEqual(push_race.race_reason(FETCH_FIRST), "fetch first")
        self.assertEqual(push_race.race_reason(NON_FF), "non-fast-forward")
        self.assertEqual(push_race.race_reason(LOCK), "cannot lock ref")
        self.assertEqual(push_race.race_reason(FETCH_FIRST.replace("-> main", "-> refs/heads/main")), "fetch first")

    def test_other(self):
        for out in (TAG, HOOK, NET, CRED, "", FETCH_FIRST + TAG,
                    FETCH_FIRST.replace("-> main", "-> mainx"), FETCH_FIRST.replace("-> main", "-> batch-1")):
            self.assertIsNone(push_race.race_reason(out), out)

    def test_summary_keeps_rejected_line(self):
        s = push_race.summary(FETCH_FIRST)
        self.assertIn(f"! [rejected] {SHA} -> main (fetch first)", s)
        self.assertIn("Note about fast-forwards", s)
        self.assertLessEqual(len(push_race.summary(LOCK * 20)), 400)
        self.assertIn("cannot lock ref", push_race.summary(LOCK))


class State(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.TemporaryDirectory()
        self.st = os.path.join(self.d.name, ".push-race.json")

    def tearDown(self):
        self.d.cleanup()

    def test_skip_then_notify_once(self):
        t = 1_000_000
        self.assertEqual(push_race.check(FETCH_FIRST, self.st, t), "SKIP fetch first")
        self.assertTrue(push_race.check(LOCK, self.st, t + 300).startswith("SKIP cannot lock ref"))
        self.assertTrue(push_race.check(FETCH_FIRST, self.st, t + 600).startswith("SKIP"))   # 剛好 10 分鐘：未超過
        n = push_race.check(FETCH_FIRST, self.st, t + 601)
        self.assertTrue(n.startswith("NOTIFY "), n)
        self.assertIn("10 分鐘", n)
        for k in (700, 3600):
            r = push_race.check(LOCK, self.st, t + k)
            self.assertTrue(r.startswith("SKIP") and "已通知 triage" in r, r)

    def test_other_leaves_state(self):
        self.assertEqual(push_race.check(TAG, self.st, 1), "OTHER")
        self.assertFalse(os.path.exists(self.st))
        push_race.check(FETCH_FIRST, self.st, 1)
        before = open(self.st).read()
        self.assertEqual(push_race.check(NET, self.st, 5000), "OTHER")
        self.assertEqual(open(self.st).read(), before)

    def test_corrupt_or_future_state_restarts(self):
        for bad in ("{", "[]", '{"since": "x"}', json.dumps({"since": 9e12})):
            with open(self.st, "w") as f:
                f.write(bad)
            self.assertEqual(push_race.check(FETCH_FIRST, self.st, 100), "SKIP fetch first", bad)
            self.assertEqual(json.load(open(self.st)), {"since": 100, "notified": False})


if __name__ == "__main__":
    unittest.main()
