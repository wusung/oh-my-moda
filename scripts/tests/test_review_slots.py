"""審查分頁名額與去重（review_slots.py、review_state.py；2026-12-24 review 上限 3、依排隊數開）。

涵蓋：佇列 0／1／5 → 開 0／1／3（上限 3）；REVIEW_CAP 覆寫；同 PR head 不重複（含兩個執行緒同時 reserve 的鎖）；
逐分頁逾時不影響其他分頁（review_stuck.check）；狀態不明 fail closed；舊單筆格式可讀；判定綁 head；預留逾時失效。
herdr 以 L.herdr_panes／L.run 替身，不連真 herdr；spawn 以 list 收集，不真的啟動 review-start.sh。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_review_slots.py'
"""
import multiprocessing
import os
import pathlib
import sys
import tempfile
import time
import unittest
from unittest import mock

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import pr_lib as L  # noqa: E402
import review_slots as V  # noqa: E402
import review_start as RS  # noqa: E402
import review_state as S  # noqa: E402
import review_stuck as K  # noqa: E402
import pr_pump  # noqa: E402

H = [format(i, "x") * 40 for i in range(10)]   # 十六進位 head（review_state.HEAD_RE）

def _proc_reserve(root, n, head, barrier, q):
    barrier.wait()
    q.put(V.reserve(L.Ctx(root), n, head, "pr/a", panes=set())[0])


def run_procs(root, specs):
    """每個 (n, head) 一個行程，同時（barrier）呼叫 review_slots.reserve；回傳各行程的狀態。"""
    mp = multiprocessing.get_context("fork")
    barrier = mp.Barrier(len(specs))
    q = mp.Queue()
    ps = [mp.Process(target=_proc_reserve, args=(root, n, h, barrier, q)) for n, h in specs]
    for p in ps:
        p.start()
    out = [q.get(timeout=60) for _ in ps]
    for p in ps:
        p.join(60)
    return out



class Base(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.ctx = L.Ctx(pathlib.Path(self.tmp.name) / "repo")
        self.ctx.coord.mkdir(parents=True)
        self.ctx.handoff.mkdir(parents=True)
        self.ctx.pump_dir.mkdir()
        self.panes = []          # herdr pane 列表（None → 查不到）
        self.spawned = []
        self.closed = []
        self.snap = []
        env = mock.patch.dict(os.environ)
        env.start()
        self.addCleanup(env.stop)
        os.environ.pop("REVIEW_CAP", None)
        for p in (mock.patch.object(L, "herdr_panes", side_effect=lambda: self.panes),
                  mock.patch.object(L, "run", side_effect=self._run)):
            p.start()
            self.addCleanup(p.stop)

    def _run(self, cmd, timeout=120, input=None, cwd=None, env=None):
        if cmd[:3] == ["herdr", "tab", "close"]:
            self.closed.append(cmd[3])
            return 0, "", ""
        if cmd[:3] == ["herdr", "pane", "read"]:
            self.snap.append(cmd[3])
            return 0, "line\n", ""
        return 1, "", "unexpected"

    def cands(self, k, base=0):
        return [("pr/p%d" % i, str(10 + i + base), H[(i + base) % len(H)]) for i in range(k)]

    def dispatch(self, cands, now=None):
        return V.dispatch(self.ctx, cands, now or time.time(), lambda cmd: self.spawned.append(cmd))

    def recs(self):
        return S.read(self.ctx.review_rec)


class Queue(Base):
    def test_queue_0_1_5_open_0_1_3(self):
        for k, want in ((0, 0), (1, 1), (5, 3)):
            with self.subTest(queue=k):
                self.setUp_clean()
                opened, why = self.dispatch(self.cands(k))
                self.assertEqual(len(opened), want)
                self.assertEqual(len(self.spawned), want)
                self.assertEqual(why, "cap" if k > 3 else "")
                self.assertEqual(len(self.recs()), want, "每個分頁各一筆紀錄")

    def setUp_clean(self):
        self.ctx.review_rec.unlink(missing_ok=True)
        for f in self.ctx.pump_dir.glob("review-try-*"):
            f.unlink()
        self.spawned.clear()

    def test_spawn_is_reserved_mode(self):
        self.dispatch(self.cands(1))
        self.assertEqual(self.spawned[0][:3], ["bash", str(self.ctx.root / "scripts" / "review-start.sh"), "--reserved"])

    def test_batch_slot_is_one(self):
        """批次 PR 占一個名額（一個 PR head、一張 review 單）。"""
        self.dispatch([("batch-20261224-0100", "5", H[0])] + self.cands(4, base=1))
        self.assertEqual(len(self.recs()), 3)
        self.assertEqual(self.recs()[0].who, "batch-20261224-0100")

    def test_cap_override_env(self):
        for env, want in (({"REVIEW_CAP": "1"}, 1), ({"REVIEW_CAP": "5"}, 5), ({"REVIEW_CAP": "0"}, 0), ({"REVIEW_CAP": "x"}, 3), ({}, 3)):
            with self.subTest(env=env):
                self.setUp_clean()
                with mock.patch.dict(os.environ, env):
                    opened, _ = self.dispatch(self.cands(6))
                self.assertEqual(len(opened), want)

    def test_running_tabs_reduce_free_slots(self):
        self.panes = [{"pane_id": "wD:p1", "tab_id": "t1"}]
        self.ctx.review_rec.write_text(f"4 {H[9]} wD:p1 {int(time.time())} pr/x\n")
        opened, why = self.dispatch(self.cands(5))
        self.assertEqual((len(opened), why), (2, "cap"), "上限 3 − 已開 1 = 2")


class Dedupe(Base):
    def test_same_pr_head_not_opened_twice(self):
        self.assertEqual(V.reserve(self.ctx, 7, H[0], "pr/a")[0], "ok")
        self.assertEqual(V.reserve(self.ctx, 7, H[0], "pr/a")[0], "dup")
        self.assertEqual(V.reserve(self.ctx, 7, H[1], "pr/a")[0], "pr_busy", "同 PR 另一 head 的分頁未結 → 拒絕（PR-<n>／單檔共用）")
        self.assertEqual(V.reserve(self.ctx, 8, H[1], "pr/b")[0], "ok", "不同 PR 不受影響")
        self.assertEqual(len(self.recs()), 2)

    def test_dispatch_same_pr_twice_opens_once(self):
        opened, _ = self.dispatch([("pr/a", "7", H[0]), ("pr/a", "7", H[0]), ("pr/b", "8", H[1])])
        self.assertEqual([n for n, _ in opened], ["7", "8"])

    def test_concurrent_reserve_same_pr_lock(self):
        """8 個行程同時預留同一 PR head（20 輪，每輪新狀態；行程各自一個 GIL，真的併發）：鎖內只有一個 ok，其餘 dup；紀錄只有一筆。"""
        for rnd in range(20):
            self.ctx.review_rec.unlink(missing_ok=True)
            out = run_procs(str(self.ctx.root), [(7, H[0])] * 8)
            with self.subTest(round=rnd):
                self.assertEqual(sorted(out), ["dup"] * 7 + ["ok"])
                self.assertEqual(len(self.recs()), 1)

    def test_concurrent_distinct_prs_respect_cap(self):
        """8 個行程同時預留不同 PR：上限 3 → 只有 3 個 ok（20 輪）。"""
        for rnd in range(20):
            self.ctx.review_rec.unlink(missing_ok=True)
            out = run_procs(str(self.ctx.root), [(10 + i, H[i]) for i in range(8)])
            with self.subTest(round=rnd):
                self.assertEqual(out.count("ok"), 3, "上限 3：併發下仍只開 3")
                self.assertEqual(out.count("cap"), 5)
                self.assertEqual(len(self.recs()), 3)

    def test_start_refuses_existing_pr_head(self):
        V.reserve(self.ctx, 7, H[0], "pr/a")
        with mock.patch.object(L, "ensure_commit", return_value=True):
            with self.assertRaises(RS.Skip) as e:
                RS.start(self.ctx, "pr/a", "7", H[0], reserved=False)
        self.assertIn("已有審查分頁", e.exception.msg)
        self.assertEqual(e.exception.code, 0)
        self.assertEqual(len(self.recs()), 1, "不另建紀錄")

    def test_lock_timeout_fails_closed(self):
        import fcntl
        with open(self.ctx.coord / ".review-started.lock", "w") as f:
            fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
            with mock.patch.object(S, "LOCK_WAIT", 0.2):
                st, why = V.reserve(self.ctx, 7, H[0], "pr/a")
        self.assertEqual(st, "state")
        self.assertIn("不開新分頁", why)
        self.assertFalse(self.ctx.review_rec.exists())


class TabTimeout(Base):
    def test_one_tab_timeout_does_not_affect_others(self):
        """分頁 A 卡住（blocked 超時）→ 只關 A、只移除 A 的紀錄；分頁 B 照常、無回收計數。"""
        now = time.time()
        self.panes = [{"pane_id": "wD:pA", "tab_id": "tA", "agent_status": "blocked"},
                      {"pane_id": "wD:pB", "tab_id": "tB", "agent_status": "working"}]
        self.ctx.review_rec.write_text(f"7 {H[0]} wD:pA {int(now - 3000)} pr/a\n8 {H[1]} wD:pB {int(now - 60)} pr/b\n")
        blk = self.ctx.pump_dir / f"review-blocked-7-{H[0][:12]}"
        blk.touch()
        os.utime(blk, (now - 1000, now - 1000))   # blocked 已 1000 秒 ≥ REVIEW_BLOCK_MAX（600）
        lines = pr_pump.review_tabs(self.ctx, "", now=now)
        self.assertEqual(self.closed, ["tA"], "只關卡住的分頁")
        self.assertEqual([r.n for r in self.recs()], ["8"], "A 的紀錄移除；B 保留")
        self.assertEqual(K.aborts(self.ctx, "7", H[0]), 1)
        self.assertEqual(K.aborts(self.ctx, "8", H[1]), 0)
        self.assertTrue(any(ln.startswith("abort\ttA\twD:pA\t7\t") for ln in lines))
        self.assertFalse(any("\tB" in ln or "wD:pB" in ln and ln.startswith("abort") for ln in lines))

    def test_per_tab_max_age(self):
        now = time.time()
        self.panes = [{"pane_id": "wD:pA", "tab_id": "tA", "agent_status": "idle"},
                      {"pane_id": "wD:pB", "tab_id": "tB", "agent_status": "idle"}]
        self.ctx.review_rec.write_text(f"7 {H[0]} wD:pA {int(now - 4000)} pr/a\n8 {H[1]} wD:pB {int(now - 100)} pr/b\n")
        with mock.patch.dict(os.environ, {"REVIEW_MAX_AGE": "2700"}):
            pr_pump.review_tabs(self.ctx, "", now=now)
        self.assertEqual(self.closed, ["tA"], "開工逾時只回收 A")
        self.assertEqual([r.n for r in self.recs()], ["8"])


class FailClosed(Base):
    def test_unreadable_state_blocks_open(self):
        self.ctx.review_rec.write_text("not a record\n")
        opened, why = self.dispatch(self.cands(3))
        self.assertEqual((opened, why), ([], "state"))
        self.assertEqual(self.spawned, [])
        self.assertTrue(L.review_running(self.ctx), "讀不到 → 視為沒有空位")

    def test_herdr_unknown_blocks_open(self):
        self.panes = None
        opened, why = self.dispatch(self.cands(3))
        self.assertEqual((opened, why), ([], "state"))
        self.assertTrue(L.review_running(self.ctx))

    def test_review_tabs_unreadable_emits_nothing(self):
        self.ctx.review_rec.write_text("x y\n")
        self.assertEqual(pr_pump.review_tabs(self.ctx, ""), [])

    def test_empty_state_is_not_unreadable(self):
        self.assertEqual(self.recs(), [])
        self.assertFalse(L.review_running(self.ctx))
        opened, _ = self.dispatch(self.cands(1))
        self.assertEqual(len(opened), 1)


class Format(Base):
    def test_legacy_single_record_readable(self):
        """舊格式（單一分頁一行）即多分頁格式的一筆；讀取不遷移，新增時保留舊行。"""
        self.panes = [{"pane_id": "wD:pA", "tab_id": "tA"}]
        self.ctx.review_rec.write_text(f"7 {H[0]} wD:pA {int(time.time())} pr/a\n")
        self.assertEqual(len(self.recs()), 1)
        self.assertEqual(V.reserve(self.ctx, 8, H[1], "pr/b")[0], "ok")
        self.assertEqual([r.n for r in self.recs()], ["7", "8"])
        self.assertEqual(self.recs()[1].pane, "-")

    def test_release_and_bind(self):
        _, _, tok = V.reserve_tok(self.ctx, 7, H[0], "pr/a")
        self.assertTrue(V.bind(self.ctx, 7, H[0], "wD:pNEW", tok))
        self.assertEqual(self.recs()[0].pane, "wD:pNEW")
        self.assertTrue(V.release(self.ctx, 7, H[0], tok))
        self.assertEqual(self.recs(), [])

    def test_token_written_and_legacy_line_readable(self):
        """紀錄帶 token（t＋16 hex）；無 token 的舊行仍可讀（tok＝空字串），who 不被吃掉。"""
        _, _, tok = V.reserve_tok(self.ctx, 7, H[0], "pr/a")
        self.assertRegex(tok, r"^t[0-9a-f]{16}$")
        self.assertEqual(self.recs()[0].tok, tok)
        self.assertEqual(self.recs()[0].who, "pr/a")
        self.ctx.review_rec.write_text(f"7 {H[0]} - {int(time.time())} pr/a {tok}\n8 {H[1]} wD:pB {int(time.time())} batch-20261224-0100\n")
        self.assertEqual((self.recs()[1].tok, self.recs()[1].who), ("", "batch-20261224-0100"))

    def test_bind_after_expiry_refused_and_does_not_rewrite_other_reservation(self):
        """(i) A 的預留逾時（建置超過 300 秒）→ 另一次 dispatch 對同 (PR, head) 預留成功（B）→ A 的 bind 必須失敗，B 原樣保留。"""
        _, _, tok_a = V.reserve_tok(self.ctx, 7, H[0], "pr/a", now=time.time() - S.STARTING_MAX - 60)
        st, _, tok_b = V.reserve_tok(self.ctx, 7, H[0], "pr/a")
        self.assertEqual(st, "ok", "A 已失效 → B 可預留")
        self.assertFalse(V.bind(self.ctx, 7, H[0], "wD:pA", tok_a), "token 已不在 → fail closed")
        recs = self.recs()
        self.assertEqual([(r.pane, r.tok) for r in recs], [("-", tok_b)], "B 不被改寫、不補寫")

    def test_live_reservation_blocks_second_reserve_same_pr_head(self):
        """(ii) 建置中（預留未滿 300 秒、或已續約）→ 同 (PR, head) 第二次預留 dup，不產生第二筆。"""
        t0 = time.time()
        _, _, tok = V.reserve_tok(self.ctx, 7, H[0], "pr/a", now=t0)
        self.assertEqual(V.reserve(self.ctx, 7, H[0], "pr/a", now=t0 + 200)[0], "dup")
        self.assertTrue(V.renew(self.ctx, 7, H[0], tok, now=t0 + 250))
        self.assertEqual(V.reserve(self.ctx, 7, H[0], "pr/a", now=t0 + 400)[0], "dup", "續約後 450 秒仍占位")
        self.assertEqual(len(self.recs()), 1)

    def test_keep_alive_renews_own_reservation(self):
        t0 = time.time()
        _, _, tok = V.reserve_tok(self.ctx, 7, H[0], "pr/a", now=t0 - 200)
        stop = V.keep_alive(self.ctx, 7, H[0], tok, every=0.05)
        time.sleep(0.3)
        stop()
        self.assertGreater(self.recs()[0].epoch, t0 - 100, "建置中續約 epoch")

    def test_bind_updates_only_own_token(self):
        """(iii) bind 只換自己 token 的那一筆；renew／release 亦然。"""
        _, _, tok_a = V.reserve_tok(self.ctx, 7, H[0], "pr/a")
        _, _, tok_c = V.reserve_tok(self.ctx, 8, H[1], "pr/b")
        self.assertTrue(V.bind(self.ctx, 7, H[0], "wD:pA", tok_a))
        self.assertEqual([(r.n, r.pane) for r in self.recs()], [("7", "wD:pA"), ("8", "-")])
        self.assertFalse(V.renew(self.ctx, 7, H[0], tok_a), "已綁定的紀錄不續約")
        self.assertTrue(V.release(self.ctx, 8, H[1], tok_c))
        self.assertEqual([r.n for r in self.recs()], ["7"])
        V.release(self.ctx, 7, H[0], tok_c)   # token 不符：不移除任何紀錄
        self.assertEqual([r.n for r in self.recs()], ["7"], "token 不符不移除")

    def test_same_pr_other_head_refused_until_released(self):
        """(a) 同 PR 編號有其他 head 的未結分頁 → pr_busy；第一個分頁移除後才允許新 head。"""
        _, _, tok0 = V.reserve_tok(self.ctx, 7, H[0], "pr/a")
        st, why, _ = V.reserve_tok(self.ctx, 7, H[1], "pr/a")
        self.assertEqual(st, "pr_busy")
        self.assertIn(H[0][:7], why)
        self.assertEqual(V.dispatch(self.ctx, [("pr/a", "7", H[1])], time.time(), lambda c: self.spawned.append(c))[0], [])
        self.assertEqual(self.spawned, [], "新 head 不得另開分頁")
        self.assertTrue(V.release(self.ctx, 7, H[0], tok0))
        self.assertEqual(V.reserve(self.ctx, 7, H[1], "pr/a")[0], "ok")

    def test_same_pr_other_head_bound_tab_blocks(self):
        """舊 head 的分頁已綁定（pane 存在）→ 新 head 仍拒絕；pane 已不在（分頁已關）→ 新 head 可開。"""
        _, _, tok0 = V.reserve_tok(self.ctx, 7, H[0], "pr/a")
        V.bind(self.ctx, 7, H[0], "wD:pA", tok0)
        self.panes = [{"pane_id": "wD:pA", "tab_id": "tA"}]
        self.assertEqual(V.reserve(self.ctx, 7, H[1], "pr/a")[0], "pr_busy")
        self.panes = []
        self.assertEqual(V.reserve(self.ctx, 7, H[1], "pr/a")[0], "ok", "分頁已不在 → 移除紀錄，新 head 可開")

    def test_dead_pane_pruned_and_verdict_saved(self):
        """分頁已不在 → 下次預留時剔除；已成立的判定先保存（record_verdict），之後仍可讀。"""
        self.ctx.review_rec.write_text(f"7 {H[0]} wD:pGONE {int(time.time()) - 900} pr/a\n")
        self.ctx.review_file(7).write_text(f"## Reply\n**Head：** {H[0]}\n**Review：** PASS\n", encoding="utf-8")
        self.panes = []
        self.assertEqual(V.reserve(self.ctx, 8, H[1], "pr/b")[0], "ok")
        self.assertEqual([r.n for r in self.recs()], ["8"])
        self.assertEqual(L.verdict_file(self.ctx, "7", H[0]).read_text().split(), ["PASS", H[0]])

    def test_stale_reservation_expires(self):
        self.ctx.review_rec.write_text(f"7 {H[0]} - {int(time.time()) - S.STARTING_MAX - 1} pr/a t0123456789abcdef\n")
        self.assertEqual(V.reserve(self.ctx, 7, H[0], "pr/a")[0], "ok", "預留逾時 → 失效，可重新預留")

    def test_verdict_bound_to_head_per_record(self):
        now = int(time.time())
        self.ctx.review_rec.write_text(f"7 {H[0]} wD:pA {now - 100} pr/a\n7 {H[1]} wD:pB {now - 100} pr/a\n")
        self.ctx.review_file(7).write_text(f"## Reply\n**Head：** {H[1]}\n**Review：** PASS\n", encoding="utf-8")
        self.assertEqual(L.review_verdict(self.ctx, "7", H[1]), "PASS")
        self.assertEqual(L.review_verdict(self.ctx, "7", H[0]), "", "判定只對應其 head")

    def test_verdict_needs_unique_record(self):
        now = int(time.time())
        self.ctx.review_rec.write_text(f"7 {H[0]} wD:pA {now - 100} pr/a\n7 {H[0]} wD:pB {now - 100} pr/a\n")
        self.ctx.review_file(7).write_text(f"## Reply\n**Head：** {H[0]}\n**Review：** PASS\n", encoding="utf-8")
        self.assertEqual(L.review_verdict(self.ctx, "7", H[0]), "", "同 PR head 兩筆 → 矛盾，不成立")


class StartExpired(Base):
    def test_start_with_expired_token_closes_tab_and_keeps_others(self):
        """預留逾時後 start 才綁定（建置超過 300 秒且續約未跑）→ bind 失敗：關閉剛建的 tab、不補寫、另一筆同 (PR, head) 紀錄原樣。"""
        _, _, tok_a = V.reserve_tok(self.ctx, 7, H[0], "pr/a", now=time.time() - S.STARTING_MAX - 60)
        _, _, tok_b = V.reserve_tok(self.ctx, 7, H[0], "pr/a")   # 另一次 dispatch 的預留（A 已失效）
        self.panes = [{"pane_id": "wD:pNEW", "tab_id": "tNEW"}]
        RD = self.ctx.coord / ".review" / "PR-7"
        with mock.patch.object(L, "ensure_commit", return_value=True), \
             mock.patch.object(RS.review_reuse, "check", return_value=(None, "")), \
             mock.patch.object(RS.review_stuck, "gated", return_value=False), \
             mock.patch.object(RS, "build", return_value=(RD, [])), \
             mock.patch.object(RS, "ticket", return_value=RD / "PR-7-review.md"), \
             mock.patch.object(RS, "herdr_json", side_effect=[{"result": {"root_pane": {"pane_id": "wD:pNEW"}}}]), \
             mock.patch.object(RS, "review_settings", return_value={}):
            RD.mkdir(parents=True, exist_ok=True)
            with self.assertRaises(RS.Skip) as e:
                RS.start(self.ctx, "pr/a", "7", H[0], reserved=True, tok=tok_a)
        self.assertIn("預留已失效", e.exception.msg)
        self.assertEqual(self.closed, ["tNEW"], "剛建的 tab 必須關閉")
        self.assertEqual([(r.pane, r.tok) for r in self.recs()], [("-", tok_b)], "B 原樣保留")

    def test_start_reserved_without_token_fails_closed(self):
        with self.assertRaises(RS.Skip):
            RS.start(self.ctx, "pr/a", "7", H[0], reserved=True, tok="")
        self.assertEqual(self.recs(), [])


if __name__ == "__main__":
    unittest.main()
