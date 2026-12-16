"""scripts/py/bash_lint.py 的 unittest（拋棄式 git repo fixture）。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parents[1] / "py" / "bash_lint.py"
EFF = "2030-01-01T00:00:00+00:00"
BEFORE = "2029-12-31T12:00:00+00:00"
AFTER = "2030-01-02T12:00:00+00:00"
BASE_SH = "#!/usr/bin/env bash\nset -u\necho start\n# end\n"


class Repo:
    def __init__(self, d):
        self.d = d
        self.env = {**os.environ, "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1",
                    "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
                    "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid"}
        self.git("init", "-q", "-b", "main")
        self.write("scripts/a.sh", BASE_SH)
        self.write("README", "x\n")
        self.commit("init", BEFORE)
        self.base = self.rev("HEAD")

    def git(self, *a, date=None):
        env = dict(self.env)
        if date:
            env["GIT_AUTHOR_DATE"] = env["GIT_COMMITTER_DATE"] = date
        p = subprocess.run(["git", "-C", self.d, *a], env=env, capture_output=True, text=True, timeout=60)
        if p.returncode:
            raise AssertionError(f"git {a}: {p.stderr}")
        return p.stdout.strip()

    def rev(self, r):
        return self.git("rev-parse", r)

    def write(self, path, text):
        f = pathlib.Path(self.d, path)
        f.parent.mkdir(parents=True, exist_ok=True)
        f.write_text(text)

    def append(self, path, text):
        self.write(path, pathlib.Path(self.d, path).read_text() + text)

    def commit(self, msg, date=AFTER):
        self.git("add", "-A")
        self.git("commit", "-q", "--allow-empty", "-m", msg, date=date)
        return self.rev("HEAD")


def run_lint(repo, base, head="HEAD", *extra, eff=EFF):
    env = {**os.environ, "BASH_LINT_EFFECTIVE": eff, "GIT_CONFIG_GLOBAL": "/dev/null"}
    p = subprocess.run([sys.executable, "-I", str(SCRIPT), base, head, "--repo", repo.d, *extra],
                       env=env, capture_output=True, text=True, timeout=120)
    lines = p.stdout.strip().splitlines()
    return p.returncode, lines


class BashLintTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.r = Repo(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def lint(self, *extra, base=None, head="HEAD"):
        return run_lint(self.r, base or self.r.base, head, *extra)

    def assertFail(self, n, cats=None):
        rc, out = self.lint()
        self.assertEqual(rc, 1, out)
        self.assertEqual(out[-1], f"BASH-LINT FAIL {n}", out)
        viol = [x for x in out if x.startswith("VIOLATION ")]
        self.assertEqual(len(viol), n, out)
        if cats:
            self.assertEqual(sorted(x.split()[3] for x in viol), sorted(cats), out)
        return out

    def assertOk(self, checked=None):
        rc, out = self.lint()
        self.assertEqual(rc, 0, out)
        self.assertTrue(out[-1].startswith("BASH-LINT OK "), out)
        if checked is not None:
            self.assertEqual(out[-1], f"BASH-LINT OK {checked}")
        return out

    # ── 違規 ──
    def test_new_function_paren_form(self):
        self.r.append("scripts/a.sh", "foo() {\n  echo hi\n}\n")
        c = self.r.commit("fn")
        out = self.assertFail(1, ["function"])
        self.assertRegex(out[0], rf"^VIOLATION {c[:7]} scripts/a\.sh:5 function foo\(\) \{{$")

    def test_new_function_keyword_form(self):
        self.r.append("scripts/a.sh", "function bar {\n}\n")
        self.r.commit("fn")
        self.assertFail(1, ["function"])

    def test_tools(self):
        for i, line in enumerate(["x=$(sed -n 1p f)", "awk '{print $1}' f", "jq -r .a f", "perl -pe 1 f",
                                  "grep -P '\\d' f", "grep -oP 'a' f", "y=$(echo a | grep -qP x)"]):
            with self.subTest(line=line):
                self.tearDown(); self.setUp()
                self.r.append("scripts/a.sh", line + "\n")
                self.r.commit(f"t{i}")
                self.assertFail(1, ["tool"])

    def test_tool_words_not_false_positive(self):
        self.r.append("scripts/a.sh", 'echo "used grep -E fine"\ngrep -E x f\n')
        self.r.commit("ok")
        self.assertOk(1)

    def test_net_increase_over_5(self):
        self.r.append("scripts/a.sh", "".join(f"echo {i}\n" for i in range(6)))
        self.r.commit("net6")
        out = self.assertFail(1, ["net"])
        self.assertIn("淨增 6 行", out[0])

    def test_net_increase_5_ok_and_comments_blank_not_counted(self):
        self.r.append("scripts/a.sh", "".join(f"echo {i}\n\n# c{i}\n" for i in range(5)))
        self.r.commit("net5")
        self.assertOk(1)

    def test_net_accumulates_across_commits_and_reported_once(self):
        self.r.append("scripts/a.sh", "echo 1\necho 2\necho 3\n")
        self.r.commit("a")
        self.r.append("scripts/a.sh", "echo 4\necho 5\necho 6\n")
        self.r.commit("b")
        self.r.append("scripts/a.sh", "echo 7\n")
        self.r.commit("c")
        self.assertFail(1, ["net"])

    def test_net_modification_is_zero(self):
        self.r.write("scripts/a.sh", BASE_SH.replace("echo start", "echo begin"))
        self.r.commit("mod")
        self.assertOk(1)

    def test_new_sh_file(self):
        self.r.write("scripts/new.sh", "#!/usr/bin/env bash\necho hi\n")
        self.r.write("oh-my-moda/x/deep.sh", "echo\n")
        self.r.commit("new")
        out = self.assertFail(2, ["new-file", "new-file"])
        self.assertTrue(any("scripts/new.sh:1 new-file" in x for x in out), out)

    # ── 允許 ──
    def test_bash_ok_marker_with_reason(self):
        self.r.append("scripts/a.sh", "x=$(sed -n 1p f)   # bash-ok: 一次性過渡，TASK-1 移除\n")
        c = self.r.commit("ok")
        out = self.assertOk(1)
        self.assertIn(f"BASH-OK {c[:7]} scripts/a.sh:5 一次性過渡，TASK-1 移除", out)

    def test_bash_ok_marker_empty_reason_still_violation(self):
        self.r.append("scripts/a.sh", "x=$(sed -n 1p f)   # bash-ok:   \n")
        self.r.commit("bad")
        self.assertFail(1, ["bash-ok"])

    def test_python_call_line_allowed(self):
        self.r.append("scripts/a.sh", 'out=$(python3 -I "$ROOT/scripts/py/foo.py" sub "$x") || fail "x"\n')
        self.r.commit("py")
        self.assertOk(1)

    def test_python_call_line_with_pipe_tool_is_violation(self):
        self.r.append("scripts/a.sh", 'out=$(python3 -I "$ROOT/scripts/py/foo.py" sub | sed -n 1p)\n')
        self.r.commit("py+sed")
        self.assertFail(1, ["tool"])

    def test_comments_allowed(self):
        self.r.append("scripts/a.sh", "# foo() { sed awk jq }\n  # function x\n")
        self.r.commit("c")
        self.assertOk(1)

    def test_exempt_paths(self):
        for p in ("scripts/hooks/h.sh", "scripts/git-hooks/g.sh", "scripts/tests/t.sh", "oh-my-moda/tests/acceptance/D-1.sh"):
            self.r.write(p, "f() { sed 1p; }\n" * 1 + "".join(f"echo {i}\n" for i in range(9)))
        self.r.commit("exempt")
        self.assertOk(1)

    def test_deletion_allowed(self):
        self.r.write("scripts/b.sh", "f() {\n  sed -n 1p x\n}\n" + "".join(f"echo {i}\n" for i in range(10)))
        self.r.commit("pre", BEFORE)
        base = self.r.rev("HEAD")
        self.r.write("scripts/b.sh", "echo only\n")
        pathlib.Path(self.r.d, "scripts/a.sh").unlink()
        self.r.commit("del")
        rc, out = self.lint(base=base)
        self.assertEqual((rc, out[-1]), (0, "BASH-LINT OK 1"), out)

    # ── 時間與 merge ──
    def test_commit_before_effective_not_checked(self):
        self.r.append("scripts/a.sh", "foo() { sed 1p; }\n")
        self.r.write("scripts/old.sh", "echo\n")
        self.r.commit("old", BEFORE)
        self.assertOk(0)

    def test_effective_env_override(self):
        self.r.append("scripts/a.sh", "foo() { :; }\n")
        self.r.commit("old", BEFORE)
        rc, out = run_lint(self.r, self.r.base, "HEAD", eff="2029-01-01T00:00:00+00:00")
        self.assertEqual((rc, out[-1]), (1, "BASH-LINT FAIL 1"), out)

    def test_merge_commit_not_recounted(self):
        # 分支：生效前新增大量 bash（不查）＋生效後一個違規；merge commit 在生效後——只應有 1 筆違規
        self.r.git("checkout", "-q", "-b", "feat")
        self.r.append("scripts/a.sh", "old() { sed 1p; }\n" + "".join(f"echo {i}\n" for i in range(9)))
        self.r.commit("old", BEFORE)
        self.r.write("scripts/c.sh", "x\n")
        self.r.commit("still-old", BEFORE)
        self.r.git("checkout", "-q", "-b", "feat2", "main")
        self.r.write("README", "y\n")
        self.r.commit("main side", BEFORE)
        self.r.git("checkout", "-q", "feat")
        self.r.append("scripts/a.sh", "awk 1 f\n")
        self.r.commit("new")
        self.r.git("checkout", "-q", "main")
        self.r.git("merge", "-q", "--no-ff", "-m", "merge feat2", "feat2", date=AFTER)
        self.r.git("merge", "-q", "--no-ff", "-m", "merge feat", "feat", date=AFTER)
        out = self.assertFail(1, ["tool"])
        self.assertIn("awk 1 f", out[0])

    def test_merge_only_range_ok(self):
        self.r.git("checkout", "-q", "-b", "feat")
        self.r.append("scripts/a.sh", "old() { sed 1p; }\n")
        self.r.commit("old", BEFORE)
        self.r.git("checkout", "-q", "main")
        self.r.write("README", "z\n")
        self.r.commit("main", BEFORE)
        self.r.git("merge", "-q", "--no-ff", "-m", "merge", "feat", date=AFTER)
        self.assertOk(0)

    # ── 輸出契約 ──
    def test_error_bad_ref(self):
        rc, out = self.lint(base="nope-not-a-ref")
        self.assertEqual(rc, 2)
        self.assertTrue(out[-1].startswith("BASH-LINT ERROR "), out)

    def test_brief_one_line_first_n(self):
        self.r.append("scripts/a.sh", "".join(f"f{i}() {{ :; }}\n" for i in range(7)))
        self.r.commit("many")
        rc, out = self.lint("--brief", "5")
        self.assertEqual(rc, 1)
        self.assertEqual(len(out), 1, out)
        self.assertTrue(out[0].startswith("BASH-LINT FAIL 8 "), out)  # 7 function + 1 net
        self.assertEqual(out[0].count("；"), 4, out)

    def test_line_starting_with_plusplus_not_header(self):
        self.r.append("scripts/a.sh", "++ x\n-- y\n")
        self.r.commit("odd")
        out = self.assertOk(1)
        self.assertNotIn("VIOLATION", "".join(out))


if __name__ == "__main__":
    unittest.main()
