"""deploy_contains.py --any-slot（並行槽）與標題帶 ID commit 的祖先判定（DEPLOYED-PRECHECK-side-slot 2026-12-23）。
暫存 repo（main）＋暫存 HOME（狀態目錄 ~/.local/state/oh-my-moda、並行槽 lines/v<X.Y.Z>/deployed.json）＋暫存 handoff/；
推進器規則 6 的實際那一行（pump.sh `dm=$(… deploy_contains.py …)`）以 bash 執行，push 換成記錄呼叫。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
PY = SCRIPTS / "py" / "deploy_contains.py"


class DeploySlots(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        t = pathlib.Path(self.tmp.name)
        self.root, self.home = t / "repo", t / "home"
        self.state = self.home / ".local" / "state" / "oh-my-moda"
        self.handoff = self.root / "handoff"
        for d in (self.root, self.state, self.handoff):
            d.mkdir(parents=True)
        (self.root / "scripts").symlink_to(SCRIPTS)   # pump.sh 那行以 $ROOT/scripts/py/… 呼叫
        self.git("init", "-q", "-b", "main")
        self.write("README", "x\n")
        self.base = self.commit("init")

    def tearDown(self):
        self.tmp.cleanup()

    def git(self, *a):
        e = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@t", "GIT_COMMITTER_NAME": "t",
             "GIT_COMMITTER_EMAIL": "t@t"}
        return subprocess.run(["git", "-C", str(self.root), *a], check=True, capture_output=True, text=True,
                              env=e).stdout.strip()

    def write(self, rel, text):
        p = self.root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        with open(p, "a", encoding="utf-8") as f:
            f.write(text)

    def commit(self, msg):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", msg)
        return self.git("rev-parse", "HEAD")

    def pr_merge(self, n, branch):
        self.git("checkout", "-q", "-b", branch)
        self.write("oh-my-moda/crates/a.rs", f"{branch}\n")
        self.commit(f"{branch}: 改 a.rs")
        self.git("checkout", "-q", "main")
        self.git("merge", "-q", "--no-ff", "-m", f"Merge pull request #{n} from o/{branch}", branch)
        return self.git("rev-parse", "HEAD")

    def stamp(self, path, h, semver):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps({"hash": h[:9], "semver": semver, "bin": "ommd"}), encoding="utf-8")

    def tagged(self, h, semver, manifest=None):
        """v<semver> tag 指向 h；manifest＝合併清單的合併 sha 清單（None＝不寫清單）。"""
        self.git("tag", f"v{semver}", h)
        if manifest is not None:
            d = self.state / "release" / "manifest"
            d.mkdir(parents=True, exist_ok=True)
            (d / f"v{semver}.txt").write_text("".join(f"{m} {m}\n" for m in manifest), encoding="utf-8")

    def slot(self, h, semver, line=None):
        self.tagged(h, semver, manifest=[])
        line = line or "v" + semver.split("-")[0]
        self.stamp(self.state / "lines" / line / "deployed.json", h, semver)
        return str((self.state / "lines" / line / "bin" / "ommd").resolve())

    def cli(self, *a):
        p = subprocess.run([sys.executable, "-I", str(PY), "--root", str(self.root), *a], capture_output=True,
                           text=True, check=False, env={**os.environ, "HOME": str(self.home)})
        return p.returncode, p.stdout.strip().splitlines()

    def slot_only(self):
        """SA-100 型：main 合併後切 v0.8.0 槽（含），主執行檔是更早的部署（不含）→ (主部署, 槽執行檔)。"""
        old = self.base
        self.stamp(self.state / "deployed.json", old, "")
        m = self.pr_merge(536, "SA-100-swe-1")
        self.tagged(m, "0.8.0-rc.16", manifest=[m])
        self.stamp(self.state / "lines" / "v0.8.0" / "deployed.json", m, "0.8.0-rc.16")
        return old, str((self.state / "lines" / "v0.8.0" / "bin" / "ommd").resolve())

    def qa_ticket(self, name, ids, slot="v0.8.0", reply=""):
        body = f"**Task ID:** {name}\n執行檔 `{self.state}/lines/{slot}/bin/ommd`\n| {ids} | AC |\n\n## Reply\n{reply}"
        (self.handoff / f"{name}-qa.md").write_text(body, encoding="utf-8")

    def test_slot_only(self):
        """只在並行槽 → DEPLOY-SLOT（寫明該槽執行檔絕對路徑）、exit 3；--strict 視為已部署。"""
        old, exe = self.slot_only()
        rc, out = self.cli("--any-slot", "SA-100")
        self.assertEqual(rc, 3)
        self.assertTrue(out[0].startswith(f"DEPLOY-SLOT SA-100 只部署在並行槽 v0.8.0-rc.16（執行檔 {exe}；"), out)
        self.assertIn(f"主執行檔：標 Deployed 但不在部署 {old[:9]}", out[0])
        self.assertEqual(self.cli("--any-slot", "--strict", "SA-100")[0], 0)
        self.assertEqual(self.cli("--strict", "SA-100")[0], 1, "不帶 --any-slot 行為不變")
        self.assertEqual(self.cli("SA-100")[0], 1, "不帶 --any-slot 行為不變")

    def test_slot_open_qa_not_redispatched(self):
        """已有未結案、以該槽驗收的 qa 單涵蓋 → SLOT-QA、exit 4；結案或沒寫該槽 → 仍是 SLOT。"""
        self.slot_only()
        self.qa_ticket("RC16-accept", "SA-100")
        rc, out = self.cli("--any-slot", "SA-100")
        self.assertEqual(rc, 4)
        self.assertIn("已有未結案 qa 單", out[0])
        self.assertIn("RC16-accept-qa.md", out[0])
        self.qa_ticket("RC16-accept", "SA-100", reply="**Done：** 2026-12-23\n")
        self.assertEqual(self.cli("--any-slot", "SA-100")[0], 3, "Reply 已結案")
        self.qa_ticket("RC16-accept", "SA-100", slot="v0.9.0")
        self.assertEqual(self.cli("--any-slot", "SA-100")[0], 3, "qa 單測的是別的槽")
        self.qa_ticket("RC16-accept", "SA-1000")
        self.assertEqual(self.cli("--any-slot", "SA-100")[0], 3, "ID 邊界精確")
        (self.handoff / "RC16-accept-qa.md").unlink()
        (self.handoff / "ACCEPT-procedure-qa.md").write_text(f"SA-100 lines/v0.8.0/\n## Reply\n", encoding="utf-8")
        self.assertEqual(self.cli("--any-slot", "SA-100")[0], 3, "程序檔不算 qa 單")

    def test_nowhere_is_missing(self):
        """主執行檔與並行槽都不含 → MISSING、exit 1（照常推 lead）。"""
        self.stamp(self.state / "deployed.json", self.base, "")
        self.slot(self.base, "0.8.0-rc.1")
        self.pr_merge(1, "SA-9-swe-1")
        rc, out = self.cli("--any-slot", "SA-9")
        self.assertEqual(rc, 1)
        self.assertTrue(out[0].startswith(f"DEPLOY-MISSING SA-9 標 Deployed 但不在部署 {self.base[:9]}"))

    def test_main_in_unchanged(self):
        """在主執行檔 → DEPLOY-IN、exit 0（不查並行槽）。"""
        self.pr_merge(1, "SA-1-swe-1")
        h = self.git("rev-parse", "HEAD")
        self.stamp(self.state / "deployed.json", h, "")
        rc, out = self.cli("--any-slot", "SA-1")
        self.assertEqual((rc, out), (0, [f"DEPLOY-IN SA-1 {h[:9]} 祖先"]))

    def test_invalid_slot_ignored(self):
        """槽紀錄驗證同 stamp_ok：tag 不符、目錄名與版號不符 → 不採用。"""
        self.stamp(self.state / "deployed.json", self.base, "")
        m = self.pr_merge(1, "SA-3-swe-1")
        self.stamp(self.state / "lines" / "v0.8.0" / "deployed.json", m, "0.8.0-rc.2")   # 沒有 tag
        self.tagged(m, "0.7.0-rc.1", manifest=[m])
        self.stamp(self.state / "lines" / "v0.6.0" / "deployed.json", m, "0.7.0-rc.1")   # 目錄名不符
        self.assertEqual(self.cli("--any-slot", "SA-3")[0], 1)

    def test_newest_slot_first(self):
        """多槽都含 → 取最新版號的槽。"""
        self.stamp(self.state / "deployed.json", self.base, "")
        m = self.pr_merge(1, "SA-4-swe-1")
        self.tagged(m, "0.8.0-rc.1", manifest=[m])
        self.stamp(self.state / "lines" / "v0.8.0" / "deployed.json", m, "0.8.0-rc.1")
        self.tagged(m, "0.10.0-rc.1", manifest=[m])
        self.stamp(self.state / "lines" / "v0.10.0" / "deployed.json", m, "0.10.0-rc.1")
        rc, out = self.cli("--any-slot", "SA-4")
        self.assertEqual(rc, 3)
        self.assertIn("v0.10.0-rc.1", out[0])

    def code_commit(self, i):
        self.write("oh-my-moda/crates/u.rs", f"{i}\n")
        return self.commit(f"{i}: 改 u.rs")

    def test_title_commit_ancestor_with_manifest(self):
        """SA-153 型：沒有任務合併、標題帶 ID 的 commit 是部署的祖先，部署有合併清單 → DEPLOY-IN 祖先。"""
        self.code_commit("SA-153")
        h = self.git("rev-parse", "HEAD")
        self.tagged(h, "0.9.0-rc.5", manifest=[])
        self.stamp(self.state / "deployed.json", h, "0.9.0-rc.5")
        rc, out = self.cli("SA-153")
        self.assertEqual((rc, out), (0, [f"DEPLOY-IN SA-153 {h[:9]} 祖先"]))

    def test_title_commit_reverted_is_missing(self):
        """同型但在該線被 revert（`This reverts commit`）→ MISSING。"""
        c = self.code_commit("SA-154")
        self.git("revert", "--no-edit", c)
        h = self.git("rev-parse", "HEAD")
        self.tagged(h, "0.9.0-rc.6", manifest=[])
        self.stamp(self.state / "deployed.json", h, "0.9.0-rc.6")
        rc, out = self.cli("SA-154")
        self.assertEqual(rc, 1)
        self.assertIn(c[:9], out[0])

    def test_title_commit_reverted_by_title_no_manifest(self):
        """標題 `Revert "<原標題>"`（無 sha）也算 revert；沒有清單的部署同樣扣除。"""
        c = self.code_commit("SA-155")
        self.write("oh-my-moda/crates/u.rs", "undo\n")
        self.commit('Revert "SA-155: 改 u.rs"')
        self.stamp(self.state / "deployed.json", self.git("rev-parse", "HEAD"), "")
        rc, out = self.cli("SA-155")
        self.assertEqual(rc, 1)
        self.assertIn(c[:9], out[0])

    def pump_rule6(self, *ids):
        """執行 pump.sh 規則 6 的部署核對那一行 → (push 紀錄, 會派 qa 的 ID)。"""
        # PUMP-perf 批次後：逐 ID 的 fallback（R6_DM 空）＋ 其後的 case 分派，直到 qa_ids+= 之前
        lines = (SCRIPTS / "pump.sh").read_text(encoding="utf-8").splitlines()
        i = next(k for k, ln in enumerate(lines) if 'R6_DM[$id]-' in ln and "deploy_contains.py" in ln)
        j = next(k for k in range(i, len(lines)) if lines[k].strip() == 'qa_ids+=("$id")')
        body = "\n".join(lines[i:j])
        sh = ('push() { printf "PUSH %s %s %s\\n" "$1" "$3" "$4"; }\nqa_ids=()\ndeclare -A R6_DM=() R6_DMRC=()\n'
              f'for id in {" ".join(ids)}; do\n{body}\n  qa_ids+=("$id")\ndone\necho "QA ${{qa_ids[*]}}"\n')
        env = {**os.environ, "HOME": str(self.home), "ROOT": str(self.root), "HANDOFF_DIR": str(self.handoff),
               "LEAD": "LEAD", "RPM": "RPM", "NS": ""}
        o = subprocess.run(["bash", "-c", sh], capture_output=True, text=True, env=env, check=True).stdout
        pushes = [ln for ln in o.splitlines() if ln.startswith("PUSH ")]
        return pushes, o.splitlines()[-1].split()[1:]

    def test_pump_rule6(self):
        """只在並行槽 → 不推 lead、不派 qa、推 PM（訊息帶槽執行檔）；有未結 qa 單 → 都不做；
        兩邊都不在 → 推 lead；在主執行檔 → 派 qa。"""
        _old, exe = self.slot_only()
        self.pr_merge(2, "SA-9-swe-1")   # 都不在
        self.code_commit("SA-1")
        h = self.git("rev-parse", "HEAD")
        self.tagged(h, "0.10.0-rc.1", manifest=[])
        self.stamp(self.state / "deployed.json", h, "0.10.0-rc.1")   # 主執行檔：含 SA-1（祖先）、不含 SA-9 的合併
        pushes, qa = self.pump_rule6("SA-1", "SA-9")
        self.assertEqual(qa, ["SA-1"])
        self.assertEqual(len(pushes), 1)
        self.assertTrue(pushes[0].startswith("PUSH lead-undeployed-SA-9 LEAD "), pushes)
        # SA-100：主執行檔改回舊部署（不含）
        self.stamp(self.state / "deployed.json", self.base, "")
        pushes, qa = self.pump_rule6("SA-100")
        self.assertEqual(qa, [])
        self.assertEqual(len(pushes), 1)
        self.assertTrue(pushes[0].startswith("PUSH pm-slot-qa-SA-100 RPM "), pushes)
        self.assertIn(exe, pushes[0])
        self.qa_ticket("RC16-accept", "SA-100")
        self.assertEqual(self.pump_rule6("SA-100"), ([], []))


if __name__ == "__main__":
    unittest.main()
