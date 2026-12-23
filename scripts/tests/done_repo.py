"""Done 稽核（done-audit.sh）相關 unittest 共用的暫存 git repo（main 分支）。非測試檔（不以 test_ 開頭）。"""
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import done_facts  # noqa: E402
import pr_lib as L  # noqa: E402


class Repo(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name) / "repo"
        self.root.mkdir()
        self.git("init", "-q", "-b", "main")
        self.write("README", "x\n")
        self.commit("init")
        self.ctx = L.Ctx(self.root)
        self._stamp = done_facts.STAMP
        done_facts.STAMP = pathlib.Path(self.tmp.name) / "deployed.json"   # 不讀真實部署紀錄

    def tearDown(self):
        done_facts.STAMP = self._stamp
        self.tmp.cleanup()

    def git(self, *a):
        env = {"GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@x", "GIT_COMMITTER_NAME": "t",
               "GIT_COMMITTER_EMAIL": "t@x", "PATH": "/usr/bin:/bin", "HOME": self.tmp.name}
        return subprocess.run(["git", "-C", str(self.root), *a], capture_output=True, text=True, env=env, check=True)

    def write(self, rel, text):
        p = self.root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8")

    def commit(self, msg):
        self.git("add", "-A")
        self.git("commit", "-q", "--allow-empty", "-m", msg)
        return self.git("rev-parse", "HEAD").stdout.strip()
