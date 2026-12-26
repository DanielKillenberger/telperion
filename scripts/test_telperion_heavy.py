"""The queue's tests: python3 -m unittest scripts/test_telperion_heavy.py

None needs a card, large memory or the desk's own queue: each has its own state
folder, and memory, card and clock are replaced. One runs a real systemd scope
and is skipped where there is no user manager. HEAVY=<script> runs the black-box
tests against another script, which is how the one it replaced is shown red.
"""
import contextlib
import fcntl
import importlib.util
import io
import json
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
SCRIPT = os.environ.get("HEAVY", str(HERE / "telperion_heavy.py"))
spec = importlib.util.spec_from_file_location("telperion_heavy", HERE / "telperion_heavy.py")
heavy = importlib.util.module_from_spec(spec)
spec.loader.exec_module(heavy)

GB = heavy.GB
QUIET = {"total": 10240, "free": 9000, "foreign": 1000, "use": 50, "scopes": {}}

SMI = """<nvidia_smi_log><gpu>
<fb_memory_usage><total>10240 MiB</total><used>900 MiB</used><free>9000 MiB</free></fb_memory_usage>
<utilization><gpu_util>50 %</gpu_util></utilization>
<processes>APPS</processes></gpu></nvidia_smi_log>"""

SYSTEMD_RUN = """#!/bin/bash
while [[ $1 == -* ]]; do
  case $1 in
    --unit=*) unit=${1#--unit=}; unit=${unit%.scope}.scope ;;
    -p) shift; [[ $1 == MemoryMax=* ]] && max=${1//[^0-9]/} ;;
  esac
  shift
done
echo $((max << 30)) > "$FAKE/scopes/$unit"
"$@"; code=$?
rm "$FAKE/scopes/$unit"
exit $code
"""
SYSTEMCTL = """#!/bin/bash
cd "$FAKE/scopes" || exit 1
case "$2 $*" in
  list-units*) ls ;;
  show*--value*) if [[ $* == *MemoryMax* ]]; then cat "${@: -1}"; else echo 0; fi ;;
  show*) for unit in *; do
    [[ -e $unit ]] && printf 'Id=%s\\nMemoryMax=%s\\nMemoryCurrent=0\\nControlGroup=/none\\n\\n' "$unit" "$(cat "$unit")"
  done ;;
esac
exit 0
"""
FREE = """#!/bin/bash
unit=1; [[ $1 == -b ]] && unit=$((1 << 30))
echo "total used free shared buff/cache available"
echo "Mem: $((64 * unit)) 0 0 0 0 $((14 * unit))"
"""


def eventually(check, seconds=8):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if check():
            return True
        time.sleep(0.05)
    return False


class FakeDesk:
    """A desk with 62 GB, `free` of them available, and a clock the test moves."""

    def __init__(self, free=20, card=QUIET):
        self.free, self.card_now, self.clock, self.running = free, card, 1_000_000, {}

    def now(self):
        return self.clock

    def memory(self):
        return 62 * GB, self.free * GB

    def scopes(self):
        return self.running

    def card(self):
        return self.card_now


class OwnState(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.at = Path(folder.name)
        self.env = {"TELPERION_HEAVY_STATE": str(self.at / "state")}
        self.files = heavy.Files(self.env)


def job(pid, since, mem, card=False, vram=0, share=False):
    return {"pid": pid, "since": since, "mem": mem, "card": card or share, "vram": vram,
            "share": share, "unit": f"u{pid}"}


class Turns(unittest.TestCase):
    def test_a_stream_of_small_jobs_cannot_hold_a_large_one_back(self):
        """10 GB free; 4 GB jobs of 6 minutes arrive every minute; one asks for 8."""
        large, starts = job(1, 0, 8), {}
        waiting, running = [large], [(180, 6)]  # something runs when the large one arrives
        for minute in range(40):
            now = minute * 60
            running = [(end, mem) for end, mem in running if end > now]
            waiting.append(job(100 + minute, now + 1, 4))
            for one in list(waiting):
                free = 10 - sum(mem for _, mem in running)
                if heavy.refusal(waiting, one["pid"], free, None, None, now) is None:
                    waiting.remove(one)
                    running.append((now + 360, one["mem"]))
                    starts[one["pid"]] = minute
            if large["pid"] in starts:
                break
        small = [minute for pid, minute in starts.items() if pid != 1]
        self.assertTrue(small, "younger jobs pass at first")
        self.assertLess(max(small), 10, "none passes once the oldest waited 10 minutes")
        self.assertLessEqual(starts[1], 16, "it starts when the last that passed ends")

    def test_an_older_job_that_can_start_goes_first(self):
        waiting = [job(1, 0, 6), job(2, 1, 6)]
        self.assertIsNone(heavy.refusal(waiting, 1, 10, None, None, 5))
        self.assertIn("memory", heavy.refusal(waiting, 2, 10, None, None, 5))

    def test_what_the_oldest_needs_is_kept_for_it_after_ten_minutes(self):
        waiting = [job(1, 0, 8, card=True), job(2, 1, 4), job(3, 2, 1, card=True)]
        # The card is free and only memory is short: nobody else gets either.
        self.assertIsNone(heavy.refusal(waiting, 2, 5, QUIET, None, 599))
        self.assertIn("memory", heavy.refusal(waiting, 2, 5, QUIET, None, 600))
        self.assertIsNone(heavy.refusal(waiting, 3, 5, QUIET, None, 599))
        self.assertIn("card", heavy.refusal(waiting, 3, 5, QUIET, None, 600))

    def test_an_overdue_job_lends_its_memory_while_the_card_is_all_it_lacks(self):
        """10 GB free; the oldest wants 8 and the card, which is held to minute 30, and
        4 GB jobs of 6 minutes arrive every minute."""
        oldest, starts, waiting, running = job(1, 0, 8, card=True), {}, [], []
        waiting.append(oldest)
        for minute in range(60):
            now = minute * 60
            running = [(end, mem) for end, mem in running if end > now]
            waiting.append(job(100 + minute, now + 1, 4))
            for one in list(waiting):
                free = 10 - sum(mem for _, mem in running)
                held = heavy.ALONE if minute < 30 else None
                if heavy.refusal(waiting, one["pid"], free, QUIET, held, now) is None:
                    waiting.remove(one)
                    running.append((now + 360, one["mem"]))
                    starts[one["pid"]] = minute
            if 1 in starts:
                break
        lent = [minute for pid, minute in starts.items() if pid != 1 and 10 < minute < 30]
        self.assertGreater(len(lent), 2, "others start while it waits for the card")
        self.assertLessEqual(starts[1], 30 + heavy.CARD_MINUTES, "it still gets its memory")
        self.assertIn("memory", heavy.refusal([oldest, job(2, 1, 4)], 2, 6, QUIET, heavy.ALONE, 600),
                      "nothing is lent once it lacks memory too")

    def test_shared_jobs_hold_the_card_together_while_their_video_memory_fits(self):
        one, two, alone = job(1, 0, 1, share=True, vram=3), job(2, 1, 1, share=True, vram=3), job(3, 2, 1, card=True)
        for held, starts in ((None, True), (heavy.SHARED, True), (heavy.ALONE, False)):
            self.assertEqual(heavy.refusal([one], 1, 9, QUIET, held, 0) is None, starts)
            self.assertEqual(heavy.refusal([alone], 3, 9, QUIET, held, 0) is None, held is None)
        # 8.8 GB free: the first took 1 of its 3, so 6.8 are left; two more jobs and a margin need 7.
        card = heavy.unclaimed({**QUIET, "scopes": {"u9": 1024}}, [job(9, 0, 1, share=True, vram=3)])
        self.assertIsNone(heavy.refusal([one, two], 1, 9, card, heavy.SHARED, 0))
        self.assertIn("3.8 GB free of the 4", heavy.refusal([one, two], 2, 9, card, heavy.SHARED, 0))

    def test_a_job_that_needs_the_card_alone_is_not_starved_by_shared_ones(self):
        waiting = [job(1, 0, 1, card=True), job(2, 1, 1, share=True, vram=1)]
        self.assertIsNone(heavy.refusal(waiting, 2, 9, QUIET, heavy.SHARED, 599))
        self.assertIn("card", heavy.refusal(waiting, 2, 9, QUIET, heavy.SHARED, 600))

    def test_the_queue_steps_back_from_a_card_the_owner_uses(self):
        waiting = [job(1, 0, 1, card=True, vram=4)]
        self.assertIsNone(heavy.refusal(waiting, 1, 9, QUIET, None, 0))
        game = {**QUIET, "foreign": 6000}
        self.assertIn("other programs", heavy.refusal(waiting, 1, 9, game, None, 0))
        full = {**QUIET, "free": 4000}
        self.assertIn("needs", heavy.refusal(waiting, 1, 9, full, None, 0))
        self.assertIn("no reading", heavy.refusal(waiting, 1, 9, {}, None, 0))
        self.assertIsNone(heavy.refusal(waiting, 1, 9, None, None, 0), "a desk without a card")


class Ranks(OwnState):
    """Which rank a job gets, and what the queue and `status` make of it."""

    def setUp(self):
        super().setUp()
        self.desk, self.children = FakeDesk(), []
        self.addCleanup(lambda: [(child.kill(), child.wait()) for child in self.children])
        self.git = ""  # what `git worktree list` prints
        output = mock.patch.object(heavy, "output", lambda *_: self.git)
        output.start()
        self.addCleanup(output.stop)

    def ticket(self, place, since, state="waiting", **more):
        """A ticket held by a process of its own; its number."""
        self.children.append(subprocess.Popen(["sleep", "60"]))
        pid = self.children[-1].pid
        heavy.save(self.files, {**job(pid, self.desk.clock + since, 8), "born": heavy.born(pid), "state": state,
                                "worktree": place, "command": "x", "minutes": None, "ranked": True, **more})
        return pid

    def call(self, *argv):
        out, told = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(told):
            code = heavy.main([str(word) for word in argv], self.desk, self.files)
        return code or 0, out.getvalue() + told.getvalue()

    def order(self):
        """The waiting jobs' numbers as `status` lists them."""
        lines = self.call("status")[1].split("Waiting:")[1].split("Ranks:")[0].splitlines()[1:]
        return [int(line.split(":")[0]) for line in lines]

    def test_first_and_last_worktrees_and_jobs_and_back(self):
        a, b, c = (self.ticket(f"/w/{name}", since) for since, name in enumerate(("aa", "bb", "cc")))
        self.assertEqual(self.order(), [a, b, c])
        self.assertEqual(self.call("first", "/w/cc")[0], 0)
        self.assertEqual(self.call("last", "aa")[0], 0)
        self.assertEqual(self.order(), [c, b, a])
        late = self.ticket("/w/cc", 9)
        self.assertEqual(self.order(), [c, late, b, a], "one queued later has the rank too")
        self.call("last", c)
        self.assertEqual(self.order(), [late, b, a, c], "a job's own rank goes before its worktree's")
        self.assertIn("first, as its worktree", self.call("normal", c)[1])
        self.assertEqual(self.order(), [c, late, b, a])
        self.call("normal", "cc")
        self.call("normal", "aa")
        self.assertEqual(self.order(), [a, b, c, late])

    def test_a_rank_ends_by_itself_and_starts_anew_when_set_again(self):
        a, b = self.ticket("/w/aa", 0), self.ticket("/w/bb", 1)
        self.call("first", "bb")
        self.desk.clock += 3 * 3600
        self.assertIn("first, 60 min left  /w/bb", self.call("status")[1])
        self.call("first", "bb")
        self.desk.clock += 4 * 3600 - 1
        self.assertEqual(self.order(), [b, a])
        self.desk.clock += 1
        self.assertEqual(self.order(), [a, b])
        self.assertIn("Ranks: none", self.call("status")[1])
        self.call("first", b, "--hours", "24")
        self.assertIn(f"first, 1440 min left  job {b}", self.call("status")[1])
        for hours in ("0", "25"):
            with self.assertRaises(SystemExit):
                self.call("first", "bb", "--hours", hours)

    def test_a_rank_set_while_another_call_looks_for_its_worktree_is_kept(self):
        a, b, c = (self.ticket(f"/w/{name}", since) for since, name in enumerate(("aa", "bb", "cc")))
        find = heavy.find_worktree

        def slowly(name, known):
            if name == "bb":
                self.desk.clock += 120
                self.call("first", "cc", "--hours", "24")
            return find(name, known)
        with mock.patch.object(heavy, "find_worktree", slowly):
            self.call("first", "bb")
        self.assertEqual(self.order(), [b, c, a])

    def test_a_missing_or_damaged_file_holds_no_ranks(self):
        a, b = self.ticket("/w/aa", 0), self.ticket("/w/bb", 1)
        for text in (None, "", "{", "[1]", "3", '{"/w/bb": 1}', '{"/w/bb": ["first"]}',
                     '{"/w/bb": ["first", "x"]}', '{"/w/bb": ["first", 1e999]}',
                     f'{{"/w/bb": ["first", {self.desk.clock + 60}], "/w/aa": ["2nd", 1]}}',
                     '{"/w/bb": [[], 9e9]}', "\0\0"):
            with self.subTest(text):
                if text is not None:
                    self.files.ranks.write_text(text)
                self.assertEqual(self.order(), [a, b])
        self.call("first", "bb")
        self.assertEqual(self.order(), [b, a], "and a new rank replaces it")

    def test_a_name_must_fit_one_worktree(self):
        self.ticket("/w/pine-one", 0)
        running = self.ticket("/w/pine-two", 1, state="running")
        code, told = self.call("first", "pine-")
        self.assertEqual(code, 1)
        self.assertIn("'pine-' fits 2 worktrees\n  /w/pine-one\n  /w/pine-two", told)
        for name in ("no-such-tree", "", running, 1):
            with self.subTest(name):
                code, told = self.call("first", name)
                self.assertEqual(code, 1)
                self.assertIn(f"no waiting job {name}" if name in (running, 1) else f"{name!r} fits no worktrees",
                              told)
        self.assertFalse(self.files.ranks.exists())
        self.ticket("/w/pine", 2)
        self.assertIn("/w/pine\n", self.call("first", "/w/pine")[1], "a whole path is never ambiguous")

    def test_a_folder_is_named_by_its_path_before_any_job_is_queued(self):
        tree, scratch = self.at / "tree", self.at / "scratch"
        for folder in (tree / ".git", tree / "src", scratch):
            folder.mkdir(parents=True)
        self.ticket(f"{scratch}-two", 0)
        self.ticket(f"{scratch}/child", 0)
        self.assertIn(f"{tree}\n", self.call("first", tree / "src")[1])
        with mock.patch.dict(os.environ, {"PATH": ""}):  # git is asked only where there is one
            self.assertIn(f"{scratch}\n", self.call("first", f"{scratch}/")[1])
        late = self.ticket(str(scratch), 5)
        self.assertEqual(self.order()[0], late)

    def test_a_worktree_of_this_checkout_is_known_before_its_first_job(self):
        self.git = "worktree /w/new-one\nHEAD 1\n\nworktree /w/other\n"
        self.assertIn("/w/new-one\n", self.call("first", "new-")[1])

    def test_jobs_of_the_script_before_ranks_keep_their_order(self):
        a, b = (self.ticket(f"/w/{name}", since, ranked=None) for since, name in enumerate(("aa", "bb")))
        self.call("first", "bb")
        self.assertEqual(self.order(), [a, b], "the younger one will not go first")
        self.assertIn("keeps its turn", self.call("first", b)[1])

    def test_a_job_never_waits_for_a_younger_one_that_knows_no_ranks(self):
        """That one waits for every older job, so each would wait for the other."""
        new, old = self.ticket("/w/aa", 0, card=True), self.ticket("/w/bb", 1, card=True, ranked=None)
        for call in (("first", "bb"), ("last", "aa")):
            self.call(*call)
            self.assertEqual(self.order(), [new, old], call)
            jobs = heavy.in_order(heavy.tickets(self.files, {}), heavy.ranks_in_force(self.files, self.desk.clock))
            self.assertIsNone(heavy.refusal(jobs, new, 20, QUIET, None, self.desk.clock))
        ranked = self.ticket("/w/cc", 2)
        self.call("first", ranked)
        self.assertEqual(self.order(), [ranked, new, old])

    def test_a_first_job_that_arrives_late_gets_the_kept_room(self):
        """5 GB free: neither 8 GB job fits, and a 4 GB one does."""
        old, late = self.ticket("/w/aa", 0), self.ticket("/w/bb", 1200, card=True)
        small = self.ticket("/w/cc", 1300, mem=4)
        self.call("first", "bb")
        jobs = heavy.in_order(heavy.tickets(self.files, {}),
                              heavy.ranks_in_force(self.files, self.desk.clock))
        self.assertEqual([one["pid"] for one in jobs], [late, old, small])

        def why(pid, free, minute, held=None):
            return heavy.refusal(jobs, pid, free, QUIET, held, self.desk.clock + minute * 60)
        self.assertIsNone(why(small, 5, 29), "the oldest is overdue, but it is not the head")
        self.assertIn("memory", why(small, 5, 30), "now the head is")
        self.assertIsNone(why(old, 9, 30, heavy.ALONE), "the head lacks only the card, which this one does not take")
        self.assertIsNone(why(late, 8, 22))
        self.assertIn("memory", why(old, 8, 22), "what the head can start with is left to it")


class Card(unittest.TestCase):
    def test_each_scope_s_memory_counts_whatever_kind_of_process_took_it(self):
        apps = "".join(f"<process_info><pid>{pid}</pid><type>{kind}</type><used_memory>{taken}</used_memory>"
                       "</process_info>" for pid, kind, taken in (
                           (1, "G", "200 MiB"), (2, "C+G", "300 MiB"), (3, "G", "150 MiB"), (2, "C", "N/A")))
        groups = {"1": b"0::/app.slice/telperion-heavy-7.scope\n", "2": b"0::/app.slice/telperion-heavy-7.scope\n"}
        with mock.patch.object(heavy, "output", lambda *_: SMI.replace("APPS", apps)), \
                mock.patch.object(heavy, "proc", lambda pid, name: groups.get(pid, b"") if name == "cgroup" else b""), \
                mock.patch.object(heavy.shutil, "which", lambda _: "nvidia-smi"):
            self.assertEqual(heavy.Desk().card(), {"total": 10240, "free": 9000, "foreign": 400, "use": 50,
                                                   "scopes": {"telperion-heavy-7.scope": 500}})
        with mock.patch.object(heavy, "output", lambda *_: None), \
                mock.patch.object(heavy.shutil, "which", lambda _: "nvidia-smi"):
            self.assertEqual(heavy.Desk().card(), {}, "no reading")


class CommandLine(OwnState):
    def parsed(self, *argv):
        _, options, command = heavy.parse(list(argv), self.files)
        return options, command

    def test_the_old_form_is_a_card_job(self):
        lock = str(self.files.card)
        for old in (["flock", lock], ["flock", "-o", lock], ["/usr/bin/flock", "--close", lock]):
            options, command = self.parsed("5", "--threads", "3", "--", *old, "cargo", "test")
            self.assertEqual((options.card, options.minutes, command), (True, 10, ["cargo", "test"]))
        options, command = self.parsed("5", "--", "env", "A=1", "flock", "-o", lock, "x")
        self.assertEqual((options.card, command), (True, ["env", "A=1", "x"]))
        for other in (["flock", "-o", "/other", "x"], ["cat", lock], ["flock", lock, "-c", "x"],
                      ["printf", "%s", "flock", "-o", lock, "x"], ["env"], ["env", "A=1"]):
            options, command = self.parsed("5", "--", *other)
            self.assertEqual((options.card, command), (False, other))

    def test_a_shared_job_names_its_video_memory_or_gets_the_default(self):
        for argv, vram in ((["--share"], heavy.SHARED_GPU), (["--card", "--share", "--gpu", "1"], 1)):
            options, _ = self.parsed("5", *argv, "--", "x")
            self.assertEqual((options.card, options.share, options.gpu), (True, True, vram))
        options, _ = self.parsed("5", "--card", "--", "x")
        self.assertEqual((options.card, options.share, options.gpu), (True, False, 0))

    def test_what_is_refused(self):
        for each in heavy.SIGNALS:
            self.addCleanup(signal.signal, each, signal.getsignal(each))
        for argv in (["8", "--card", "--minutes", "31", "--", "x"], ["8", "--minutes", "5", "--", "x"],
                     ["8", "--card"], ["0", "--", "x"], ["61", "--", "x"],
                     ["8", "--gpu", "10", "--", "x"]):
            with self.subTest(argv), contextlib.redirect_stderr(io.StringIO()):
                with self.assertRaises(SystemExit) as refused:
                    heavy.main(argv, FakeDesk(), self.files)
                self.assertEqual(refused.exception.code, 2)


class Whole(OwnState):
    """The script as builders call it, with systemd, free and the card faked."""

    def setUp(self):
        super().setUp()
        (self.at / "scopes").mkdir()
        (self.at / "bin").mkdir()
        fakes = {"systemd-run": SYSTEMD_RUN, "systemctl": SYSTEMCTL, "free": FREE,
                 "nvidia-smi": f"#!/bin/bash\necho '{SMI}'\n"}
        for name, text in fakes.items():
            (self.at / "bin" / name).write_text(text)
            (self.at / "bin" / name).chmod(0o755)
        self.env = {**os.environ, **self.env, "FAKE": str(self.at), "XDG_RUNTIME_DIR": str(self.at),
                    "TELPERION_HEAVY_RESERVE": "2", "PATH": f"{self.at}/bin:{os.environ['PATH']}"}
        self.env.pop("TELPERION_CARD", None)
        self.lock = str(self.files.card)

    def heavy(self, *argv):
        child = subprocess.Popen([SCRIPT, *argv], env=self.env, cwd=self.at, start_new_session=True,
                                 stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

        def end():
            with contextlib.suppress(ProcessLookupError):
                os.killpg(child.pid, signal.SIGKILL)
            child.wait()
        self.addCleanup(end)
        return child

    def marks(self, name, then="sleep 60"):
        return ["bash", "-c", f"touch {self.at}/{name}; {then}"]

    def running(self, name):
        """A job that leaves its mark and ends once `done` is there."""
        return ["--", *self.marks(name, f"while [ ! -e {self.at}/done ]; do sleep 0.1; done")]

    def ran(self, name, seconds=8):
        return eventually((self.at / name).exists, seconds)

    def test_a_job_that_waits_for_the_card_leaves_its_memory_to_others(self):
        """12 GB: 2 run with the card, 8 wait for it, and 8 that need no card start."""
        self.heavy("2", "--", "flock", "-o", self.lock, *self.marks("first"))
        self.assertTrue(self.ran("first"))
        self.heavy("8", "--", "flock", "-o", self.lock, *self.marks("second"))
        time.sleep(4)
        self.heavy("8", "--", *self.marks("third"))
        self.assertTrue(self.ran("third"), "the job that needs no card waits for memory")
        self.assertFalse((self.at / "second").exists())

    def test_a_direct_user_of_the_lock_and_a_card_job_exclude_each_other(self):
        with open(self.lock, "a") as direct:
            fcntl.flock(direct, fcntl.LOCK_EX)
            self.heavy("1", "--card", "--", *self.marks(
                "card", f"readlink /proc/self/fd/* > {self.at}/open; touch {self.at}/read; "
                f"while [ ! -e {self.at}/done ]; do sleep 0.1; done"))
            self.assertFalse(self.ran("card", 3))
        self.assertTrue(self.ran("read"))
        with open(self.lock, "a") as direct:
            with self.assertRaises(BlockingIOError):
                fcntl.flock(direct, fcntl.LOCK_EX | fcntl.LOCK_NB)
            self.assertNotIn(".lock", (self.at / "open").read_text())
            (self.at / "done").touch()

            def free():
                with contextlib.suppress(BlockingIOError):
                    fcntl.flock(direct, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    return True
            self.assertTrue(eventually(free))

    def test_shared_jobs_run_together_and_hold_the_lock_against_the_rest(self):
        self.heavy("1", "--share", *self.running("one"))
        self.heavy("1", "--share", *self.running("two"))
        self.assertTrue(self.ran("one") and self.ran("two"))
        with open(self.lock, "a") as direct:
            fcntl.flock(direct, fcntl.LOCK_SH | fcntl.LOCK_NB)  # held shared, so this gets it
            fcntl.flock(direct, fcntl.LOCK_UN)
            with self.assertRaises(BlockingIOError):
                fcntl.flock(direct, fcntl.LOCK_EX | fcntl.LOCK_NB)
        self.heavy("1", "--card", *self.running("alone"))
        self.assertFalse(self.ran("alone", 3))
        (self.at / "done").touch()
        self.assertTrue(self.ran("alone"), "it starts once both have ended")

    def test_a_shared_job_waits_for_one_that_has_the_card_alone(self):
        self.heavy("1", "--card", *self.running("alone"))
        self.assertTrue(self.ran("alone"))
        self.heavy("1", "--share", *self.running("shared"))
        self.assertFalse(self.ran("shared", 3))
        (self.at / "done").touch()
        self.assertTrue(self.ran("shared"))

    def test_cancel_ends_the_job_with_that_number_and_no_other(self):
        ends = self.heavy("1", "--card", *self.running("ends"))
        self.assertTrue(self.ran("ends"))
        waits, stays = (self.heavy("1", "--card", *self.running(name)) for name in ("waits", "stays"))
        tickets = [self.files.jobs / f"{child.pid}.json" for child in (waits, stays)]
        self.assertTrue(eventually(lambda: all(ticket.exists() for ticket in tickets)))
        self.assertEqual(self.heavy("cancel", str(waits.pid)).wait(10), 0)
        self.assertEqual(waits.wait(10), 128 + signal.SIGTERM)
        self.assertIsNone(ends.poll())
        self.assertEqual(self.heavy("cancel", str(ends.pid)).wait(10), 0)
        self.assertEqual(ends.wait(10), 128 + signal.SIGTERM)
        self.assertTrue(self.ran("stays"), "the one left gets the card")
        self.assertFalse((self.at / "waits").exists())
        self.assertEqual(self.heavy("cancel", "1").wait(10), 1)

    def test_a_rank_reaches_the_jobs_that_already_wait(self):
        self.heavy("1", "--card", *self.running("holds"))
        self.assertTrue(self.ran("holds"))
        older = self.heavy("1", "--card", "--", *self.marks("older"))
        self.assertTrue(eventually((self.files.jobs / f"{older.pid}.json").exists))
        younger = self.heavy("1", "--card", "--", *self.marks("younger"))
        self.assertTrue(eventually((self.files.jobs / f"{younger.pid}.json").exists))
        self.assertEqual(self.heavy("first", str(younger.pid)).wait(10), 0)
        (self.at / "done").touch()
        self.assertTrue(self.ran("younger"))
        self.assertFalse((self.at / "older").exists())

    def test_a_queue_process_told_to_end_ends_its_job(self):
        child = self.heavy("1", "--card", "--", *self.marks("up", "exec sleep 60"))
        self.assertTrue(self.ran("up"))
        child.terminate()
        self.assertEqual(child.wait(10), 128 + signal.SIGTERM)
        self.assertEqual(list(self.files.jobs.iterdir()), [])
        self.assertEqual(heavy.log_lines(self.files)[0][0]["exit"], 128 + signal.SIGTERM)

    def test_learned_history_admits_two_jobs_together_while_keeping_their_cap(self):
        """12 GB free after 2 GB reserve: two 8 GB jobs would not fit on their caps,
        but past runs peaking at 1.5 GB let both run concurrently with MemoryMax=8G."""
        cmd = " ".join(self.marks("one", f"while [ ! -e {self.at}/done ]; do sleep 0.1; done"))
        seed = {"ended": int(time.time()) - 60, "worktree": str(self.at), "command": cmd,
                "waited": 0, "ran": 60, "asked_gb": 8, "peak_gb": 1.5, "card": False,
                "asked_gpu_gb": 0, "peak_gpu_gb": None, "exit": 0, "limit": False}
        self.files.log.write_text(json.dumps(seed) + "\n")
        # Both jobs run the same work signature (file path arg normalized via bash script).
        script = self.at / "job.sh"
        script.write_text(f"#!/bin/bash\ntouch \"$1\"\nwhile [ ! -e {self.at}/done ]; do sleep 0.1; done\n")
        script.chmod(0o755)
        seed["command"] = f"bash {script} {self.at}/prev.txt"
        self.files.log.write_text(json.dumps(seed) + "\n")
        a = self.heavy("8", "--", "bash", str(script), str(self.at / "a.txt"))
        b = self.heavy("8", "--", "bash", str(script), str(self.at / "b.txt"))
        self.assertTrue(self.ran("a.txt") and self.ran("b.txt"), "both run concurrently using history")
        caps = [int(p.read_text()) for p in (self.at / "scopes").iterdir()]
        self.assertEqual(caps, [8 * GB, 8 * GB], "each scope keeps its full 8 GB cap")
        (self.at / "done").touch()
        self.assertEqual((a.wait(10), b.wait(10)), (0, 0))
        lines = heavy.log_lines(self.files)[0][1:]
        self.assertEqual(len(lines), 2)
        for line in lines:
            self.assertIn("wait_mem", line)
            self.assertIn("wait_card", line)
            self.assertIn("wait_order", line)
            self.assertIs(line["share"], False)


class RealScope(OwnState):
    def setUp(self):
        super().setUp()
        try:
            subprocess.run(["systemd-run", "--user", "--scope", "--quiet", "true"], check=True,
                           stderr=subprocess.DEVNULL, timeout=10)
        except (OSError, subprocess.SubprocessError):
            self.skipTest("no systemd user manager")
        for each in heavy.SIGNALS:
            self.addCleanup(signal.signal, each, signal.getsignal(each))
        for name in ("MINUTE", "KILL_AFTER"):
            self.addCleanup(setattr, heavy, name, getattr(heavy, name))
        heavy.KILL_AFTER = 1
        # Real scopes, memory and card replaced: the desk may be full or its owner playing.
        self.desk = heavy.Desk()
        self.desk.memory = lambda: (62 * GB, 1000 * GB)
        unit = f"telperion-heavy-{os.getpid()}.scope"
        self.desk.card = lambda: {**QUIET, "use": 40, "scopes": {unit: 1536}}

    def queue(self, *argv):
        told = io.StringIO()
        with contextlib.redirect_stderr(told):
            code = heavy.main(list(argv), self.desk, self.files)
        return code, told.getvalue(), heavy.log_lines(self.files)[0][-1]

    def leaves(self, after):
        """A command that starts a helper outside its process tree, deaf to TERM."""
        deaf = f"trap '' TERM; echo $$ >> {self.at}/pids; while :; do sleep 0.2; done"
        return ["bash", "-c", f'setsid -f bash -c "$0"; sleep 0.5; {after}', deaf]

    def assert_ended(self, count):
        pids = [int(pid) for pid in (self.at / "pids").read_text().split()]
        self.assertEqual(len(pids), count)
        self.assertEqual([pid for pid in pids if heavy.born(pid)], [])
        with open(self.files.card, "a") as lock:  # raises if anything still holds the card
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)

    def started(self, command, delay=0):
        """The script on real scopes, with room for all and a quiet card."""
        (self.at / "bin").mkdir()
        shims = {"nvidia-smi": f"echo '{SMI}'",
                 "systemd-run": f'sleep {delay}; exec {shutil.which("systemd-run")} "$@"'}
        for name, text in shims.items():
            (self.at / "bin" / name).write_text(f"#!/bin/bash\n{text}\n")
            (self.at / "bin" / name).chmod(0o755)
        env = {**os.environ, **self.env, "TELPERION_HEAVY_RESERVE": "-1000",
               "PATH": f"{self.at}/bin:{os.environ['PATH']}"}
        env.pop("TELPERION_CARD", None)
        child = subprocess.Popen([HERE / "telperion_heavy.py", "1", "--card", "--", "bash", "-c", command],
                                 env=env, stderr=subprocess.DEVNULL)
        self.addCleanup(child.wait)
        self.addCleanup(child.kill)
        return child

    def test_the_card_stays_taken_until_a_killed_queue_process_s_job_has_ended(self):
        child = self.started(f"""setsid -f bash -c "trap 'sleep 1; exit' TERM; echo \\$\\$ > {self.at}/pids; """
                             'while :; do sleep 0.1; done"; sleep 60')
        self.assertTrue(eventually(lambda: (self.at / "pids").exists() and (self.at / "pids").read_text()))
        pid = int((self.at / "pids").read_text())
        child.kill()
        child.wait()
        self.assertIsNone(heavy.lock(self.files.card), "a direct user of the lock still waits")
        self.assertTrue(eventually(lambda: heavy.lock(self.files.card)))
        self.assertIsNone(heavy.born(pid))

    def test_a_queue_process_killed_while_it_starts_its_job_leaves_nothing(self):
        child = self.started(f"echo $$ > {self.at}/pids; exec sleep 60", delay=1)
        self.assertTrue(eventually(lambda: any(
            '"running"' in ticket.read_text() for ticket in self.files.jobs.glob("*.json"))))
        child.kill()
        child.wait()
        time.sleep(2)  # the launch would be through by now
        self.assertFalse((self.at / "pids").exists(), "the job never starts")
        self.assertTrue(heavy.lock(self.files.card))

    def test_a_queue_process_told_to_end_while_it_starts_its_job_leaves_nothing(self):
        child = self.started(f"echo $$ > {self.at}/pids; exec sleep 60", delay=1)
        self.assertTrue(eventually(lambda: any(
            '"running"' in ticket.read_text() for ticket in self.files.jobs.glob("*.json"))))
        child.terminate()
        self.assertEqual(child.wait(15), 128 + signal.SIGTERM)
        for pid in (self.at / "pids").read_text().split() if (self.at / "pids").exists() else []:
            self.assertIsNone(heavy.born(int(pid)))

    def test_a_detached_job_outlives_its_caller_and_gives_its_exit_code(self):
        env = {**os.environ, **self.env, "TELPERION_HEAVY_RESERVE": "-1000", "MARK": "a b"}
        env.pop("TELPERION_CARD", None)
        call = [HERE / "telperion_heavy.py"]

        def ask(*argv):
            return subprocess.run([*call, *argv], env=env, cwd=self.at, capture_output=True, text=True,
                                  timeout=30)
        command = 'echo "$MARK in $PWD"; while [ ! -e done ]; do sleep 0.1; done; exit 7'
        # The caller's whole session ends as it returns; the job goes on.
        started = subprocess.run([*call, "1", "--detach", "--", "bash", "-c", command], env=env, cwd=self.at,
                                 capture_output=True, text=True, timeout=30, start_new_session=True)
        unit = started.stdout.strip()
        self.addCleanup(subprocess.run, ["systemctl", "--user", "stop", unit], stderr=subprocess.DEVNULL)
        log = self.files.detached / f"{unit}.log"
        self.assertIn(str(log), started.stderr)
        self.assertTrue(eventually(lambda: f"a b in {self.at}" in log.read_text()), log.read_text())
        self.assertIn(f"[{unit}]", ask("status").stdout)
        (self.at / "done").touch()
        self.assertEqual(ask("wait", unit).returncode, 7)
        self.assertEqual(ask("wait", "no-such-unit").returncode, 2)

    def test_the_time_limit_ends_a_deaf_process_and_the_helper_it_left(self):
        heavy.MINUTE = 2
        code, told, line = self.queue("1", "--card", "--minutes", "1", "--", *self.leaves('eval "$0"'))
        self.assertEqual(code, 124)
        self.assertIn("TIME LIMIT", told)
        self.assertTrue(line["limit"])
        self.assertEqual((line["card_use"], line["asked_gb"], line["exit"]), (40, 1, 124))
        self.assertGreater(line["peak_gb"], 0)
        self.assertEqual((line["asked_gpu_gb"], line["peak_gpu_gb"]), (0, 1.5))
        self.assert_ended(2)

    def test_a_card_job_that_finishes_takes_its_helper_with_it(self):
        code, _, line = self.queue("1", "--card", "--", *self.leaves("exit 3"))
        self.assertEqual((code, line["exit"], line["limit"]), (3, 3, False))
        self.assert_ended(1)


class Reports(OwnState):
    def ticket(self, state, since, **more):
        """A ticket held by this process, or by its parent for a second one."""
        pid = more.pop("pid", os.getpid())
        one = {**job(pid, since, 8, card=True), "born": heavy.born(pid), "unit": f"u{pid}",
               "state": state, "worktree": "/w/one", "command": "cargo test", "minutes": 10, **more}
        heavy.save(self.files, one)

    def printed(self, *argv, desk):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            heavy.main(list(argv), desk, self.files)
        return out.getvalue()

    def finished(self, **more):
        line = {"ended": 1_000_000, "worktree": "/w/one", "command": "cargo test", "waited": 600,
                "ran": 120, "limit": False, **more}
        with open(self.files.log, "a") as log:
            log.write(json.dumps(line) + "\n")

    def test_status_names_who_holds_and_who_waits(self):
        desk = FakeDesk()
        self.ticket("running", desk.clock - 900, started=desk.clock - 240)
        self.ticket("waiting", desk.clock - 720, pid=os.getppid(), worktree="/w/two",
                    why="the card: in use")
        text = self.printed("status", desk=desk)
        self.assertIn("Card: held, 50 % in use", text)
        self.assertIn("8 GB + card, 4 min of 10  /w/one: cargo test", text)
        self.assertIn("8 GB + card, 12 min, for the card: in use  /w/two: cargo test", text)

    def test_status_says_when_the_card_is_shared(self):
        desk = FakeDesk()
        self.ticket("running", desk.clock - 60, started=desk.clock, share=True, vram=3)
        text = self.printed("status", desk=desk)
        self.assertIn("Card: shared by 1", text)
        self.assertIn("8 GB + card shared, 3 GB of it", text)

    def test_a_command_that_asks_for_over_twice_its_peak_is_told_what_to_ask_for(self):
        asks = {**job(1, 0, 7, share=True, vram=3), "command": "draw"}
        runs = [{"command": "draw", "peak_gb": peak, "peak_gpu_gb": 1.7} for peak in (6.0, 0.5, 3.0, 1.0, 2.0, 0.8)]
        told = heavy.advice(runs, asks)  # the first run is the sixth from the end
        self.assertEqual(told, "7 GB of memory asked, at most 3.0 used in the last 5 runs: ask for 4")
        self.assertIn("ask for --gpu 1", heavy.advice([{**run, "peak_gpu_gb": 0.5} for run in runs], asks))
        self.assertEqual(heavy.advice(runs, {**asks, "mem": 6}), "", "twice the peak is still right")
        self.assertEqual(heavy.advice(runs[2:], asks), "", "four runs say too little")
        self.assertEqual(heavy.advice(runs, {**asks, "command": "other"}), "")
        old = [{"command": "draw", "peak_gb": None} for _ in runs]  # from before video memory was kept
        self.assertEqual(heavy.advice(old, asks), "")

    def test_a_spoiled_line_of_the_log_stops_no_job(self):
        self.files.log.write_bytes(b'{"command": "a"}\n\0\0\0\n{"command": "b"}\n')
        self.assertEqual([line["command"] for line in heavy.log_lines(self.files)[0]], ["a", "b"])

    def test_today_sums_each_worktree(self):
        desk = FakeDesk()
        for more in ({}, {"waited": 60}, {"worktree": "/w/two", "waited": 6000},
                     {"ended": desk.clock - 200_000}):
            self.finished(**more)
        text = self.printed("status", "--today", desk=desk)
        self.assertIn("waited 11 min, ran 4 min, 2 jobs  /w/one", text)
        self.assertLess(text.index("/w/two"), text.index("/w/one"))

    def test_watch_speaks_once_and_only_when_needed(self):
        self.finished(limit=True)  # before the watch began
        watch, said = heavy.Watch(self.files), []
        holder = {"unit": "a", "state": "running", "card": True, "since": 0,
                  "worktree": "/w/one", "command": "ue"}
        waiter = {**holder, "unit": "b", "state": "waiting", "why": "the card: in use"}
        for now in range(0, 1200, 5):
            use = 50 if now < 300 else 4
            said += [(now, line) for line in watch.step([holder, waiter], {**QUIET, "use": use}, now)]
            if now < 600:  # a shared job is not blamed for the card's use
                self.assertEqual(list(watch.step([{**holder, "unit": "c", "share": True}],
                                                 {**QUIET, "use": 0}, now)), [])
        self.assertEqual(len(said), 2, said)
        self.assertIn("holds the card", said[0][1])
        self.assertTrue(300 < said[0][0] <= 490, said)
        self.assertIn("waits 10 min", said[1][1])
        self.finished(limit=True, ran=600)
        self.finished()
        self.assertEqual(list(watch.step([], QUIET, 1200)),
                         ["ended by its time limit after 10 min: /w/one: cargo test"])

    def test_a_dead_queue_process_keeps_only_what_its_scope_holds(self):
        gone = subprocess.Popen(["true"])
        gone.wait()
        self.ticket("running", 1, pid=gone.pid, born=1.5, unit="left")
        self.assertEqual(len(heavy.tickets(self.files, {"left": {}})), 1)
        self.assertEqual(heavy.tickets(self.files, {}), [])
        self.assertEqual(list(self.files.jobs.iterdir()), [])


class UnrealScript(OwnState):
    def on_card(self, env):
        """Runs the script's own on_card with a stage lock open, as the script has it."""
        text = (HERE / "ue-visual-qa.sh").read_text()
        body = text[text.index("on_card() {"):]
        body = body[:body.index("\n}\n") + 3]
        lock = self.files.card
        probe = f"readlink /proc/self/fd/*; flock -n {lock} echo free || echo taken"
        return subprocess.run(
            ["bash", "-c", f"GPU_LOCK={lock}; exec 9>{self.at}/stage.lock\n{body}on_card bash -c '{probe}'"],
            env={**os.environ, **env}, capture_output=True, text=True, timeout=10).stdout

    def test_it_takes_the_lock_alone_but_not_inside_a_card_job(self):
        for env, lock in (({"TELPERION_CARD": ""}, "taken"), ({"TELPERION_CARD": "1"}, "free")):
            out = self.on_card(env)
            self.assertEqual(out.split()[-1], lock)
            self.assertNotIn(".lock", out, "no child inherits a lock")


class SimDesk:
    """Simulated desk memory and card for log replay through the queue's own admission code."""

    def __init__(self, avail_gb=26.0, vram_total_mib=10240, foreign_mib=1800, total_ram_gb=62.0):
        self.avail_gb, self.total_ram_gb = avail_gb, total_ram_gb
        self.vram_total_mib, self.foreign_mib = vram_total_mib, foreign_mib
        self.used_ram_gb, self.used_vram_mib, self.scope_vram = 0.0, 0.0, {}

    def memory(self):
        avail = max(0.0, self.avail_gb - self.used_ram_gb)
        return int(self.total_ram_gb * GB), int(avail * GB)

    def card(self):
        free = self.vram_total_mib - self.foreign_mib - self.used_vram_mib
        return {"total": self.vram_total_mib, "free": free, "foreign": self.foreign_mib,
                "use": 50, "scopes": dict(self.scope_vram)}


def replay(rows, *, module=heavy, pre_rows=(), avail_gb=26.0, foreign_mib=1800,
           vram_total_mib=10240, profile="const"):
    """Replay log rows through `module`'s own admission code (no copy of the rules).

    Assumptions where log.jsonl lacks fields (pre-R7 logs):
    - Arrival time is `ended - ran - waited` (open-loop; fixed arrivals).
    - `share` is `row["share"]` if present, else `card and (asked_gpu_gb or 0) > 0`.
    - Desk available RAM before RESERVE is `avail_gb`, card VRAM is `vram_total_mib` MiB
      with `foreign_mib` MiB held by the desktop, no ranks and no external queue lock.
    - Usage `profile`: "const" (job sits at its recorded peak for the whole run),
      "ramp" (linear 20%..100% over the first half, steady after), or "late60"
      (20% RAM and 0 VRAM for min(60s, half duration), then peak).
    """
    has_smart = hasattr(module, "add_history")
    history = {}
    if has_smart:
        module.add_history(history, pre_rows)

    items = []
    for idx, row in enumerate(rows):
        end = row["ended"]
        ran = max(0, row["ran"])
        arr = end - ran - row.get("paused", 0) - row["waited"]
        agpu = row.get("asked_gpu_gb") or 0
        card = bool(row.get("card"))
        share = bool(row["share"]) if "share" in row else (card and agpu > 0)
        items.append({
            "pid": idx + 1, "born": 1, "since": arr, "ran": ran, "mem": row["asked_gb"],
            "peak_real": row["asked_gb"] if row.get("peak_gb") is None else row["peak_gb"],
            "card": card, "share": share, "vram": agpu if card else 0,
            "gpu_peak_real": (agpu if card else 0) if row.get("peak_gpu_gb") is None else row["peak_gpu_gb"],
            "unit": f"u{idx + 1}", "command": row["command"], "worktree": row["worktree"],
            "ranked": True, "raw": row,
        })
    items.sort(key=lambda item: (item["since"], item["pid"]))

    desk = SimDesk(avail_gb=avail_gb, vram_total_mib=vram_total_mib, foreign_mib=foreign_mib)
    waiting, running = [], {}
    next_i, n = 0, len(items)
    total_wait = card_wait = noncard_wait = wait_mem = wait_card = wait_order = 0.0
    max_peak_ram = max_peak_vram = 0.0
    ram_overshoots = vram_overshoots = 0
    ram_limit = avail_gb - module.RESERVE
    vram_free = (vram_total_mib - foreign_mib) / 1024
    t = items[0]["since"] if items else 0

    def sample_usage(rj, start, end, now):
        elapsed = now - start
        dur = max(1, end - start)
        if profile == "const":
            cram, cvram = rj["peak_real"], rj["gpu_peak_real"]
            return cram, cvram, cram, start, cvram, (start if cvram > 0 else None)
        if profile == "ramp":
            ramp_end = dur * 0.5
            frac = min(1.0, 0.2 + 0.8 * (elapsed / max(1, ramp_end)))
            cram, cvram = rj["peak_real"] * frac, rj["gpu_peak_real"] * frac
            pat = now if elapsed < ramp_end else start + ramp_end
            return cram, cvram, cram, pat, cvram, (pat if cvram > 0 else None)
        spike = min(60, dur * 0.5)
        if elapsed < spike:
            cram = rj["peak_real"] * 0.2
            return cram, 0.0, cram, start, 0.0, None
        cram, cvram = rj["peak_real"], rj["gpu_peak_real"]
        return cram, cvram, cram, start + spike, cvram, (start + spike if cvram > 0 else None)

    def build_state(now):
        scopes, run_all, run_card = {}, [], []
        desk.used_ram_gb = desk.used_vram_mib = 0.0
        desk.scope_vram = {}
        for start, end, rj in running.values():
            cram, cvram, sram, pat, svram, gpat = sample_usage(rj, start, end, now)
            desk.used_ram_gb += cram
            scopes[rj["unit"]] = {"max": int(rj["mem"] * module.GB),
                                  "now": int(cram * module.GB), "peak": int(sram * module.GB)}
            rj["peak_gb"], rj["peak_at"] = sram, pat
            rj["gpu_peak_gb"], rj["gpu_peak_at"] = svram, gpat
            run_all.append(rj)
            if rj["card"]:
                run_card.append(rj)
                desk.used_vram_mib += cvram * 1024
                desk.scope_vram[rj["unit"]] = cvram * 1024
        if has_smart:
            for job_w in waiting:
                mem, vram = module.estimate(history, job_w)
                job_w.update(need_mem=mem, need_vram=vram)
            free = module.room(desk, scopes, run_all, now)
            card = module.unclaimed(desk.card(), run_card, now)
            held = None if not run_card else (module.SHARED if all(j.get("share") for j in run_card) else module.ALONE)
            ordered = module.serve_order(waiting, {}, held, now)
        else:
            free = module.room(desk, scopes)
            card = module.unclaimed(desk.card(), run_card)
            held = None if not run_card else (module.SHARED if all(j.get("share") for j in run_card) else module.ALONE)
            ordered = module.in_order(waiting, {})
        return scopes, run_all, free, card, held, ordered

    def admit(now):
        nonlocal total_wait, card_wait, noncard_wait, max_peak_ram, max_peak_vram, ram_overshoots, vram_overshoots
        changed = True
        while changed and waiting:
            changed = False
            scopes, run_all, free, card, held, ordered = build_state(now)
            for job_w in ordered:
                why = module.refusal(ordered, job_w["pid"], free, card, held, now)
                if why is None:
                    waiting.remove(job_w)
                    w = now - job_w["since"]
                    total_wait += w
                    if job_w["card"]:
                        card_wait += w
                    else:
                        noncard_wait += w
                    job_w["started"] = now
                    running[job_w["pid"]] = (now, now + job_w["ran"], job_w)
                    sum_ram = sum(rj["peak_real"] for _, _, rj in running.values())
                    sum_vram = sum(rj["gpu_peak_real"] for _, _, rj in running.values() if rj["card"])
                    max_peak_ram = max(max_peak_ram, sum_ram)
                    max_peak_vram = max(max_peak_vram, sum_vram)
                    if sum_ram > ram_limit:
                        ram_overshoots += 1
                    if sum_vram > vram_free:
                        vram_overshoots += 1
                    changed = True
                    break

    while next_i < n or running or waiting:
        cands = []
        if next_i < n:
            cands.append(items[next_i]["since"])
        if running:
            cands.append(min(end for _, end, _ in running.values()))
        if waiting:
            pat_due = waiting[0]["since"] + module.PATIENCE * module.MINUTE
            if pat_due > t:
                cands.append(pat_due)
            if has_smart:
                for start, end, _ in running.values():
                    dur = max(1, end - start)
                    if profile == "const":
                        wake = start + max(module.SETTLE, module.STEADY)
                    elif profile == "ramp":
                        wake = max(start + module.SETTLE, start + dur * 0.5 + module.STEADY)
                    else:
                        wake = max(start + module.SETTLE, start + min(60, dur * 0.5) + module.STEADY)
                    if t < wake < end:
                        cands.append(wake)
        if not cands:
            raise ValueError(f"replay could not admit {len(waiting)} job(s)")
        nt = min(cands)
        dt = nt - t
        if dt > 0 and waiting:
            scopes, run_all, free, card, held, ordered = build_state(t)
            for job_w in ordered:
                why = module.refusal(ordered, job_w["pid"], free, card, held, t)
                if why is not None:
                    solo = module.refusal([job_w], job_w["pid"], free, card, held, t)
                    if solo is None:
                        wait_order += dt
                    elif "memory" in solo and "card" in solo:
                        wait_mem += dt / 2
                        wait_card += dt / 2
                    elif "memory" in solo:
                        wait_mem += dt
                    else:
                        wait_card += dt
        t = nt
        for pid in [pid for pid, (_, end, _) in running.items() if end <= t]:
            _, _, rj = running.pop(pid)
            if has_smart:
                module.add_history(history, [rj["raw"]])
        while next_i < n and items[next_i]["since"] <= t:
            waiting.append(items[next_i])
            next_i += 1
        admit(t)

    return {
        "jobs": n, "total_wait_s": total_wait, "card_wait_s": card_wait,
        "noncard_wait_s": noncard_wait, "wait_mem_s": wait_mem,
        "wait_card_s": wait_card, "wait_order_s": wait_order,
        "max_peak_ram_gb": round(max_peak_ram, 2), "ram_limit_gb": round(ram_limit, 2),
        "max_peak_vram_gb": round(max_peak_vram, 2), "vram_free_gb": round(vram_free, 2),
        "ram_overshoots": ram_overshoots, "vram_overshoots": vram_overshoots,
    }


class Counting(unittest.TestCase):
    def test_work_key_groups_same_work_across_worktrees_slices_hashes_and_args(self):
        a = ("sh -c cargo-nextest nextest run -E 'package(telperion-render)' --partition slice:2/12 "
             "--user-config-file /home/daniel/.mergefoundry/delegation/worktrees/aaaa-1111/.config/nextest.toml")
        b = ("sh -c cargo-nextest nextest run -E 'package(telperion-render)' --partition slice:9/12 "
             "--user-config-file /home/daniel/.mergefoundry/delegation/worktrees/bbbb-2222/.config/nextest.toml")
        self.assertEqual(heavy.work_key(a), heavy.work_key(b))
        self.assertEqual(
            heavy.work_key("target/sweep/species.sh target/sweep/teak.json target/sweep/oak.json"),
            heavy.work_key("target/sweep/species.sh target/sweep/lime.json target/sweep/birch.json"),
        )
        self.assertEqual(
            heavy.work_key("target/ci/deps/telperion_render-80f84ae92f1bf324 --exact foo"),
            heavy.work_key("target/ci/deps/telperion_render-abcdef0123456789 --exact foo"),
        )
        self.assertEqual(
            heavy.work_key("bash /w/one/run.sh /w/one/a.json", "/w/one"),
            heavy.work_key("bash /w/two/run.sh /w/two/b.json", "/w/two"),
        )
        self.assertEqual(
            heavy.work_key("env PICTURES=/tmp/v1/a npm run test:landscape"),
            heavy.work_key("env PICTURES=/tmp/v2/b npm run test:landscape"),
        )
        self.assertNotEqual(
            heavy.work_key("cargo test -p telperion-render --lib -- compile_size"),
            heavy.work_key("cargo test -p telperion-render --lib -- cost_tests"),
        )
        # Absolute interpreter paths keep distinct script identities and match bare interpreter calls.
        self.assertNotEqual(
            heavy.work_key("/usr/bin/python3 /w/scripts/light.py /tmp/out.json"),
            heavy.work_key("/usr/bin/python3 /w/scripts/heavy.py /tmp/in.json"),
        )
        self.assertEqual(
            heavy.work_key("/usr/bin/python3 scripts/light.py /tmp/a.json"),
            heavy.work_key("python3 scripts/light.py /tmp/b.json"),
        )

    def test_estimate_learns_ram_vram_and_ignores_short_failures(self):
        history = {}
        heavy.add_history(history, [
            {"command": "bash /w/one/draw.sh a.json", "worktree": "/w/one", "peak_gb": 0.05, "peak_gpu_gb": 0.0, "ran": 2, "exit": 1},
            {"command": "bash /w/two/draw.sh b.json", "worktree": "/w/two", "peak_gb": 2.0, "peak_gpu_gb": 1.0, "ran": 80, "exit": 0},
            {"command": "bash /w/two/draw.sh c.json", "worktree": "/w/two", "peak_gb": 2.4, "peak_gpu_gb": 1.2, "ran": 95, "exit": 1},
        ])
        asks = {**job(1, 0, 8, share=True, vram=4), "command": "bash /w/three/draw.sh d.json", "worktree": "/w/three"}
        # Short failure (2s, exit 1) is ignored; long failure (95s >= 30s) counts.
        self.assertEqual(heavy.estimate(history, asks), (3.0, 1.5))
        # Unknown work counts in full.
        unknown = {**asks, "command": "brand-new"}
        self.assertEqual(heavy.estimate(history, unknown), (8.0, 4.0))
        # Estimate never exceeds the asked cap.
        small_ask = {**asks, "mem": 2, "vram": 1}
        self.assertEqual(heavy.estimate(history, small_ask), (2.0, 1.0))

    def test_running_job_lowers_count_only_after_settle_and_steady_and_snaps_back_on_growth(self):
        desk = FakeDesk(free=12)
        running = {**job(1, 0, 8, share=True, vram=4), "started": 100, "need_mem": 8.0, "need_vram": 4.0,
                   "peak_gb": 2.0, "peak_at": 110, "gpu_peak_gb": 1.0, "gpu_peak_at": 110}
        scopes = {"u1": {"max": 8 * GB, "now": 2 * GB, "peak": 2 * GB}}
        card = {**QUIET, "scopes": {"u1": 1024}}
        # Before SETTLE (100 + 60): full 8 GB RAM and 4 GB VRAM counted -> promised = 6 GB RAM, 3 GB VRAM.
        self.assertAlmostEqual(heavy.room(desk, scopes, [running], 159), 4.0, places=2)
        self.assertAlmostEqual(heavy.unclaimed(card, [running], 159)["free"], 9000 - 3072, places=0)
        # At SETTLE (160) with peak_at=110 (50s >= STEADY): RAM counts 2.0*1.35=2.7, VRAM counts 1.0*1.35=1.35.
        self.assertAlmostEqual(heavy.room(desk, scopes, [running], 160), 10.0 - 0.7, places=2)
        self.assertAlmostEqual(heavy.unclaimed(card, [running], 160)["free"], 9000 - 0.35 * 1024, places=0)
        # If peak is not yet steady (peak_at = 140, only 20s < STEADY): stays at full 8 GB.
        rising = {**running, "peak_at": 140, "gpu_peak_at": 140}
        self.assertAlmostEqual(heavy.room(desk, scopes, [rising], 160), 4.0, places=2)
        # If live cgroup peak jumps past recorded peak + 64 MiB: immediately cancels discount.
        spiked = {"u1": {"max": 8 * GB, "now": 2 * GB, "peak": int(2.2 * GB)}}
        self.assertAlmostEqual(heavy.room(desk, spiked, [running], 160), 4.0, places=2)
        # If job grows past what it was counted for (say need_mem=3, now=5): room reflects live 5 GB.
        over = {**running, "need_mem": 3.0}
        desk_low = FakeDesk(free=9)  # 12 - 3 extra GB taken by the growing job
        over_scopes = {"u1": {"max": 8 * GB, "now": 5 * GB, "peak": 5 * GB}}
        self.assertAlmostEqual(heavy.room(desk_low, over_scopes, [over], 160), 7.0, places=2)
        # VRAM never lowers before the job has used the card (gpu_peak_gb == 0).
        no_gpu = {**running, "gpu_peak_gb": 0.0, "gpu_peak_at": 110}
        self.assertAlmostEqual(heavy.unclaimed({**QUIET, "scopes": {}}, [no_gpu], 200)["free"],
                               9000 - 4096, places=0)

    def test_old_script_scopes_and_tickets_still_count_full_cap(self):
        desk = FakeDesk(free=12)
        scopes = {"old.scope": {"max": 8 * GB, "now": 1 * GB}}
        # No ticket for old.scope -> counts full 8 GB cap.
        self.assertAlmostEqual(heavy.room(desk, scopes, [], 200), 3.0, places=2)
        # Old-format ticket without need_mem / need_vram -> counts full mem / vram.
        old_ticket = {**job(1, 0, 8, share=True, vram=3), "unit": "old.scope", "started": 0}
        self.assertAlmostEqual(heavy.room(desk, scopes, [old_ticket], 200), 3.0, places=2)
        self.assertAlmostEqual(heavy.unclaimed({**QUIET, "scopes": {}}, [old_ticket], 200)["free"],
                               9000 - 3072, places=0)

    def test_exclusive_card_jobs_run_one_after_another_when_card_is_free(self):
        s1 = {**job(1, 0, 2, share=True, vram=2), "ranked": True, "worktree": "/w/a", "born": 1, "need_mem": 2.0}
        a1 = {**job(2, 10, 2, card=True), "ranked": True, "worktree": "/w/b", "born": 1, "need_mem": 2.0}
        a2 = {**job(3, 20, 2, card=True), "ranked": True, "worktree": "/w/c", "born": 1, "need_mem": 2.0}
        cpu = {**job(4, 5, 8), "ranked": True, "worktree": "/w/d", "born": 1, "need_mem": 8.0}
        # Card free, head not overdue -> exclusive card jobs go ahead of sharing jobs in same rank.
        self.assertEqual([j["pid"] for j in heavy.serve_order([s1, a1, a2], {}, None, 100)], [2, 3, 1])
        # Relative order before the first sharing job is preserved (CPU does not jump ahead of earlier exclusive).
        a0 = {**job(5, 0, 2, card=True), "ranked": True, "worktree": "/w/e", "born": 1, "need_mem": 2.0}
        s2 = {**job(6, 15, 2, share=True, vram=2), "ranked": True, "worktree": "/w/f", "born": 1, "need_mem": 2.0}
        self.assertEqual([j["pid"] for j in heavy.serve_order([a0, cpu, s2], {}, None, 100)], [5, 4, 6])
        # Card held SHARED -> order unchanged.
        self.assertEqual([j["pid"] for j in heavy.serve_order([s1, a1], {}, heavy.SHARED, 100)], [1, 2])
        # Head overdue (>= 10 min) -> sharing job is not starved by exclusive jobs.
        self.assertEqual([j["pid"] for j in heavy.serve_order([s1, a1], {}, None, 600)], [1, 2])
        # Ranks still win: a `first` sharing job stays ahead of a `normal` exclusive job.
        ranks = {"/w/a": ("first", 9999)}
        self.assertEqual([j["pid"] for j in heavy.serve_order([s1, a1], ranks, None, 100)], [1, 2])
        # Mixed-version compatibility: an old-script card ticket (no `need_mem`, ranked=True) keeps common in_order.
        old_a = {**job(7, 10, 2, card=True), "ranked": True, "worktree": "/w/g", "born": 1}
        mixed = [s1, old_a]
        new_order = heavy.serve_order(mixed, {}, None, 100)
        old_order = heavy.in_order(mixed, {})
        self.assertEqual([j["pid"] for j in new_order], [j["pid"] for j in old_order])
        self.assertIsNone(heavy.refusal(new_order, s1["pid"], 10, QUIET, None, 100))
        self.assertIn("card", heavy.refusal(old_order, old_a["pid"], 10, QUIET, None, 100))

    def test_overdue_head_keeps_ten_minute_patience_rule(self):
        alone = {**job(1, 0, 2, card=True), "need_mem": 2.0, "need_vram": 0.0}
        short_s = {**job(2, 20, 2, share=True, vram=2), "need_mem": 2.0, "need_vram": 1.0}
        self.assertIsNone(heavy.refusal([alone, short_s], 2, 10, QUIET, heavy.SHARED, 599))
        self.assertIn("card", heavy.refusal([alone, short_s], 2, 10, QUIET, heavy.SHARED, 600))


class WaitAccountingAndReplay(OwnState):
    def test_gradual_continuous_growth_never_qualifies_as_steady(self):
        for ram_step, gpu_step in ((512 * 1024, 12), (4 * 1024, 1)):
            with self.subTest(ram_step=ram_step, gpu_step=gpu_step):
                desk = FakeDesk(free=12)
                _, opts, cmd = heavy.parse(["8", "--share", "--gpu", "4", "--", "echo", "hi"], self.files)
                run = heavy.Run(desk, self.files, opts, cmd)
                run.job.update(state="running", started=desk.clock, need_mem=8.0, need_vram=4.0)
                group = self.at / f"cgroup_{ram_step}"
                group.mkdir()
                run.scope = {"group": group, "max": 8 * GB, "now": 0}
                start = desk.clock
                ram_bytes, gpu_mib = 100 * (1 << 20), 100
                for step in range(260):
                    desk.clock = start + step * 0.25
                    ram_bytes += ram_step
                    (group / "memory.peak").write_text(str(ram_bytes))
                    run.read_peak()
                    if step % 8 == 0:
                        gpu_mib += gpu_step
                        desk.card_now = {**QUIET, "scopes": {run.job["unit"]: gpu_mib}}
                        run.sample_peaks()
                scope = {"max": 8 * GB, "now": ram_bytes, "peak": ram_bytes}
                self.assertAlmostEqual(heavy.counted_mem(run.job, scope, desk.clock), 8.0, places=2)
                self.assertAlmostEqual(heavy.counted_vram(run.job, gpu_mib, desk.clock), 4.0, places=2)
                # Once growth stops for STEADY seconds, both lower cleanly.
                desk.clock += heavy.STEADY + 1
                self.assertLess(heavy.counted_mem(run.job, scope, desk.clock), 1.0)
                self.assertLess(heavy.counted_vram(run.job, gpu_mib, desk.clock), 1.0)

    def test_log_records_share_and_wait_split_and_today_prints_them(self):
        desk = FakeDesk(free=4)
        entries = [
            {"ended": desk.clock, "worktree": "/w/one", "command": "a", "waited": 180,
             "wait_mem": 120, "wait_card": 60, "wait_order": 0, "ran": 60, "share": True, "limit": False},
            {"ended": desk.clock, "worktree": "/w/two", "command": "b", "waited": 240,
             "wait_mem": 0, "wait_card": 180, "wait_order": 60, "ran": 30, "share": False, "limit": False},
        ]
        self.files.log.write_text("\n".join(json.dumps(e) for e in entries) + "\n")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            heavy.main(["status", "--today"], desk, self.files)
        text = out.getvalue()
        self.assertIn("Total waited: 7 min (memory 2 min, card 4 min, order 1 min)", text)
        self.assertIn("waited 4 min, ran 0 min, 1 jobs  /w/two", text)
        # Mixed legacy (without wait_mem) and new entries show legacy waiting explicitly.
        legacy = {"ended": desk.clock, "worktree": "/w/old", "command": "c", "waited": 600, "ran": 30, "limit": False}
        with open(self.files.log, "a") as log:
            log.write(json.dumps(legacy) + "\n")
        out2 = io.StringIO()
        with contextlib.redirect_stdout(out2):
            heavy.main(["status", "--today"], desk, self.files)
        self.assertIn("Total waited: 17 min (memory 2 min, card 4 min, order 1 min, older 10 min)", out2.getvalue())

    def test_status_displays_waiting_jobs_in_serve_order(self):
        desk = FakeDesk()
        s_proc = subprocess.Popen(["sleep", "60"])
        a_proc = subprocess.Popen(["sleep", "60"])
        self.addCleanup(lambda: [(p.kill(), p.wait()) for p in (s_proc, a_proc)])
        heavy.save(self.files, {**job(s_proc.pid, desk.clock, 2, share=True, vram=2), "born": heavy.born(s_proc.pid),
                                "state": "waiting", "worktree": "/w/a", "command": "share", "minutes": 10,
                                "ranked": True, "need_mem": 2.0})
        heavy.save(self.files, {**job(a_proc.pid, desk.clock + 10, 2, card=True), "born": heavy.born(a_proc.pid),
                                "state": "waiting", "worktree": "/w/b", "command": "alone", "minutes": 10,
                                "ranked": True, "need_mem": 2.0})
        desk.clock += 20
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            heavy.main(["status"], desk, self.files)
        waiting_section = out.getvalue().split("Waiting:")[1].split("Ranks:")[0]
        self.assertLess(waiting_section.index(f"{a_proc.pid}:"), waiting_section.index(f"{s_proc.pid}:"))

    def test_run_records_share_and_initial_lock_wait_and_reconciles_rounding(self):
        for each in heavy.SIGNALS:
            self.addCleanup(signal.signal, each, signal.getsignal(each))
        desk = FakeDesk(free=20)
        _, opts, cmd = heavy.parse(["8", "--share", "--gpu", "3", "--", "echo", "hi"], self.files)
        run = heavy.Run(desk, self.files, opts, cmd)
        # Simulate 0.9 s initial queue-lock wait before immediate admission.
        def slow_look():
            desk.clock += 0.9
            return None, None
        run.look = slow_look
        run.start = lambda: run.job.update(state="running", started=desk.clock)
        run.wait_turn()
        run.child = object()
        desk.clock += 5
        run.close(0)
        logged = heavy.log_lines(self.files)[0][-1]
        self.assertTrue(logged["share"])
        self.assertEqual((logged["waited"], logged["wait_mem"], logged["wait_card"], logged["wait_order"]),
                         (1, 0, 0, 1))
        # Rounding reconciliation keeps splits summing to waited.
        run2 = heavy.Run(desk, self.files, opts, cmd)
        run2.record_wait("mem", 0.4)
        run2.record_wait("card", 0.4)
        run2.record_wait("order", 0.4)
        run2.child = object()
        run2.job["started"] = run2.job["since"] + 1.2
        desk.clock = run2.job["started"] + 5
        run2.close(0)
        logged2 = heavy.log_lines(self.files)[0][-1]
        self.assertEqual(logged2["waited"], logged2["wait_mem"] + logged2["wait_card"] + logged2["wait_order"])

    def test_replay_accounts_for_paused_seconds_when_reconstructing_arrival(self):
        # Job 1 ended at 120 with ran=100, paused=20, waited=0 -> arrived at 0 (not 20).
        # Job 2 arrived at 10 (ended at 130, ran=10, waited=110) needing the same card alone ->
        # must wait 90 s behind Job 1 (0..100), not 0 s!
        rows = [
            {"ended": 120, "worktree": "/w/a", "command": "a", "waited": 0, "ran": 100, "paused": 20,
             "asked_gb": 2, "peak_gb": 1.0, "card": True, "share": False, "asked_gpu_gb": 0,
             "peak_gpu_gb": None, "exit": 0, "limit": False},
            {"ended": 130, "worktree": "/w/b", "command": "b", "waited": 110, "ran": 10, "paused": 0,
             "asked_gb": 2, "peak_gb": 1.0, "card": True, "share": False, "asked_gpu_gb": 0,
             "peak_gpu_gb": None, "exit": 0, "limit": False},
        ]
        res = replay(rows, module=heavy, avail_gb=26.0)
        self.assertEqual(res["total_wait_s"], 90)

    def test_replay_rejects_unadmitted_jobs_and_does_not_clip_peaks(self):
        impossible = [{"ended": 1000, "worktree": "/w/a", "command": "big", "waited": 0, "ran": 60,
                       "asked_gb": 25, "peak_gb": 10.0, "card": False, "asked_gpu_gb": 0,
                       "peak_gpu_gb": None, "exit": 0, "limit": False}]
        with self.assertRaises(ValueError):
            replay(impossible, module=heavy, avail_gb=26.0)
        # Three concurrent jobs whose recorded peaks exceed their caps (8.01 GB each) trip R4 on 24 GB.
        over = [{"ended": 1060, "worktree": "/w/a", "command": f"j{i}", "waited": 0, "ran": 60,
                 "asked_gb": 7, "peak_gb": 8.01, "card": False, "asked_gpu_gb": 0,
                 "peak_gpu_gb": None, "exit": 0, "limit": False} for i in range(3)]
        res = replay(over, module=heavy, avail_gb=26.0)
        self.assertGreater(res["ram_overshoots"], 0)
        self.assertAlmostEqual(res["max_peak_ram_gb"], 24.03, places=2)

    def test_replay_reduces_waiting_and_never_exceeds_safe_memory(self):
        # Synthetic burst: repeated 6 GB / 3 GB-VRAM jobs that peak at 1.5 GB / 0.8 GB,
        # plus long one-off scripts and an exclusive card job.
        t0 = 1_000_000
        pre = [
            {"ended": t0 - 100, "worktree": "/w/base", "command": "cargo test --partition slice:1/12",
             "waited": 0, "ran": 60, "asked_gb": 6, "peak_gb": 1.5, "card": True,
             "asked_gpu_gb": 3, "peak_gpu_gb": 0.8, "exit": 0, "limit": False},
        ]
        rows = []
        for i in range(12):
            arr = t0 + i * 10
            rows.append({
                "ended": arr + 90, "worktree": f"/w/wt{i % 3}",
                "command": f"cargo test --partition slice:{i + 1}/12",
                "waited": 0, "ran": 90, "asked_gb": 6, "peak_gb": 1.5, "card": True,
                "asked_gpu_gb": 3, "peak_gpu_gb": 0.8, "exit": 0, "limit": False,
            })
        # Add 3 long no-history scripts asking 8 GB (peak 1.5 GB)
        for i in range(3):
            arr = t0 + i * 15
            rows.append({
                "ended": arr + 240, "worktree": f"/w/s{i}", "command": f"bash /tmp/oneoff_{i}.sh",
                "waited": 0, "ran": 240, "asked_gb": 8, "peak_gb": 1.5, "card": False,
                "asked_gpu_gb": 0, "peak_gpu_gb": None, "exit": 0, "limit": False,
            })
        # Baseline: old full-cap rules (no history, no decay) via a minimal wrapper calling heavy.refusal
        # without smart fields.
        class OldRules:
            GB = heavy.GB
            MINUTE = heavy.MINUTE
            PATIENCE = heavy.PATIENCE
            RESERVE = heavy.RESERVE
            SHARED = heavy.SHARED
            ALONE = heavy.ALONE
            room = staticmethod(lambda desk, scopes: heavy.room(desk, scopes))
            unclaimed = staticmethod(lambda card, running: heavy.unclaimed(card, running))
            in_order = staticmethod(heavy.in_order)
            refusal = staticmethod(lambda w, me, f, c, h, now: heavy.refusal(w, me, f, c, h, now))

        before = replay(rows, module=OldRules, avail_gb=18.0, foreign_mib=1800)
        for prof in ("const", "ramp", "late60"):
            after = replay(rows, module=heavy, pre_rows=pre, avail_gb=18.0, foreign_mib=1800, profile=prof)
            self.assertLess(after["total_wait_s"], before["total_wait_s"] * 0.5, (prof, before, after))
            self.assertEqual(after["ram_overshoots"], 0, (prof, after))
            self.assertEqual(after["vram_overshoots"], 0, (prof, after))


class QuietDesk(FakeDesk):
    """FakeDesk with freeze/thaw, guard and card_apps/card_busy tracking."""

    def __init__(self):
        super().__init__(free=20, card=QUIET)
        self.frozen = set()
        self.freeze_calls = []
        self.thaw_calls = []
        self.fail_freeze = set()
        self.fail_thaw = set()
        self.guards_started = []
        self.guards_stopped = []
        self.apps = {"total": 10240, "foreign": 1000, "pids": {}}
        self.busy = {}

    def freeze(self, unit):
        self.freeze_calls.append(unit)
        if unit in self.fail_freeze:
            return False
        self.frozen.add(unit)
        return True

    def thaw(self, unit):
        self.thaw_calls.append(unit)
        if unit in self.fail_thaw:
            return False
        self.frozen.discard(unit)
        return True

    def freezer_state(self, unit):
        return "frozen" if unit in self.frozen else "running"

    def card_apps(self):
        return self.apps

    def card_busy(self):
        return self.busy

    def start_guard(self, files, pid, my_born, token, deadline):
        unit = f"fake-guard-{pid}-{len(self.guards_started)}.service"
        self.guards_started.append((unit, pid, token, deadline))
        return unit

    def stop_guard(self, unit):
        if unit:
            self.guards_stopped.append(unit)


class QuietUnits(OwnState):
    """Unit tests for R2, R4, R5 quiet-window rules using a fake Desk."""

    def setUp(self):
        super().setUp()
        for each in heavy.SIGNALS:
            self.addCleanup(signal.signal, each, signal.getsignal(each))
        self.desk = QuietDesk()
        self.children = []
        self.addCleanup(lambda: [(c.kill(), c.wait()) for c in self.children])
        for name, val in (("QUIET_DRAIN", 0.0), ("QUIET_POLL", 0.05), ("QUIET_GAP", 0.0)):
            self.addCleanup(setattr, heavy, name, getattr(heavy, name))
            setattr(heavy, name, val)

    def running_ticket(self, card=True, share=True, pause_budget=300, minutes=10):
        proc = subprocess.Popen(["sleep", "60"])
        self.children.append(proc)
        unit = f"telperion-heavy-{proc.pid}.scope"
        t = {
            **job(proc.pid, self.desk.clock - 5, 4, card=card, share=share, vram=2 if share else 0),
            "born": heavy.born(proc.pid), "state": "running", "started": self.desk.clock - 5,
            "unit": unit, "worktree": "/w/a", "command": "x",
            "minutes": minutes if card else None, "ranked": True,
        }
        if pause_budget is not None:
            t["pause_budget"] = pause_budget
        heavy.save(self.files, t)
        self.desk.running[unit] = {"max": 4 * GB, "now": 1 * GB, "peak": 1 * GB}
        return t

    def run_quiet(self, owner_unit, seconds, *, close_after=0.05, on_ready=None):
        import threading
        r_fd, w_fd = os.pipe()
        out = io.StringIO()
        err = io.StringIO()
        ready_ev = threading.Event()
        stop_ev = threading.Event()
        orig_write = out.write

        def hooked_write(s):
            res = orig_write(s)
            if "quiet\n" in s:
                ready_ev.set()
            return res
        out.write = hooked_write

        def driver():
            try:
                if close_after is not None:
                    while not ready_ev.wait(timeout=0.05):
                        if stop_ev.is_set():
                            return
                    if on_ready:
                        on_ready()
                    if close_after > 0:
                        stop_ev.wait(timeout=close_after)
            finally:
                with contextlib.suppress(OSError):
                    os.close(w_fd)

        t = threading.Thread(target=driver, daemon=True)
        t.start()
        try:
            with mock.patch.object(heavy, "own_scope", return_value=owner_unit), \
                    mock.patch.object(heavy, "ancestor_scopes", return_value={owner_unit}), \
                    contextlib.redirect_stderr(err):
                code = heavy.quiet(self.desk, self.files, seconds, stdin_fd=r_fd, out=out)
        finally:
            stop_ev.set()
            t.join(timeout=2.0)
            with contextlib.suppress(OSError):
                os.close(r_fd)
        return code, out.getvalue(), err.getvalue()

    def test_quiet_refuses_bad_seconds_and_non_card_callers(self):
        for bad in ("0", str(heavy.MAX_QUIET + 1), "-1"):
            with self.subTest(bad), contextlib.redirect_stderr(io.StringIO()):
                with self.assertRaises(SystemExit) as refused:
                    heavy.parse_quiet(["quiet", "--seconds", bad])
                self.assertEqual(refused.exception.code, 2)
        with mock.patch.object(heavy, "own_scope", return_value=None), \
                contextlib.redirect_stderr(io.StringIO()) as err:
            self.assertEqual(heavy.quiet(self.desk, self.files, 5), 2)
            self.assertIn("--card or --share", err.getvalue())
        cpu = self.running_ticket(card=False, share=False)
        with mock.patch.object(heavy, "own_scope", return_value=cpu["unit"]), \
                contextlib.redirect_stderr(io.StringIO()) as err:
            self.assertEqual(heavy.quiet(self.desk, self.files, 5), 2)
            self.assertIn("--card or --share", err.getvalue())

    def test_quiet_freezes_only_other_ticketed_scopes_and_holds_queue_lock(self):
        owner = self.running_ticket(card=True, share=True)
        peer = self.running_ticket(card=True, share=True)
        cpu = self.running_ticket(card=False, share=False)
        row_wait = self.running_ticket(card=False, share=False)
        (self.files.runtime / f"{row_wait['unit']}.row-waiting").touch()
        # Unticketed scope (e.g. another checkout's private TELPERION_HEAVY_STATE) must never be frozen.
        self.desk.running["telperion-heavy-999999.scope"] = {"max": 4 * GB, "now": 0, "peak": 0}
        seen_during = {}

        def check_while_quiet():
            seen_during["frozen"] = set(self.desk.frozen)
            seen_during["queue_locked"] = heavy.lock(self.files.queue) is None
            seen_during["quiet_state"] = self.files.quiet_state.exists()
            self.desk.clock += 3.0

        code, out, _ = self.run_quiet(owner["unit"], 10, close_after=0.05, on_ready=check_while_quiet)
        self.assertEqual(code, 0)
        self.assertEqual(out, "quiet\n")
        self.assertEqual(seen_during["frozen"], {peer["unit"], cpu["unit"]})
        self.assertTrue(seen_during["queue_locked"])
        self.assertTrue(seen_during["quiet_state"])
        self.assertEqual(self.desk.frozen, set(), "all scopes thawed on exit")
        self.assertFalse(self.files.quiet_state.exists())
        self.assertEqual(len(self.desk.guards_started), 1)
        self.assertEqual(self.desk.guards_stopped, [self.desk.guards_started[0][0]])
        self.assertAlmostEqual(heavy.paused_seconds(self.files, heavy.job_key(peer), self.desk.clock), 3.0, places=2)
        self.assertAlmostEqual(heavy.paused_seconds(self.files, heavy.job_key(cpu), self.desk.clock), 3.0, places=2)
        self.assertEqual(heavy.paused_seconds(self.files, heavy.job_key(owner), self.desk.clock), 0.0)

    def test_quiet_serializes_concurrent_callers(self):
        import threading
        self.running_ticket(card=True, share=True)
        b = self.running_ticket(card=True, share=True)
        events = []
        q_lock = heavy.lock(self.files.quiet)
        self.assertIsNotNone(q_lock)

        def release_later():
            time.sleep(0.25)
            events.append("first_released")
            fcntl.flock(q_lock, fcntl.LOCK_UN)
            q_lock.close()

        tb = threading.Thread(target=release_later, daemon=True)
        tb.start()
        code, out, _ = self.run_quiet(b["unit"], 5, close_after=0.05,
                                      on_ready=lambda: events.append("b_start"))
        tb.join(timeout=3.0)
        self.assertEqual((code, out), (0, "quiet\n"))
        self.assertEqual(events, ["first_released", "b_start"])

    def test_quiet_respects_pause_budget_and_old_script_card_jobs(self):
        import threading
        owner = self.running_ticket(card=True, share=True)
        capped = self.running_ticket(card=True, share=True, pause_budget=10)
        # Pre-seed 8 s already paused -> asking for 5 s exceeds budget (8 + 5 > 10).
        heavy.save_as(self.files.pauses, json.dumps(
            {heavy.job_key(capped): {"total": 8.0, "token": "prev", "at": self.desk.clock - 10}}))
        # Also test legacy card AND legacy non-card jobs (no pause_budget field -> budget 0).
        old_card = self.running_ticket(card=True, share=True, pause_budget=None)
        old_cpu = self.running_ticket(card=False, share=False, pause_budget=None)
        released = threading.Event()

        def finish_blockers():
            time.sleep(0.25)
            # No blocker should have been frozen while running.
            self.assertEqual(self.desk.freeze_calls, [])
            for blocker in (capped, old_card, old_cpu):
                self.desk.running.pop(blocker["unit"], None)
                (self.files.jobs / f"{blocker['pid']}.json").unlink(missing_ok=True)
            released.set()

        t = threading.Thread(target=finish_blockers, daemon=True)
        t.start()
        code, out, _ = self.run_quiet(owner["unit"], 5, close_after=0.05)
        t.join(timeout=2.0)
        self.assertTrue(released.is_set())
        self.assertEqual(code, 0)
        self.assertEqual(out, "quiet\n")
        self.assertEqual(self.desk.freeze_calls, [])

    def test_quiet_exits_124_when_cut_short_by_limit(self):
        owner = self.running_ticket(card=True, share=True)
        peer = self.running_ticket(card=True, share=True)

        def advance_past_limit():
            self.desk.clock += 2.0

        code, out, err = self.run_quiet(owner["unit"], 1, close_after=0.5, on_ready=advance_past_limit)
        self.assertEqual(code, heavy.LIMIT_EXIT)
        self.assertEqual(out, "quiet\n")
        self.assertIn("1 s limit", err)
        self.assertEqual(self.desk.frozen, set())

    def test_quiet_exits_75_when_disturbed_by_outside_gpu_job(self):
        owner = self.running_ticket(card=True, share=True)
        peer = self.running_ticket(card=True, share=True)
        live_pid = os.getpid()

        # 1. Foreign holds >= half VRAM at start -> refused before printing quiet.
        self.desk.apps = {"total": 10240, "foreign": 6000, "pids": {}}
        code, out, err = self.run_quiet(owner["unit"], 5, close_after=0.05)
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, ""))
        self.assertIn("half the card", err)
        self.assertEqual(self.desk.frozen, set())

        # 2. Unqueued telperion process at start -> refused.
        self.desk.apps = {"total": 10240, "foreign": 500,
                          "pids": {live_pid: ("user.slice", b"target/ci/examples/frames telperion", 400)}}
        code, out, err = self.run_quiet(owner["unit"], 5, close_after=0.05)
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, ""))
        self.assertIn("unqueued telperion", err)

        # 3. Quiet desktop client in baseline + own-scope child allowed; new foreign PID mid-window fails.
        self.desk.apps = {"total": 10240, "foreign": 500,
                          "pids": {live_pid: ("app.slice", b"Hyprland", 200)}}
        self.desk.busy = {live_pid: 5}
        code, out, _ = self.run_quiet(
            owner["unit"], 5, close_after=0.1,
            on_ready=lambda: self.desk.apps["pids"].__setitem__(
                os.getppid(), (owner["unit"], b"frames", 300)))
        self.assertEqual((code, out), (0, "quiet\n"))

        # Now inject a NEW non-queue process mid-window -> exits 75.
        self.desk.apps = {"total": 10240, "foreign": 500, "pids": {}}
        self.desk.busy = {}
        code, out, err = self.run_quiet(
            owner["unit"], 5, close_after=0.3,
            on_ready=lambda: self.desk.apps["pids"].__setitem__(live_pid, ("app.slice", b"blender", 500)))
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, "quiet\n"))
        self.assertIn("started on the card", err)
        self.assertEqual(self.desk.frozen, set())

        # 4. Existing baseline desktop process spikes SM >= FOREIGN_SM mid-window -> exits 75.
        self.desk.apps = {"total": 10240, "foreign": 500,
                          "pids": {live_pid: ("app.slice", b"chrome", 300)}}
        self.desk.busy = {live_pid: 2}
        code, out, err = self.run_quiet(
            owner["unit"], 5, close_after=0.3,
            on_ready=lambda: self.desk.busy.__setitem__(live_pid, heavy.FOREIGN_SM))
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, "quiet\n"))
        self.assertIn("active at", err)
        self.assertEqual(self.desk.frozen, set())

        # 5. Failed nvidia-smi pmon (busy is None) -> exits 75.
        self.desk.apps = {"total": 10240, "foreign": 500, "pids": {}}
        self.desk.busy = None
        code, out, err = self.run_quiet(owner["unit"], 5, close_after=0.05)
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, ""))
        self.assertIn("pmon", err)

        # 6. Exited newly observed GPU PID (empty cgroup, not in baseline) -> exits 75.
        self.desk.apps = {"total": 10240, "foreign": 500, "pids": {}}
        self.desk.busy = {}
        code, out, err = self.run_quiet(
            owner["unit"], 5, close_after=0.3,
            on_ready=lambda: self.desk.apps["pids"].__setitem__(99999999, ("", b"", 200)))
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, "quiet\n"))
        self.assertIn("started on the card", err)

        # 7. Paused sibling resumes early, disappears, or scope lookup fails -> exits 75.
        self.desk.apps = {"total": 10240, "foreign": 500, "pids": {}}
        self.desk.busy = {}
        code, out, err = self.run_quiet(
            owner["unit"], 5, close_after=0.3,
            on_ready=lambda: self.desk.frozen.discard(peer["unit"]))
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, "quiet\n"))
        self.assertIn("did not stay frozen", err)

        # Disappeared frozen sibling mid-window (e.g. cancelled and exited between polls) -> exits 75.
        code, out, err = self.run_quiet(
            owner["unit"], 5, close_after=0.3,
            on_ready=lambda: self.desk.running.pop(peer["unit"], None))
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, "quiet\n"))
        self.assertIn("did not stay frozen", err)
        self.desk.running[peer["unit"]] = {"max": 4 * GB, "now": 1 * GB, "peak": 1 * GB}

        # Failed scope lookup mid-window -> exits 75.
        orig_scopes = self.desk.scopes
        code, out, err = self.run_quiet(
            owner["unit"], 5, close_after=0.3,
            on_ready=lambda: setattr(self.desk, "scopes", lambda: None))
        self.desk.scopes = orig_scopes
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, "quiet\n"))
        self.assertIn("did not report paused scopes", err)

    def test_failed_freeze_aborts_and_thaws_already_frozen_and_failed_thaw_keeps_guard(self):
        owner = self.running_ticket(card=True, share=True)
        peer1 = self.running_ticket(card=True, share=True)
        peer2 = self.running_ticket(card=True, share=True)
        # Failed freeze on peer2 must abort before printing quiet and thaw peer1.
        self.desk.fail_freeze.add(peer2["unit"])
        code, out, err = self.run_quiet(owner["unit"], 5, close_after=0.05)
        self.assertEqual((code, out), (1, ""))
        self.assertIn("could not freeze", err)
        self.assertEqual(self.desk.frozen, set())
        self.assertFalse(self.files.quiet_state.exists())
        self.assertEqual(len(self.desk.guards_stopped), len(self.desk.guards_started))

        # Failed freeze + failed scopes() lookup must still abort (never assume sibling exited).
        orig_scopes = self.desk.scopes
        orig_freeze = self.desk.freeze
        def freeze_then_drop_scopes(u):
            ok = orig_freeze(u)
            if not ok:
                self.desk.scopes = lambda: None
            return ok
        self.desk.freeze = freeze_then_drop_scopes
        code, out, err = self.run_quiet(owner["unit"], 5, close_after=0.05)
        self.desk.freeze = orig_freeze
        self.desk.scopes = orig_scopes
        self.assertEqual((code, out), (1, ""))
        self.assertIn("could not freeze", err)
        self.assertEqual(self.desk.frozen, set())

        # Failed thaw + unavailable freezer_state() must retain quiet_state and guard.
        self.desk.fail_freeze.clear()
        self.desk.fail_thaw.add(peer1["unit"])
        orig_fs = self.desk.freezer_state
        orig_thaw = self.desk.thaw
        def thaw_then_drop_fs(u):
            ok = orig_thaw(u)
            if not ok:
                self.desk.freezer_state = lambda x: None if x == u else orig_fs(x)
            return ok
        self.desk.thaw = thaw_then_drop_fs
        code, out, err = self.run_quiet(owner["unit"], 5, close_after=0.05)
        self.desk.thaw = orig_thaw
        self.desk.freezer_state = orig_fs
        self.assertEqual((code, out), (1, "quiet\n"))
        self.assertIn("could not thaw", err)
        self.assertIn(peer1["unit"], self.desk.frozen)
        self.assertTrue(self.files.quiet_state.exists())
        self.assertEqual(heavy.read_json(self.files.quiet_state)["units"], [peer1["unit"]])
        self.assertLess(len(self.desk.guards_stopped), len(self.desk.guards_started))
        # Once thaw works again, retry clears recovery state cleanly.
        self.desk.fail_thaw.clear()
        tok = heavy.read_json(self.files.quiet_state)["token"]
        self.assertTrue(heavy.finish_quiet(self.desk, self.files, tok))
        self.assertEqual(self.desk.frozen, set())
        self.assertFalse(self.files.quiet_state.exists())

    def test_deadline_checked_before_readiness_and_before_accepting_eof(self):
        owner = self.running_ticket(card=True, share=True)
        self.running_ticket(card=True, share=True)
        # Case 1: clock already past deadline after baseline disturbance probe before readiness.
        orig_apps = self.desk.card_apps
        def slow_apps():
            self.desk.clock += 5.0
            return orig_apps()
        self.desk.card_apps = slow_apps
        code, out, err = self.run_quiet(owner["unit"], 2, close_after=0.05)
        self.desk.card_apps = orig_apps
        self.assertEqual((code, out), (heavy.LIMIT_EXIT, ""))
        self.assertIn("before readiness", err)

        # Case 2: EOF pending, but clock moved past deadline while select was descheduled.
        def expire_then_eof():
            self.desk.clock += 5.0
        code, out, err = self.run_quiet(owner["unit"], 2, close_after=0.0, on_ready=expire_then_eof)
        self.assertEqual((code, out), (heavy.LIMIT_EXIT, "quiet\n"))
        self.assertIn("2 s limit", err)

    def test_paused_seconds_no_gap_no_double_count_pid_reuse_and_run_close(self):
        for each in heavy.SIGNALS:
            self.addCleanup(signal.signal, each, signal.getsignal(each))
        u = "telperion-heavy-42.scope"
        key1 = "42 100.0"
        key2 = "42 200.0"  # same PID reused later with different born time
        heavy.save_as(self.files.quiet_state, json.dumps({
            "token": "tok1", "pid": os.getpid(), "born": heavy.born(os.getpid()),
            "owner": "owner.scope", "units": [u], "keys": {u: key1},
            "since": 1000.0, "deadline": 1020.0, "guard": None,
        }))
        self.assertAlmostEqual(heavy.paused_seconds(self.files, key1, 1007.0), 7.0)
        # Reversed read order: simulate finish_quiet committing + unlinking between the two reads.
        orig_read = heavy.read_json
        state_snap = orig_read(self.files.quiet_state)
        def interleaved_read(path):
            val = orig_read(path)
            if path == self.files.quiet_state and self.files.quiet_state.exists():
                heavy.commit_pause(self.files, state_snap, 1007.0, [u], {key1})
                self.files.quiet_state.unlink(missing_ok=True)
            return val
        with mock.patch.object(heavy, "read_json", side_effect=interleaved_read):
            self.assertAlmostEqual(heavy.paused_seconds(self.files, key1, 1007.0), 7.0)
        # After unlink, committed total remains 7.0 and reused PID key2 sees 0.0!
        self.assertAlmostEqual(heavy.paused_seconds(self.files, key1, 1009.0), 7.0)
        self.assertEqual(heavy.paused_seconds(self.files, key2, 1009.0), 0.0)
        # Run.close() subtracts paused from ran and logs paused; exclusive --card has pause_budget=0.
        _, opts, cmd = heavy.parse(["4", "--share", "--", "echo", "hi"], self.files)
        run = heavy.Run(self.desk, self.files, opts, cmd)
        run.job.update(pid=42, born=100.0, unit=u, state="running", started=self.desk.clock - 20)
        run.child = object()
        run.close(0)
        logged = heavy.log_lines(self.files)[0][-1]
        self.assertEqual((logged["ran"], logged["paused"]), (13, 7))
        _, excl_opts, _ = heavy.parse(["4", "--card", "--", "echo", "hi"], self.files)
        self.assertEqual(heavy.Run(self.desk, self.files, excl_opts, cmd).job["pause_budget"], 0)

    def test_reap_stale_quiet_and_thaw_guard_recover_and_ignore_old_tokens(self):
        peer = self.running_ticket(card=True, share=True)
        other = self.running_ticket(card=True, share=True)
        # Other job had an older pause record (> 60 s ago) that must survive recovery pruning.
        heavy.save_as(self.files.pauses, json.dumps(
            {heavy.job_key(other): {"total": 12.0, "token": "old", "at": self.desk.clock - 300}}))
        dead = subprocess.Popen(["true"])
        dead.wait()
        self.desk.frozen.add(peer["unit"])
        heavy.save_as(self.files.quiet_state, json.dumps({
            "token": "dead-tok", "pid": dead.pid, "born": 0.1,
            "owner": "owner.scope", "units": [peer["unit"]],
            "keys": {peer["unit"]: heavy.job_key(peer)},
            "since": self.desk.clock - 4.0, "deadline": self.desk.clock + 10.0,
            "guard": "fake-guard-dead.service",
        }))
        self.assertTrue(heavy.reap_stale_quiet(self.desk, self.files))
        self.assertEqual(self.desk.frozen, set())
        self.assertFalse(self.files.quiet_state.exists())
        self.assertAlmostEqual(heavy.paused_seconds(self.files, heavy.job_key(peer), self.desk.clock), 4.0, places=2)
        self.assertAlmostEqual(heavy.paused_seconds(self.files, heavy.job_key(other), self.desk.clock), 12.0, places=2)
        # Stale _thaw call with old token must never thaw a newer quiet window.
        self.desk.frozen.add(peer["unit"])
        heavy.save_as(self.files.quiet_state, json.dumps({
            "token": "new-tok", "pid": os.getpid(), "born": heavy.born(os.getpid()),
            "owner": "owner.scope", "units": [peer["unit"]],
            "keys": {peer["unit"]: heavy.job_key(peer)},
            "since": self.desk.clock, "deadline": self.desk.clock + 10.0, "guard": None,
        }))
        self.assertEqual(heavy._thaw(self.desk, self.files, dead.pid, 0.1, "dead-tok", self.desk.clock), 0)
        self.assertIn(peer["unit"], self.desk.frozen, "old guard token must not thaw newer quiet window")

    def test_start_guard_resolves_relative_state_path(self):
        captured = {}
        def fake_run(argv, **_kw):
            captured["argv"] = argv
            return mock.Mock(returncode=0)
        with mock.patch.dict(os.environ, {"TELPERION_HEAVY_STATE": "rel-state"}), \
                mock.patch.object(heavy.subprocess, "run", side_effect=fake_run):
            unit = heavy.Desk().start_guard(self.files, 123, 1.0, "tok", 999.0)
        self.assertEqual(unit, "telperion-quiet-guard-123.service")
        expected = f"--setenv=TELPERION_HEAVY_STATE={Path('rel-state').resolve()}"
        self.assertIn(expected, captured["argv"])


class QuietRealScope(OwnState):
    """End-to-end R2, R3, R4, R5, R7 tests on real systemd scopes and real freeze/thaw."""

    def setUp(self):
        super().setUp()
        try:
            subprocess.run(["systemd-run", "--user", "--scope", "--quiet", "true"], check=True,
                           stderr=subprocess.DEVNULL, timeout=10)
        except (OSError, subprocess.SubprocessError):
            self.skipTest("no systemd user manager")
        (self.at / "bin").mkdir()
        # Fake nvidia-smi with zero processes so live desk GPU jobs never disturb isolated tests.
        smi = self.at / "bin" / "nvidia-smi"
        smi.write_text(f"#!/bin/bash\nif [[ $1 == pmon ]]; then exit 0; fi\necho '{SMI.replace('APPS', '')}'\n")
        smi.chmod(0o755)
        self.env = {
            **os.environ, **self.env, "TELPERION_HEAVY_RESERVE": "-1000",
            "PATH": f"{self.at}/bin:{os.environ['PATH']}",
        }
        self.env.pop("TELPERION_CARD", None)
        self.env.pop("TELPERION_UNIT", None)
        self.procs = []
        self.units = []
        self.addCleanup(self._cleanup_all)

    def _cleanup_all(self):
        for u in self.units:
            subprocess.run(["systemctl", "--user", "thaw", u], stderr=subprocess.DEVNULL)
        for p in self.procs:
            if p.poll() is None:
                p.kill()
            with contextlib.suppress(Exception):
                p.wait(timeout=5)
            for stream in (p.stdout, p.stderr):
                if stream:
                    stream.close()
        for u in self.units:
            subprocess.run(["systemctl", "--user", "stop", u], stderr=subprocess.DEVNULL)
            subprocess.run(["systemctl", "--user", "reset-failed", u], stderr=subprocess.DEVNULL)

    def spawn_job(self, *args):
        p = subprocess.Popen(
            [sys.executable, str(HERE / "telperion_heavy.py"), *args],
            env=self.env, cwd=self.at, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
        )
        unit = f"telperion-heavy-{p.pid}.scope"
        self.procs.append(p)
        self.units.append(unit)
        return p, unit

    def freezer_state(self, unit):
        r = subprocess.run(["systemctl", "--user", "show", unit, "-p", "FreezerState", "--value"],
                           capture_output=True, text=True)
        return r.stdout.strip()

    def test_quiet_freezes_sibling_and_recovers_on_eof_crash_sigkill_cancel_and_timeout(self):
        ticks = self.at / "ticks"
        stop = self.at / "stop"
        sib_cmd = f"while [ ! -e {stop} ]; do echo x >> {ticks}; sleep 0.05; done"
        sib, sib_unit = self.spawn_job("1", "--share", "--", "bash", "-c", sib_cmd)
        self.assertTrue(eventually(lambda: ticks.exists() and len(ticks.read_text().splitlines()) >= 3))

        def assert_frozen_then_resumed(check_still_ticks_stopped=True):
            self.assertTrue(eventually(lambda: self.freezer_state(sib_unit) == "frozen", 8))
            if check_still_ticks_stopped:
                n0 = len(ticks.read_text().splitlines())
                time.sleep(0.25)
                self.assertEqual(len(ticks.read_text().splitlines()), n0, "sibling stopped while frozen")

        def assert_thawed_and_advancing():
            self.assertTrue(eventually(lambda: self.freezer_state(sib_unit) == "running", 8))
            n0 = len(ticks.read_text().splitlines())
            self.assertTrue(eventually(lambda: len(ticks.read_text().splitlines()) >= n0 + 3, 5))

        heavy_py = str(HERE / "telperion_heavy.py")

        # 1. Normal EOF: asking job holds quiet pipe, closes stdin -> exits 0, sibling thaws.
        mark1 = self.at / "m1"
        go1 = self.at / "go1"
        p1, _ = self.spawn_job(
            "1", "--share", "--", sys.executable, "-c",
            f"import subprocess, sys, time, pathlib\n"
            f"q = subprocess.Popen([sys.executable, {heavy_py!r}, 'quiet', '--seconds', '8'], "
            f"stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)\n"
            f"assert q.stdout.readline().strip() == 'quiet'\n"
            f"pathlib.Path({str(mark1)!r}).touch()\n"
            f"while not pathlib.Path({str(go1)!r}).exists(): time.sleep(0.05)\n"
            f"q.stdin.close(); sys.exit(q.wait())\n")
        self.assertTrue(eventually(mark1.exists, 10))
        assert_frozen_then_resumed()
        go1.touch()
        self.assertEqual(p1.wait(10), 0)
        assert_thawed_and_advancing()

        # 2. Harness crash (SIGKILL of harness holding pipe): quiet sees EOF and thaws sibling.
        mark2 = self.at / "m2"
        hpid2 = self.at / "hpid2"
        p2, _ = self.spawn_job(
            "1", "--share", "--", sys.executable, "-c",
            f"import os, subprocess, sys, time, pathlib\n"
            f"pathlib.Path({str(hpid2)!r}).write_text(str(os.getpid()))\n"
            f"q = subprocess.Popen([sys.executable, {heavy_py!r}, 'quiet', '--seconds', '10'], "
            f"stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)\n"
            f"assert q.stdout.readline().strip() == 'quiet'\n"
            f"pathlib.Path({str(mark2)!r}).touch()\n"
            f"time.sleep(60)\n")
        self.assertTrue(eventually(mark2.exists, 10))
        assert_frozen_then_resumed(False)
        os.kill(int(hpid2.read_text()), signal.SIGKILL)
        p2.wait(10)
        assert_thawed_and_advancing()

        # 3. SIGKILL directly to `quiet`: external transient systemd guard wakes and thaws sibling!
        mark3 = self.at / "m3"
        qpid3 = self.at / "qpid3"
        p3, _ = self.spawn_job(
            "1", "--share", "--", sys.executable, "-c",
            f"import subprocess, sys, time, pathlib\n"
            f"q = subprocess.Popen([sys.executable, {heavy_py!r}, 'quiet', '--seconds', '15'], "
            f"stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)\n"
            f"pathlib.Path({str(qpid3)!r}).write_text(str(q.pid))\n"
            f"assert q.stdout.readline().strip() == 'quiet'\n"
            f"pathlib.Path({str(mark3)!r}).touch()\n"
            f"q.wait()\n")
        self.assertTrue(eventually(mark3.exists, 10))
        assert_frozen_then_resumed(False)
        os.kill(int(qpid3.read_text()), signal.SIGKILL)
        p3.wait(10)
        assert_thawed_and_advancing()
        self.assertTrue(eventually(lambda: not self.files.quiet_state.exists(), 5))

        # 4. Cancel asking job (`telperion-heavy cancel <pid>`): sibling thaws!
        mark4 = self.at / "m4"
        p4, _ = self.spawn_job(
            "1", "--share", "--", sys.executable, "-c",
            f"import subprocess, sys, time, pathlib\n"
            f"q = subprocess.Popen([sys.executable, {heavy_py!r}, 'quiet', '--seconds', '15'], "
            f"stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)\n"
            f"assert q.stdout.readline().strip() == 'quiet'\n"
            f"pathlib.Path({str(mark4)!r}).touch()\n"
            f"time.sleep(60)\n")
        self.assertTrue(eventually(mark4.exists, 10))
        assert_frozen_then_resumed(False)
        rc = subprocess.run([sys.executable, heavy_py, "cancel", str(p4.pid)],
                            env=self.env, capture_output=True, text=True, timeout=10).returncode
        self.assertEqual(rc, 0)
        p4.wait(10)
        assert_thawed_and_advancing()

        # 5. Seconds expire (`--seconds 1` while stdin stays open): quiet exits 124 and sibling thaws!
        p5, _ = self.spawn_job(
            "1", "--share", "--", sys.executable, "-c",
            f"import subprocess, sys\n"
            f"q = subprocess.Popen([sys.executable, {heavy_py!r}, 'quiet', '--seconds', '1'], "
            f"stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)\n"
            f"assert q.stdout.readline().strip() == 'quiet'\n"
            f"sys.exit(q.wait())\n")
        self.assertEqual(p5.wait(15), heavy.LIMIT_EXIT)
        assert_thawed_and_advancing()

        # 6. Cancel a FROZEN sibling job (`end_scope` thaws before stop so it exits cleanly).
        mark6 = self.at / "m6"
        go6 = self.at / "go6"
        p6, _ = self.spawn_job(
            "1", "--share", "--", sys.executable, "-c",
            f"import subprocess, sys, time, pathlib\n"
            f"q = subprocess.Popen([sys.executable, {heavy_py!r}, 'quiet', '--seconds', '10'], "
            f"stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)\n"
            f"assert q.stdout.readline().strip() == 'quiet'\n"
            f"pathlib.Path({str(mark6)!r}).touch()\n"
            f"while not pathlib.Path({str(go6)!r}).exists(): time.sleep(0.05)\n"
            f"q.stdin.close(); sys.exit(q.wait())\n")
        self.assertTrue(eventually(mark6.exists, 10))
        assert_frozen_then_resumed(False)
        rc = subprocess.run([sys.executable, heavy_py, "cancel", str(sib.pid)],
                            env=self.env, capture_output=True, text=True, timeout=10).returncode
        self.assertEqual(rc, 0)
        self.assertEqual(sib.wait(10), 128 + signal.SIGTERM)
        go6.touch()
        # Cancelling a frozen sibling thaws/removes it mid-window, invalidating the quiet window.
        self.assertEqual(p6.wait(10), heavy.DISTURBED_EXIT)

    def test_real_scope_paused_time_excluded_from_limit_and_log(self):
        """A 4 s active-limit job paused for 3 s survives past 4 s wall, ends at ~7 s wall,
        and logs ran ~= 4 and paused >= 2."""
        for each in heavy.SIGNALS:
            self.addCleanup(signal.signal, each, signal.getsignal(each))
        for name in ("MINUTE", "KILL_AFTER"):
            self.addCleanup(setattr, heavy, name, getattr(heavy, name))
        heavy.MINUTE = 4
        heavy.KILL_AFTER = 1

        desk = heavy.Desk()
        desk.memory = lambda: (62 * GB, 1000 * GB)
        desk.card = lambda: {**QUIET, "use": 40, "scopes": {}}

        import threading
        heavy_py = str(HERE / "telperion_heavy.py")
        started_mark = self.at / "victim.started"
        # Start a quiet caller in a sibling real scope once victim is running, holding for 3 s.
        def pause_victim():
            if not eventually(started_mark.exists, 10):
                return
            p, _ = self.spawn_job(
                "1", "--share", "--", sys.executable, "-c",
                f"import subprocess, sys, time\n"
                f"q = subprocess.Popen([sys.executable, {heavy_py!r}, 'quiet', '--seconds', '4'], "
                f"stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)\n"
                f"assert q.stdout.readline().strip() == 'quiet'\n"
                f"time.sleep(3.0)\n"
                f"q.stdin.close(); sys.exit(q.wait())\n")
            p.wait(15)

        t = threading.Thread(target=pause_victim, daemon=True)
        t.start()
        t0 = time.monotonic()
        with contextlib.redirect_stderr(io.StringIO()):
            code = heavy.main(
                ["1", "--share", "--minutes", "1", "--", "bash", "-c",
                 f"touch {started_mark}; exec sleep 60"],
                desk, self.files,
            )
        wall = time.monotonic() - t0
        t.join(timeout=10)
        self.assertEqual(code, heavy.LIMIT_EXIT)
        self.assertGreaterEqual(wall, 6.0, f"should survive 3 s pause + 4 s active, wall={wall:.2f}s")
        lines = [l for l in heavy.log_lines(self.files)[0] if "victim.started" in l["command"]]
        self.assertEqual(len(lines), 1)
        row = lines[0]
        self.assertTrue(row["limit"])
        self.assertGreaterEqual(row["paused"], 2)
        self.assertLessEqual(row["ran"], 6, f"ran should exclude pause: {row}")

    def test_card_without_share_still_holds_card_alone(self):
        m_alone, m_share, done = self.at / "alone", self.at / "share", self.at / "done"
        p_alone, _ = self.spawn_job(
            "1", "--card", "--", "bash", "-c",
            f"touch {m_alone}; while [ ! -e {done} ]; do sleep 0.05; done")
        self.assertTrue(eventually(m_alone.exists, 10))
        p_share, _ = self.spawn_job("1", "--share", "--", "bash", "-c", f"touch {m_share}")
        time.sleep(1.5)
        self.assertFalse(m_share.exists(), "--share must wait while --card alone runs")
        done.touch()
        self.assertEqual(p_alone.wait(10), 0)
        self.assertTrue(eventually(m_share.exists, 10))
        self.assertEqual(p_share.wait(10), 0)


def _replay_cli(argv):
    import argparse
    parser = argparse.ArgumentParser(description="Replay a telperion-heavy log.jsonl before and after.")
    parser.add_argument("--replay", required=True, help="path to log.jsonl")
    parser.add_argument("--hours", type=float, default=24.0, help="trailing hours to replay (0 = all)")
    parser.add_argument("--until", type=int, help="end unix timestamp (default: last row)")
    parser.add_argument("--avail", type=float, default=26.0, help="desk available RAM GB before reserve")
    parser.add_argument("--foreign", type=int, default=1800, help="desktop VRAM MiB")
    parser.add_argument("--before", help="path to older telperion_heavy.py for before comparison")
    parser.add_argument("--profile", choices=("const", "ramp", "late60"), default="const")
    args = parser.parse_args(argv)
    rows = [json.loads(line) for line in Path(args.replay).read_text().splitlines() if line.strip()]
    until = args.until or rows[-1]["ended"]
    if args.hours > 0:
        start = until - args.hours * 3600
        pre = [row for row in rows if row["ended"] < start]
        window = [row for row in rows if start <= row["ended"] <= until]
    else:
        pre, window = [], [row for row in rows if row["ended"] <= until]
    real_wait = sum(row["waited"] for row in window) / 3600
    print(f"Window: {len(window)} jobs (real logged wait: {real_wait:.2f} h)")
    if args.before:
        old_spec = importlib.util.spec_from_file_location("telperion_heavy_old", args.before)
        old_mod = importlib.util.module_from_spec(old_spec)
        old_spec.loader.exec_module(old_mod)
        before = replay(window, module=old_mod, avail_gb=args.avail, foreign_mib=args.foreign,
                        profile=args.profile)
        print(f"Before: total={before['total_wait_s']/3600:.2f} h "
              f"(card={before['card_wait_s']/3600:.2f} h, noncard={before['noncard_wait_s']/3600:.2f} h | "
              f"mem={before['wait_mem_s']/3600:.2f} h, card={before['wait_card_s']/3600:.2f} h, "
              f"order={before['wait_order_s']/3600:.2f} h) "
              f"peaks=({before['max_peak_ram_gb']}/{before['ram_limit_gb']} GB, "
              f"{before['max_peak_vram_gb']}/{before['vram_free_gb']} GB) "
              f"over=({before['ram_overshoots']},{before['vram_overshoots']})")
    after = replay(window, module=heavy, pre_rows=pre, avail_gb=args.avail, foreign_mib=args.foreign,
                   profile=args.profile)
    print(f"After:  total={after['total_wait_s']/3600:.2f} h "
          f"(card={after['card_wait_s']/3600:.2f} h, noncard={after['noncard_wait_s']/3600:.2f} h | "
          f"mem={after['wait_mem_s']/3600:.2f} h, card={after['wait_card_s']/3600:.2f} h, "
          f"order={after['wait_order_s']/3600:.2f} h) "
          f"peaks=({after['max_peak_ram_gb']}/{after['ram_limit_gb']} GB, "
          f"{after['max_peak_vram_gb']}/{after['vram_free_gb']} GB) "
          f"over=({after['ram_overshoots']},{after['vram_overshoots']})")
    return 0


if __name__ == "__main__":
    if "--replay" in sys.argv:
        sys.exit(_replay_cli(sys.argv[1:]))
    sys.exit(unittest.main())
