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


if __name__ == "__main__":
    sys.exit(unittest.main())
