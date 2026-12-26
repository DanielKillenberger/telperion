"""The queue's tests: python3 -m unittest scripts/test_telperion_heavy.py

None needs a card, large memory or the desk's own queue: each has its own state
folder, and memory, card and clock are replaced. Some run real systemd scopes
and are skipped where there is no user manager. HEAVY=<script> runs the
black-box tests against another script.
"""
import contextlib
import datetime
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
import threading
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


def job(pid, since, mem, card=False, vram=0, share=False, born=1.0):
    uses_card = card or share
    return {"pid": pid, "born": born, "since": since, "mem": mem, "card": uses_card,
            "vram": vram if uses_card else 0, "share": uses_card, "unit": f"u{pid}"}


class Turns(unittest.TestCase):
    def test_an_older_job_that_can_start_goes_first(self):
        waiting = [job(1, 0, 6), job(2, 1, 6)]
        self.assertIsNone(heavy.refusal(waiting, 1, 10, None, 5))
        self.assertEqual(heavy.refusal(waiting, 2, 10, None, 5), "behind job 1")

    def test_a_smaller_job_passes_a_blocked_older_job_unless_next_pins_it(self):
        big = job(1, 0, 8)
        small = job(2, 1, 4)
        waiting = [big, small]
        # Without `next`, small passes blocked big even after 10 minutes.
        self.assertIn("memory:", heavy.refusal(waiting, 1, 5, None, 700))
        self.assertIsNone(heavy.refusal(waiting, 2, 5, None, 700))
        # With `next` pinning big, small waits behind job 1 so big gets its memory.
        key = heavy.job_key(big)
        self.assertEqual(heavy.refusal(waiting, 2, 5, None, 10, next_key=key), "behind job 1")
        # A pinned job reserves BOTH its RAM and its card memory, letting later jobs use only the surplus.
        card_big = job(3, 0, 8, share=True, vram=6)
        cpu_fit = job(4, 1, 2)
        cpu_steal = job(5, 2, 6)
        card_small = job(6, 3, 2, share=True, vram=2)
        tight_card = {**QUIET, "free": 5120}  # 10 GB RAM, 5 GB VRAM free: card_big needs 8 RAM + 7 VRAM
        ckey = heavy.job_key(card_big)
        line = [card_big, cpu_fit, cpu_steal, card_small]
        self.assertIn("card memory:", heavy.refusal(line, 3, 10, tight_card, 10, next_key=ckey))
        self.assertIsNone(heavy.refusal(line, 4, 10, tight_card, 10, next_key=ckey), "surplus 2 GB RAM allowed")
        self.assertEqual(heavy.refusal(line, 5, 10, tight_card, 10, next_key=ckey), "behind job 3")
        self.assertEqual(heavy.refusal(line, 6, 10, tight_card, 10, next_key=ckey), "behind job 3")

    def test_shared_jobs_hold_the_card_together_while_their_video_memory_fits(self):
        one, two = job(1, 0, 1, share=True, vram=3), job(2, 1, 1, share=True, vram=3)
        # 8.8 GB free: a running job took 1 of its 3, leaving 6.8 GB; one starts (takes 3 -> 3.8 left),
        # so two cannot fit (needs 4) and is blocked behind job 1.
        card = heavy.unclaimed({**QUIET, "scopes": {"u9": 1024}}, [job(9, 0, 1, share=True, vram=3)])
        self.assertIsNone(heavy.refusal([one, two], 1, 9, card, 0))
        self.assertEqual(heavy.refusal([one, two], 2, 9, card, 0), "behind job 1")
        # If two would not fit even solo (e.g. needs 7 GB on 6.8 free), it reports card memory.
        huge = job(3, 2, 1, share=True, vram=6)
        self.assertIn("card memory: 3.8 GB free of 7", heavy.refusal([one, huge], 3, 9, card, 0))

    def test_the_queue_steps_back_from_a_card_the_owner_uses(self):
        waiting = [job(1, 0, 1, share=True, vram=4)]
        self.assertIsNone(heavy.refusal(waiting, 1, 9, QUIET, 0))
        game = {**QUIET, "foreign": 6000}
        self.assertIn("other programs", heavy.refusal(waiting, 1, 9, game, 0))
        full = {**QUIET, "free": 4000}
        self.assertIn("card memory:", heavy.refusal(waiting, 1, 9, full, 0))
        self.assertIn("no reading", heavy.refusal(waiting, 1, 9, {}, 0))
        self.assertIsNone(heavy.refusal(waiting, 1, 9, None, 0), "a desk without a card")

    def test_wait_kind_classification_distinguishes_memory_card_both_and_order(self):
        one = job(1, 0, 4, share=True, vram=4)
        self.assertTrue(heavy.refusal([one], 1, 2, QUIET, 0).startswith("memory:"))
        self.assertNotIn("card memory:", heavy.refusal([one], 1, 2, QUIET, 0))
        only_card = heavy.refusal([one], 1, 8, {**QUIET, "free": 3000}, 0)
        self.assertFalse(only_card.startswith("memory:"))
        self.assertIn("card memory:", only_card)
        both = heavy.refusal([one], 1, 2, {**QUIET, "free": 3000}, 0)
        self.assertTrue(both.startswith("memory:"))
        self.assertIn("card memory:", both)


class Next(OwnState):
    """One simple `next <job>` pin for the operator."""

    def setUp(self):
        super().setUp()
        self.desk, self.children = FakeDesk(), []
        self.addCleanup(lambda: [(child.kill(), child.wait()) for child in self.children])

    def ticket(self, place, since, state="waiting", **more):
        self.children.append(subprocess.Popen(["sleep", "60"]))
        pid = self.children[-1].pid
        heavy.save(self.files, {**job(pid, self.desk.clock + since, 8), "born": heavy.born(pid),
                                "state": state, "worktree": place, "command": "x", "minutes": None, **more})
        return pid

    def call(self, *argv):
        out, told = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(told):
            code = heavy.main([str(word) for word in argv], self.desk, self.files)
        return code or 0, out.getvalue() + told.getvalue()

    def order(self):
        lines = self.call("status")[1].split("Waiting:")[1].split("Next:")[0].splitlines()[1:]
        return [int(line.split(":")[0]) for line in lines]

    def test_next_pins_one_waiting_job_and_clears(self):
        a, b, c = (self.ticket(f"/w/{name}", since) for since, name in enumerate(("aa", "bb", "cc")))
        self.assertEqual(self.order(), [a, b, c])
        self.assertIn("Next: none", self.call("status")[1])
        code, told = self.call("next", c)
        self.assertEqual(code, 0)
        self.assertIn(f"next  {c}:", told)
        self.assertEqual(self.order(), [c, a, b])
        status_out = self.call("status")[1]
        self.assertIn(f"Next: job {c}", status_out)
        self.assertIn(f"{c}: next, 8 GB", status_out)
        # Pinning another replaces the previous one.
        self.assertEqual(self.call("next", b)[0], 0)
        self.assertEqual(self.order(), [b, a, c])
        # Clearing unpins it.
        self.assertEqual(self.call("next", "clear")[0], 0)
        self.assertEqual(self.order(), [a, b, c])
        self.assertIn("Next: none", self.call("status")[1])

    def test_next_refuses_running_missing_or_bad_arguments(self):
        running = self.ticket("/w/r", 0, state="running")
        for bad, expected_code in (((running,), 1), ((1,), 1), (("bogus",), 2), ((), 2), (("1", "2"), 2)):
            with self.subTest(bad):
                code, _ = self.call("next", *bad)
                self.assertEqual(code, expected_code)
        self.assertFalse(self.files.next.exists())

    def test_next_serializes_with_queue_lock_and_status_recomputes_fresh_reasons(self):
        self.desk.free = 10  # 8 GB free after 2 GB reserve
        a = self.ticket("/w/aa", -2, mem=6, why="the queue: held by a measurement or a starting job")
        b = self.ticket("/w/bb", -1, mem=6, why=f"behind job {a}")
        # Status recomputes live admission reasons and never leaks stale lock/systemd reasons.
        before = self.call("status")[1]
        self.assertNotIn("the queue:", before)
        self.assertIn(f"{b}: 6 GB, 0 min, for behind job {a}", before)
        # Immediately after `next b`, status shows b first (no stale `behind job a`) and a behind b.
        self.assertEqual(self.call("next", b)[0], 0)
        after = self.call("status")[1]
        self.assertNotIn(f"{b}: next, 6 GB, 0 min, for behind job {a}", after)
        self.assertIn(f"{a}: 6 GB, 0 min, for behind job {b}", after)
        # While queue lock is held (e.g. Run.start consuming next.json), set_next waits and fails cleanly if busy.
        held = heavy.lock(self.files.queue)
        self.assertIsNotNone(held)
        try:
            with mock.patch.object(heavy, "lock", return_value=None):
                code, told = self.call("next", a)
            self.assertEqual(code, 1)
            self.assertIn("queue busy", told)
        finally:
            fcntl.flock(held, fcntl.LOCK_UN)
            held.close()
        # Run.wait_turn does not save transient lock/systemd operational messages into ticket["why"].
        _, opts, cmd = heavy.parse(["6", "--", "echo", "hi"], self.files)
        run = heavy.Run(self.desk, self.files, opts, cmd)
        calls = {"n": 0}
        def look_then_go():
            calls["n"] += 1
            if calls["n"] == 1:
                return "systemd: it does not say what is running", "order", False
            return None, None, True
        run.look = look_then_go
        run.start = lambda: None
        with mock.patch.object(heavy.time, "sleep", lambda _: None), \
                contextlib.redirect_stderr(io.StringIO()):
            run.wait_turn()
        self.assertNotIn("why", run.job)

    def test_a_missing_or_damaged_next_file_pins_nothing(self):
        a, b = self.ticket("/w/aa", 0), self.ticket("/w/bb", 1)
        for text in (None, "", "{", "[1]", '{"key": 123}', '{"key": ""}', '{"key": "999999 0.1"}', "\0\0"):
            with self.subTest(text):
                if text is not None:
                    self.files.next.write_text(text)
                self.assertEqual(self.order(), [a, b])
                self.assertIn("Next: none", self.call("status")[1])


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

    def test_card_and_share_options_and_legacy_card_notice(self):
        for argv, expected in (
            (["--share"], (True, True, heavy.SHARED_GPU, False)),
            (["--card", "--share", "--gpu", "1"], (True, True, 1, False)),
            (["--gpu", "4"], (True, True, 4, False)),
            (["--card"], (True, True, heavy.CARD_GPU, True)),
            (["--card", "--gpu", "5"], (True, True, 5, True)),
            (["--card", "--gpu", "0"], (True, True, heavy.CARD_GPU, True)),
            (["--gpu", "0"], (False, False, 0, False)),
            ([], (False, False, 0, False)),
        ):
            with self.subTest(argv):
                options, _ = self.parsed("5", *argv, "--", "x")
                self.assertEqual((options.card, options.share, options.gpu, options.legacy_card), expected)
        # Running --card without --share prints one stderr notice naming `quiet` and shared VRAM.
        err = io.StringIO()
        with mock.patch.object(heavy, "Run", return_value=lambda: 0), \
                mock.patch.dict(os.environ, {}, clear=False), \
                contextlib.redirect_stderr(err):
            os.environ.pop("TELPERION_CARD", None)
            os.environ.pop("TELPERION_DETACHED", None)
            self.assertEqual(heavy.main(["5", "--card", "--", "x"], FakeDesk(), self.files), 0)
        lines = [line for line in err.getvalue().splitlines() if line.strip()]
        self.assertEqual(len(lines), 1)
        self.assertIn("shares the card", lines[0])
        self.assertIn(f"{heavy.CARD_GPU} GB", lines[0])
        self.assertIn("quiet", lines[0])
        # Under --detach, the detached child does not print the notice a second time.
        err2 = io.StringIO()
        with mock.patch.object(heavy, "Run", return_value=lambda: 0), \
                mock.patch.dict(os.environ, {"TELPERION_DETACHED": "u1"}), \
                contextlib.redirect_stderr(err2):
            self.assertEqual(heavy.main(["5", "--card", "--", "x"], FakeDesk(), self.files), 0)
        self.assertEqual(err2.getvalue(), "")

    def test_what_is_refused(self):
        for each in heavy.SIGNALS:
            self.addCleanup(signal.signal, each, signal.getsignal(each))
        for argv in (["8", "--share", "--minutes", "31", "--", "x"], ["8", "--minutes", "5", "--", "x"],
                     ["8", "--share"], ["0", "--", "x"], ["61", "--", "x"],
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

    def test_a_job_that_waits_for_card_memory_leaves_its_memory_to_others(self):
        """12 GB RAM, 9 GB free VRAM: 2 GB/5 GB-VRAM runs, 8 GB/5 GB-VRAM waits on card memory,
        and 8 GB without card starts."""
        self.heavy("2", "--share", "--gpu", "5", *self.running("first"))
        self.assertTrue(self.ran("first"))
        self.heavy("8", "--share", "--gpu", "5", "--", *self.marks("second"))
        self.assertTrue(eventually(lambda: len(list(self.files.jobs.glob("*.json"))) >= 2))
        self.heavy("8", "--", *self.marks("third"))
        self.assertTrue(self.ran("third"), "CPU job starts while card job waits on card memory")
        self.assertFalse((self.at / "second").exists())

    def test_shared_and_legacy_card_jobs_run_together_while_vram_fits(self):
        self.heavy("1", "--share", *self.running("one"))
        self.heavy("1", "--card", *self.running("two"))
        self.assertTrue(self.ran("one") and self.ran("two"), "--card now shares the card")
        (self.at / "done").touch()

    def test_cancel_ends_the_job_with_that_number_and_no_other(self):
        ends = self.heavy("1", "--share", "--gpu", "5", *self.running("ends"))
        self.assertTrue(self.ran("ends"))
        waits, stays = (self.heavy("1", "--share", "--gpu", "5", *self.running(name))
                        for name in ("waits", "stays"))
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

    def test_next_reaches_the_jobs_that_already_wait(self):
        self.heavy("1", "--share", "--gpu", "5", *self.running("holds"))
        self.assertTrue(self.ran("holds"))
        older = self.heavy("1", "--share", "--gpu", "5", "--", *self.marks("older"))
        self.assertTrue(eventually((self.files.jobs / f"{older.pid}.json").exists))
        younger = self.heavy("1", "--share", "--gpu", "5", "--", *self.marks("younger"))
        self.assertTrue(eventually((self.files.jobs / f"{younger.pid}.json").exists))
        self.assertEqual(self.heavy("next", str(younger.pid)).wait(10), 0)
        (self.at / "done").touch()
        self.assertTrue(self.ran("younger"))
        self.assertFalse((self.at / "older").exists())
        self.assertFalse(self.files.next.exists(), "next pin clears once pinned job starts")

    def test_a_queue_process_told_to_end_ends_its_job(self):
        child = self.heavy("1", "--share", "--", *self.marks("up", "exec sleep 60"))
        self.assertTrue(self.ran("up"))
        child.terminate()
        self.assertEqual(child.wait(10), 128 + signal.SIGTERM)
        self.assertEqual(list(self.files.jobs.iterdir()), [])
        self.assertEqual(heavy.log_lines(self.files)[0][0]["exit"], 128 + signal.SIGTERM)

    def test_learned_history_admits_two_jobs_together_while_keeping_their_cap(self):
        """12 GB free after 2 GB reserve: two 8 GB jobs would not fit on their caps,
        but past runs peaking at 1.5 GB let both run concurrently with MemoryMax=8G."""
        script = self.at / "job.sh"
        script.write_text(f"#!/bin/bash\ntouch \"$1\"\nwhile [ ! -e {self.at}/done ]; do sleep 0.1; done\n")
        script.chmod(0o755)
        seed = {"ended": int(time.time()) - 60, "worktree": str(self.at),
                "command": f"bash {script} {self.at}/prev.txt",
                "waited": 0, "ran": 60, "asked_gb": 8, "peak_gb": 1.5, "card": False,
                "asked_gpu_gb": 0, "peak_gpu_gb": None, "exit": 0, "limit": False}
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

    def test_child_started_inside_queued_job_inherits_parent_turn(self):
        """An outer queued job begins first; a middle job waits on card memory; a child
        started inside the outer job counts its turn from the outer job and goes first."""
        holder = self.heavy("1", "--share", "--gpu", "5", *self.running("holder"))
        self.assertTrue(self.ran("holder"))
        outer = self.heavy("1", "--", "bash", "-c",
                           f"touch {self.at}/outer_up; "
                           f"while [ ! -e {self.at}/launch_child ]; do sleep 0.1; done; "
                           f"{SCRIPT} 1 --share --gpu 5 -- bash -c 'touch {self.at}/child_ran; "
                           f"while [ ! -e {self.at}/child_done ]; do sleep 0.1; done'")
        self.assertTrue(self.ran("outer_up"))
        time.sleep(0.2)
        middle = self.heavy("1", "--share", "--gpu", "5", "--", *self.marks("middle_ran", "sleep 60"))
        self.assertTrue(eventually((self.files.jobs / f"{middle.pid}.json").exists))
        (self.at / "launch_child").touch()
        self.assertTrue(eventually(lambda: len(list(self.files.jobs.glob("*.json"))) >= 4))
        (self.at / "done").touch()
        self.assertTrue(self.ran("child_ran"), "child inherited outer turn ahead of middle")
        self.assertFalse((self.at / "middle_ran").exists())
        (self.at / "child_done").touch()
        self.assertEqual(outer.wait(10), 0)
        self.assertTrue(self.ran("middle_ran"))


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

    def started(self, command, delay=0):
        (self.at / "bin").mkdir()
        shims = {"nvidia-smi": f"echo '{SMI}'",
                 "systemd-run": f'sleep {delay}; exec {shutil.which("systemd-run")} "$@"'}
        for name, text in shims.items():
            (self.at / "bin" / name).write_text(f"#!/bin/bash\n{text}\n")
            (self.at / "bin" / name).chmod(0o755)
        env = {**os.environ, **self.env, "TELPERION_HEAVY_RESERVE": "-1000",
               "PATH": f"{self.at}/bin:{os.environ['PATH']}"}
        env.pop("TELPERION_CARD", None)
        child = subprocess.Popen([HERE / "telperion_heavy.py", "1", "--share", "--", "bash", "-c", command],
                                 env=env, stderr=subprocess.DEVNULL)
        self.addCleanup(child.wait)
        self.addCleanup(child.kill)
        return child

    def test_a_killed_queue_process_still_ends_its_card_job_and_helpers(self):
        child = self.started(f"""setsid -f bash -c "trap 'sleep 0.5; exit' TERM; echo \\$\\$ > {self.at}/pids; """
                             'while :; do sleep 0.1; done"; sleep 60')
        self.assertTrue(eventually(lambda: (self.at / "pids").exists() and (self.at / "pids").read_text()))
        pid = int((self.at / "pids").read_text())
        child.kill()
        child.wait()
        self.assertTrue(eventually(lambda: heavy.born(pid) is None, 10))

    def test_a_queue_process_killed_while_it_starts_its_job_leaves_nothing(self):
        child = self.started(f"echo $$ > {self.at}/pids; exec sleep 60", delay=1)
        self.assertTrue(eventually(lambda: any(
            '"running"' in ticket.read_text() for ticket in self.files.jobs.glob("*.json"))))
        child.kill()
        child.wait()
        time.sleep(2)
        self.assertFalse((self.at / "pids").exists(), "the job never starts")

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
        self.assertIn("quiet", told, "legacy --card notice printed")
        self.assertTrue(line["limit"])
        self.assertTrue(line["share"])
        self.assertEqual((line["card_use"], line["asked_gb"], line["exit"]), (40, 1, 124))
        self.assertGreater(line["peak_gb"], 0)
        self.assertEqual((line["asked_gpu_gb"], line["peak_gpu_gb"]), (heavy.CARD_GPU, 1.5))
        self.assert_ended(2)

    def test_a_card_job_that_finishes_takes_its_helper_with_it(self):
        code, _, line = self.queue("1", "--share", "--", *self.leaves("exit 3"))
        self.assertEqual((code, line["exit"], line["limit"]), (3, 3, False))
        self.assert_ended(1)


class Reports(OwnState):
    def ticket(self, state, since, **more):
        pid = more.pop("pid", os.getpid())
        one = {**job(pid, since, 8, share=True, vram=3), "born": heavy.born(pid), "unit": f"u{pid}",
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
        self.ticket("running", desk.clock - 900, started=desk.clock - 240, vram=3)
        self.ticket("waiting", desk.clock - 720, pid=os.getppid(), worktree="/w/two", vram=6,
                    why="the queue: stale operational text")
        text = self.printed("status", desk=desk)
        self.assertIn("Card: shared by 1, 50 % in use", text)
        self.assertIn("8 GB + card, 3 GB of it, 4 min of 10  /w/one: cargo test", text)
        # 9000 MiB free - 3072 MiB unclaimed by running job = 5928 MiB (~5.8 GB) free of 7 needed.
        self.assertIn("8 GB + card, 6 GB of it, 12 min, for card memory: 5.8 GB free of 7  /w/two: cargo test", text)
        self.assertNotIn("stale operational text", text)
        self.assertIn("Next: none", text)

    def test_a_command_that_asks_for_over_twice_its_peak_is_told_what_to_ask_for(self):
        asks = {**job(1, 0, 7, share=True, vram=3), "command": "draw"}
        runs = [{"command": "draw", "peak_gb": peak, "peak_gpu_gb": 1.7} for peak in (6.0, 0.5, 3.0, 1.0, 2.0, 0.8)]
        told = heavy.advice(runs, asks)  # the first run is the sixth from the end
        self.assertEqual(told, "7 GB of memory asked, at most 3.0 used in the last 5 runs: ask for 4")
        self.assertIn("ask for --gpu 1", heavy.advice([{**run, "peak_gpu_gb": 0.5} for run in runs], asks))
        self.assertEqual(heavy.advice(runs, {**asks, "mem": 6}), "", "twice the peak is still right")
        self.assertEqual(heavy.advice(runs[2:], asks), "", "four runs say too little")
        self.assertEqual(heavy.advice(runs, {**asks, "command": "other"}), "")
        old = [{"command": "draw", "peak_gb": None} for _ in runs]
        self.assertEqual(heavy.advice(old, asks), "")

    def test_a_spoiled_line_of_the_log_stops_no_job(self):
        self.files.log.write_bytes(b'{"command": "a"}\n\0\0\0\n{"command": "b"}\n')
        self.assertEqual([line["command"] for line in heavy.log_lines(self.files)[0]], ["a", "b"])

    def test_today_prints_waited_per_minute_run_today_and_per_hour(self):
        desk = FakeDesk()
        midnight = time.mktime((*time.localtime(desk.clock)[:3], 0, 0, 0, 0, 0, -1))
        desk.clock = midnight + 12 * 3600
        # Hour 08:00: 2 jobs, waited 300+60=360s (6m), ran 120+60=180s (3m) -> 2.00 min/min
        self.finished(ended=midnight + 8 * 3600 + 60, worktree="/w/one", waited=300, ran=120,
                      wait_mem=180, wait_card=120, wait_order=0)
        self.finished(ended=midnight + 8 * 3600 + 600, worktree="/w/one", waited=60, ran=60,
                      wait_mem=0, wait_card=0, wait_order=60)
        # Hour 10:00: 1 job, waited 120s (2m), ran 240s (4m) -> 0.50 min/min
        self.finished(ended=midnight + 10 * 3600 + 300, worktree="/w/two", waited=120, ran=240,
                      wait_mem=0, wait_card=120, wait_order=0)
        # Yesterday: excluded
        self.finished(ended=midnight - 100, worktree="/w/old", waited=9000, ran=60)
        text = self.printed("status", "--today", desk=desk)
        self.assertIn("Total waited: 8 min (memory 3 min, card 4 min, order 1 min)", text)
        # Overall: 480 / 420 = 1.14
        self.assertIn("Waited per minute run: 1.14 (8 min waited / 7 min run)", text)
        self.assertIn("By hour:", text)
        self.assertIn("08:00  2.00 min/min  (waited 6 min, ran 3 min, 2 jobs)", text)
        self.assertIn("10:00  0.50 min/min  (waited 2 min, ran 4 min, 1 jobs)", text)
        self.assertNotIn("Card waited under 50 %", text)
        self.assertIn("waited 6 min, ran 3 min, 2 jobs  /w/one", text)
        self.assertLess(text.index("/w/one"), text.index("/w/two"))
        # Zero-run edge case does not divide by zero.
        self.files.log.write_text(json.dumps({
            "ended": midnight + 11 * 3600, "worktree": "/w/z", "command": "z",
            "waited": 120, "ran": 0, "limit": False,
        }) + "\n")
        ztext = self.printed("status", "--today", desk=desk)
        self.assertIn("Waited per minute run: inf (2 min waited / 0 min run)", ztext)
        self.assertIn("11:00  inf min/min", ztext)

    def test_watch_speaks_once_and_only_when_needed(self):
        self.finished(limit=True)  # before the watch began
        watch, said = heavy.Watch(self.files), []
        holder = {"unit": "a", "state": "running", "card": True, "since": 0,
                  "worktree": "/w/one", "command": "ue"}
        waiter = {**holder, "unit": "b", "state": "waiting", "why": "card memory: 1.0 GB free of 4"}
        for now in range(0, 1200, 5):
            said += [(now, line) for line in watch.step([holder, waiter], now)]
        self.assertEqual(len(said), 1, said)
        self.assertIn("waits 10 min", said[0][1])
        self.finished(limit=True, ran=600)
        self.finished()
        self.assertEqual(list(watch.step([], 1200)),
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
        lock = self.at / "gpu.lock"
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


def _parse_time(value):
    if isinstance(value, (int, float)):
        return float(value)
    return datetime.datetime.fromisoformat(value).timestamp()


def _resolve_ranks(ranks, worktrees):
    resolved = []
    for entry in ranks:
        if isinstance(entry, dict):
            start, end, target, rank = entry["start"], entry["end"], entry["worktree"], entry["rank"]
        else:
            start, end, target, rank = entry
        start_ts = _parse_time(start)
        end_ts = float("inf") if end is None else _parse_time(end)
        matches = [wt for wt in worktrees if target == wt or target in wt] or [target]
        for wt in matches:
            resolved.append((start_ts, end_ts, wt, rank))
    return resolved


def _is_gate_part(item):
    cmd = item["command"]
    return (item["card"]
            and "nextest run" in cmd
            and any(tag in cmd for tag in (
                "a_graphics_card_answers", "package(telperion-render)", "package(telperion-tune)",
                "-p telperion-render", "-p telperion-tune")))


def replay(rows, *, module=heavy, pre_rows=(), avail_gb=26.0, foreign_mib=1800,
           vram_total_mib=10240, profile="const", ranks=(), holds=(), inherit_parents=True):
    """Replay log rows through `module`'s own admission code (no copy of the rules).

    Supports both the simplified shared-only queue and older `--before` revisions.
    """
    has_alone = hasattr(module, "ALONE")
    has_smart = hasattr(module, "add_history")
    has_r1 = hasattr(module, "drain_end")
    has_r3 = hasattr(module, "turn_of")
    card_default = getattr(module, "CARD_GPU", getattr(module, "SHARED_GPU", 2))
    history = {}
    if has_smart:
        module.add_history(history, pre_rows)

    parent_gates = []
    if inherit_parents and has_r3:
        for row in rows:
            if "gate.py --device" in row.get("command", ""):
                st = row["ended"] - max(0, row["ran"]) - max(0, row.get("paused") or 0)
                parent_gates.append((st - row["waited"], st, row["ended"], row["worktree"]))

    items = []
    for idx, row in enumerate(rows):
        end = row["ended"]
        ran = max(0, row["ran"])
        arr = end - ran - row.get("paused", 0) - row["waited"]
        agpu = row.get("asked_gpu_gb") or 0
        card = bool(row.get("card"))
        if has_alone:
            share = bool(row["share"]) if "share" in row else (card and agpu > 0)
            vram = agpu if card else 0
        else:
            share = card
            vram = (agpu or card_default) if card else 0
        mins = row.get("minutes") if card else None
        item = {
            "pid": idx + 1, "born": 1.0, "since": arr, "ran": ran, "mem": row["asked_gb"],
            "peak_real": row["asked_gb"] if row.get("peak_gb") is None else row["peak_gb"],
            "card": card, "share": share, "vram": vram,
            "gpu_peak_real": (vram if card else 0) if row.get("peak_gpu_gb") is None else row["peak_gpu_gb"],
            "unit": f"u{idx + 1}", "command": row["command"], "worktree": row["worktree"],
            "ranked": True, "minutes": mins, "raw": row,
        }
        if parent_gates and _is_gate_part(item):
            for parr, pst, pend, pwt in parent_gates:
                if row["worktree"] == pwt and pst <= arr <= pend and end <= pend + 2:
                    item["origin"] = parr
                    break
        items.append(item)
    items.sort(key=lambda item: (item["since"], item["pid"]))

    worktrees = sorted({item["worktree"] for item in items})
    rank_sched = _resolve_ranks(ranks, worktrees) if has_alone else []
    hold_sched = [(_parse_time(h["start"]), _parse_time(h["end"])) if isinstance(h, dict)
                  else (_parse_time(h[0]), _parse_time(h[1])) for h in holds] if has_alone else []
    event_times = sorted({ts for s, e, _, _ in rank_sched for ts in (s, e) if ts != float("inf")}
                         | {ts for s, e in hold_sched for ts in (s, e)})

    def ranks_at(now):
        return {wt: (rank, e) for s, e, wt, rank in rank_sched if s <= now < e}

    def turn(job_w):
        return module.turn_of(job_w) if has_r3 else job_w["since"]

    desk = SimDesk(avail_gb=avail_gb, vram_total_mib=vram_total_mib, foreign_mib=foreign_mib)
    waiting, running = [], {}
    next_i, n = 0, len(items)
    total_wait = total_ran = card_wait = noncard_wait = wait_mem = wait_card = wait_order = 0.0
    max_wait = max_short_wait = 0.0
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
        active_ranks = ranks_at(now)
        held = None
        if has_alone:
            held = None if not run_card else (module.SHARED if all(j.get("share") for j in run_card) else module.ALONE)
            if held is None and any(s <= now < e for s, e in hold_sched):
                held = module.ALONE
        drain_at = None
        if has_smart:
            for job_w in waiting:
                mem, vram = module.estimate(history, job_w)
                job_w.update(need_mem=mem, need_vram=vram)
                if has_r1:
                    job_w["need_ran"] = module.estimate_ran(history, job_w) if job_w.get("share") else None
            free = module.room(desk, scopes, run_all, now)
            card = module.unclaimed(desk.card(), run_card, now)
            if has_r1 and held == module.SHARED:
                drain_at = module.drain_end(history, run_card, now)
            ordered = module.serve_order(waiting, active_ranks, held, now) if has_alone else module.in_order(waiting)
        else:
            free = module.room(desk, scopes)
            card = module.unclaimed(desk.card(), run_card)
            ordered = module.in_order(waiting, active_ranks) if has_alone else module.in_order(waiting)
        return scopes, run_all, run_card, free, card, held, ordered, drain_at

    def ask_refusal(ordered, pid, free, card, held, now, drain_at, run_card):
        if has_r1:
            return module.refusal(ordered, pid, free, card, held, now, drain_at=drain_at, holders=run_card)
        if has_alone:
            return module.refusal(ordered, pid, free, card, held, now)
        return module.refusal(ordered, pid, free, card, now)

    def admit(now):
        nonlocal total_wait, total_ran, card_wait, noncard_wait, max_wait, max_short_wait
        nonlocal max_peak_ram, max_peak_vram, ram_overshoots, vram_overshoots
        changed = True
        while changed and waiting:
            changed = False
            scopes, run_all, run_card, free, card, held, ordered, drain_at = build_state(now)
            for job_w in ordered:
                why = ask_refusal(ordered, job_w["pid"], free, card, held, now, drain_at, run_card)
                if why is None:
                    waiting.remove(job_w)
                    w = now - job_w["since"]
                    total_wait += w
                    total_ran += job_w["ran"]
                    max_wait = max(max_wait, w)
                    if job_w["card"]:
                        card_wait += w
                    else:
                        noncard_wait += w
                    if job_w["ran"] < 180:
                        max_short_wait = max(max_short_wait, w)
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
        for ts in event_times:
            if ts > t:
                cands.append(ts)
                break
        if waiting:
            thresholds = []
            if hasattr(module, "PATIENCE"):
                thresholds.append(module.PATIENCE)
            if hasattr(module, "RANK_PATIENCE") and module.RANK_PATIENCE not in thresholds:
                thresholds.append(module.RANK_PATIENCE)
            for job_w in waiting:
                base = turn(job_w)
                for mins in thresholds:
                    due = base + mins * module.MINUTE
                    if due > t:
                        cands.append(due)
            if has_smart:
                gpu_settle = getattr(module, "GPU_SETTLE", module.SETTLE)
                gpu_steady = getattr(module, "GPU_STEADY", module.STEADY)
                for start, end, rj in running.values():
                    dur = max(1, end - start)
                    pairs = ((module.SETTLE, module.STEADY),)
                    if rj.get("share") and (gpu_settle, gpu_steady) != (module.SETTLE, module.STEADY):
                        pairs += ((gpu_settle, gpu_steady),)
                    for settle_s, steady_s in pairs:
                        if profile == "const":
                            wake = start + max(settle_s, steady_s)
                        elif profile == "ramp":
                            wake = max(start + settle_s, start + dur * 0.5 + steady_s)
                        else:
                            wake = max(start + settle_s, start + min(60, dur * 0.5) + steady_s)
                        if t < wake < end:
                            cands.append(wake)
        if not cands:
            raise ValueError(f"replay could not admit {len(waiting)} job(s)")
        nt = min(cands)
        dt = nt - t
        if dt > 0 and waiting:
            scopes, run_all, run_card, free, card, held, ordered, drain_at = build_state(t)
            for job_w in ordered:
                why = ask_refusal(ordered, job_w["pid"], free, card, held, t, drain_at, run_card)
                if why is not None:
                    solo = ask_refusal([job_w], job_w["pid"], free, card, held, t, None, run_card)
                    if solo is None:
                        wait_order += dt
                    else:
                        has_mem = solo.startswith("memory:") or ("memory" in solo and "card memory" not in solo)
                        has_card = "card" in solo
                        if has_mem and has_card:
                            wait_mem += dt / 2
                            wait_card += dt / 2
                        elif has_mem:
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
        "jobs": n, "total_wait_s": total_wait, "total_ran_s": total_ran,
        "wait_per_run": round(total_wait / total_ran, 3) if total_ran > 0 else 0.0,
        "card_wait_s": card_wait, "noncard_wait_s": noncard_wait,
        "wait_mem_s": wait_mem, "wait_card_s": wait_card, "wait_order_s": wait_order,
        "max_wait_s": max_wait, "max_short_wait_s": max_short_wait,
        "max_peak_ram_gb": round(max_peak_ram, 2), "ram_limit_gb": round(ram_limit, 2),
        "max_peak_vram_gb": round(max_peak_vram, 2), "vram_free_gb": round(vram_free, 2),
        "ram_overshoots": ram_overshoots, "vram_overshoots": vram_overshoots,
    }


class Counting(unittest.TestCase):
    def test_work_key_groups_same_work_across_worktrees_slices_hashes_and_args(self):
        a = ("sh -c cargo-nextest nextest run -E 'package(telperion-render)' --partition slice:2/12 "
             "--user-config-file /home/daniel/.mergefoundry/delegation/worktrees/aaaa-1111/.config/nextest.toml")
        a2 = ("sh -c cargo-nextest nextest run -E 'package(telperion-render)' --partition slice:2/12 "
              "--user-config-file /home/daniel/.mergefoundry/delegation/worktrees/bbbb-2222/.config/nextest.toml")
        b = ("sh -c cargo-nextest nextest run -E 'package(telperion-render)' --partition slice:9/12 "
             "--user-config-file /home/daniel/.mergefoundry/delegation/worktrees/bbbb-2222/.config/nextest.toml")
        self.assertEqual(heavy.work_key(a), heavy.work_key(b))
        self.assertEqual(heavy.work_key(a, keep_slice=True), heavy.work_key(a2, keep_slice=True))
        self.assertNotEqual(heavy.work_key(a, keep_slice=True), heavy.work_key(b, keep_slice=True))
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
        self.assertEqual(heavy.estimate(history, asks), (3.0, 1.5))
        unknown = {**asks, "command": "brand-new"}
        self.assertEqual(heavy.estimate(history, unknown), (8.0, 4.0))
        small_ask = {**asks, "mem": 2, "vram": 1}
        self.assertEqual(heavy.estimate(history, small_ask), (2.0, 1.0))

    def test_gate_part_uses_own_slice_vram_history_and_keeps_ram_pooled(self):
        history = {}
        cmd = lambda n: f"sh -c cargo-nextest nextest run -E 'package(telperion-render)' --partition slice:{n}/12"
        heavy.add_history(history, [
            {"command": cmd(4), "worktree": "/w/one", "peak_gb": 0.6, "peak_gpu_gb": 0.96, "ran": 40, "exit": 0},
            {"command": cmd(5), "worktree": "/w/two", "peak_gb": 2.4, "peak_gpu_gb": 2.0, "ran": 120, "exit": 0},
        ])
        part = lambda n: {**job(n, 0, 4, share=True, vram=3), "command": cmd(n), "worktree": "/w/three"}
        self.assertEqual(heavy.estimate(history, part(4)), (3.0, 1.2))
        self.assertEqual(heavy.estimate(history, part(5)), (3.0, 2.5))
        self.assertEqual(heavy.estimate(history, part(7)), (3.0, 2.5))
        other = {**job(1, 0, 4, share=True, vram=3), "command": "cargo test --partition slice:1/6", "worktree": "/w/three"}
        self.assertEqual(heavy.estimate(history, other), (4.0, 3.0))

    def test_running_job_lowers_count_only_after_settle_and_steady_and_snaps_back_on_growth(self):
        desk = FakeDesk(free=12)
        running = {**job(1, 0, 8, share=True, vram=4), "started": 100, "need_mem": 8.0, "need_vram": 4.0,
                   "peak_gb": 2.0, "peak_at": 110, "gpu_peak_gb": 1.0, "gpu_peak_at": 102}
        scopes = {"u1": {"max": 8 * GB, "now": 2 * GB, "peak": 2 * GB}}
        card = {**QUIET, "scopes": {"u1": 1024}}
        self.assertAlmostEqual(heavy.unclaimed(card, [running], 114)["free"], 9000 - 3072, places=0)
        self.assertAlmostEqual(heavy.unclaimed(card, [running], 115)["free"], 9000 - 0.35 * 1024, places=0)
        gpu_rising = {**running, "gpu_peak_at": 110}
        self.assertAlmostEqual(heavy.unclaimed(card, [gpu_rising], 119)["free"], 9000 - 3072, places=0)
        self.assertAlmostEqual(heavy.unclaimed(card, [gpu_rising], 120)["free"], 9000 - 0.35 * 1024, places=0)
        gpu_spiked = {**QUIET, "scopes": {"u1": 1200}}
        self.assertAlmostEqual(heavy.unclaimed(gpu_spiked, [running], 120)["free"], 9000 - (4096 - 1200), places=0)
        self.assertAlmostEqual(heavy.room(desk, scopes, [running], 159), 4.0, places=2)
        self.assertAlmostEqual(heavy.room(desk, scopes, [running], 160), 10.0 - 0.7, places=2)
        rising = {**running, "peak_at": 140}
        self.assertAlmostEqual(heavy.room(desk, scopes, [rising], 160), 4.0, places=2)
        spiked = {"u1": {"max": 8 * GB, "now": 2 * GB, "peak": int(2.2 * GB)}}
        self.assertAlmostEqual(heavy.room(desk, spiked, [running], 160), 4.0, places=2)
        over = {**running, "need_mem": 3.0}
        desk_low = FakeDesk(free=9)
        over_scopes = {"u1": {"max": 8 * GB, "now": 5 * GB, "peak": 5 * GB}}
        self.assertAlmostEqual(heavy.room(desk_low, over_scopes, [over], 160), 7.0, places=2)
        no_gpu = {**running, "gpu_peak_gb": 0.0, "gpu_peak_at": 110}
        self.assertAlmostEqual(heavy.unclaimed({**QUIET, "scopes": {}}, [no_gpu], 200)["free"],
                               9000 - 4096, places=0)

    def test_unticketed_scopes_and_tickets_without_estimates_count_full_cap(self):
        desk = FakeDesk(free=12)
        scopes = {"old.scope": {"max": 8 * GB, "now": 1 * GB}}
        self.assertAlmostEqual(heavy.room(desk, scopes, [], 200), 3.0, places=2)
        old_ticket = {**job(1, 0, 8, share=True, vram=3), "unit": "old.scope", "started": 0}
        self.assertAlmostEqual(heavy.room(desk, scopes, [old_ticket], 200), 3.0, places=2)
        self.assertAlmostEqual(heavy.unclaimed({**QUIET, "scopes": {}}, [old_ticket], 200)["free"],
                               9000 - 3072, places=0)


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
                desk.clock += heavy.STEADY + 1
                self.assertLess(heavy.counted_mem(run.job, scope, desk.clock), 1.0)
                self.assertLess(heavy.counted_vram(run.job, gpu_mib, desk.clock), 1.0)

    def test_run_records_share_and_initial_lock_wait_and_reconciles_rounding(self):
        for each in heavy.SIGNALS:
            self.addCleanup(signal.signal, each, signal.getsignal(each))
        desk = FakeDesk(free=20)
        _, opts, cmd = heavy.parse(["8", "--share", "--gpu", "3", "--", "echo", "hi"], self.files)
        run = heavy.Run(desk, self.files, opts, cmd)
        def slow_look():
            desk.clock += 0.9
            return None, None, True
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

    def test_nested_job_inherits_parent_turn_without_skewing_logged_wait(self):
        self.assertEqual(heavy.inherited_since(1000, {"TELPERION_HEAVY_SINCE": "500"}), 500.0)
        self.assertIsNone(heavy.inherited_since(1000, {"TELPERION_HEAVY_SINCE": "1500"}))
        self.assertIsNone(heavy.inherited_since(1000, {"TELPERION_HEAVY_SINCE": "bogus"}))
        self.assertIsNone(heavy.inherited_since(1000, {"TELPERION_HEAVY_SINCE": "nan"}))
        earlier = {**job(1, 200, 2, share=True, vram=2), "worktree": "/w/a"}
        gate_part = {**job(2, 500, 2, share=True, vram=2), "worktree": "/w/b", "origin": 100}
        self.assertEqual([j["pid"] for j in heavy.in_order([earlier, gate_part])], [2, 1])
        for each in heavy.SIGNALS:
            self.addCleanup(signal.signal, each, signal.getsignal(each))
        desk = FakeDesk(free=20)
        desk.clock = 500
        _, opts, cmd = heavy.parse(["2", "--", "echo", "hi"], self.files)
        with mock.patch.dict(os.environ, {"TELPERION_HEAVY_SINCE": "100"}):
            run = heavy.Run(desk, self.files, opts, cmd)
        self.assertEqual(run.job["origin"], 100.0)
        self.assertEqual(run.job["since"], 500)
        run.job["started"] = 505
        run.record_wait("order", 5)
        run.child = object()
        desk.clock = 520
        run.close(0)
        self.assertEqual(heavy.log_lines(self.files)[0][-1]["waited"], 5)

    def test_replay_accounts_for_paused_seconds_when_reconstructing_arrival(self):
        # Job 1 ended at 120 with ran=100, paused=20, waited=0 -> arrived at 0 (not 20).
        # Job 2 arrived at 10 (ended at 130, ran=10, waited=110) needing 6 GB VRAM -> must wait 90 s behind Job 1.
        rows = [
            {"ended": 120, "worktree": "/w/a", "command": "a", "waited": 0, "ran": 100, "paused": 20,
             "asked_gb": 2, "peak_gb": 1.0, "card": True, "share": True, "asked_gpu_gb": 6,
             "peak_gpu_gb": 6.0, "exit": 0, "limit": False},
            {"ended": 130, "worktree": "/w/b", "command": "b", "waited": 110, "ran": 10, "paused": 0,
             "asked_gb": 2, "peak_gb": 1.0, "card": True, "share": True, "asked_gpu_gb": 6,
             "peak_gpu_gb": 6.0, "exit": 0, "limit": False},
        ]
        res = replay(rows, module=heavy, avail_gb=26.0)
        self.assertEqual(res["total_wait_s"], 90)

    def test_replay_rejects_unadmitted_jobs_and_does_not_clip_peaks(self):
        impossible = [{"ended": 1000, "worktree": "/w/a", "command": "big", "waited": 0, "ran": 60,
                       "asked_gb": 25, "peak_gb": 10.0, "card": False, "asked_gpu_gb": 0,
                       "peak_gpu_gb": None, "exit": 0, "limit": False}]
        with self.assertRaises(ValueError):
            replay(impossible, module=heavy, avail_gb=26.0)
        over = [{"ended": 1060, "worktree": "/w/a", "command": f"j{i}", "waited": 0, "ran": 60,
                 "asked_gb": 7, "peak_gb": 8.01, "card": False, "asked_gpu_gb": 0,
                 "peak_gpu_gb": None, "exit": 0, "limit": False} for i in range(3)]
        res = replay(over, module=heavy, avail_gb=26.0)
        self.assertGreater(res["ram_overshoots"], 0)
        self.assertAlmostEqual(res["max_peak_ram_gb"], 24.03, places=2)

    def test_replay_does_not_inherit_gate_origin_for_cpu_nextest(self):
        t0 = 1_000_000
        rows = [
            {"ended": t0 + 1000, "worktree": "/w/g", "command": "python3 scripts/gate.py --device",
             "waited": 0, "ran": 1000, "asked_gb": 1, "peak_gb": 0.1, "card": False, "share": False,
             "asked_gpu_gb": 0, "peak_gpu_gb": None, "exit": 0, "limit": False},
            {"ended": t0 + 700, "worktree": "/w/b", "command": "big_cpu",
             "waited": 0, "ran": 600, "asked_gb": 22, "peak_gb": 22.0, "card": False, "share": False,
             "asked_gpu_gb": 0, "peak_gpu_gb": None, "exit": 0, "limit": False},
            {"ended": t0 + 900, "worktree": "/w/o", "command": "other_cpu",
             "waited": 500, "ran": 200, "asked_gb": 12, "peak_gb": 12.0, "card": False, "share": False,
             "asked_gpu_gb": 0, "peak_gpu_gb": None, "exit": 0, "limit": False},
            {"ended": t0 + 950, "worktree": "/w/g", "command": "cargo-nextest nextest run -p telperion-core",
             "waited": 500, "ran": 150, "asked_gb": 12, "peak_gb": 12.0, "card": False, "share": False,
             "asked_gpu_gb": 0, "peak_gpu_gb": None, "exit": 0, "limit": False},
        ]
        res = replay(rows, module=heavy, avail_gb=26.0)
        self.assertEqual(res["total_wait_s"], 1100.0)

    def test_replay_reduces_waiting_and_never_exceeds_safe_memory(self):
        t0 = 1_000_000
        pre = [
            {"ended": t0 - 100, "worktree": "/w/base", "command": "cargo test --partition slice:1/12",
             "waited": 0, "ran": 60, "asked_gb": 6, "peak_gb": 1.5, "card": True,
             "asked_gpu_gb": 3, "peak_gpu_gb": 0.8, "exit": 0, "limit": False},
        ]
        rows = [
            {"ended": t0 + i * 10 + 90, "worktree": f"/w/wt{i % 3}",
             "command": f"cargo test --partition slice:{i + 1}/12",
             "waited": 0, "ran": 90, "asked_gb": 6, "peak_gb": 1.5, "card": True,
             "asked_gpu_gb": 3, "peak_gpu_gb": 0.8, "exit": 0, "limit": False}
            for i in range(12)
        ] + [
            {"ended": t0 + i * 15 + 240, "worktree": f"/w/s{i}", "command": f"bash /tmp/oneoff_{i}.sh",
             "waited": 0, "ran": 240, "asked_gb": 8, "peak_gb": 1.5, "card": False,
             "asked_gpu_gb": 0, "peak_gpu_gb": None, "exit": 0, "limit": False}
            for i in range(3)
        ]

        class OldRules:
            GB, MINUTE, RESERVE = heavy.GB, heavy.MINUTE, heavy.RESERVE
            room = staticmethod(lambda desk, scopes: heavy.room(desk, scopes))
            unclaimed = staticmethod(lambda card, running: heavy.unclaimed(card, running))
            in_order = staticmethod(heavy.in_order)
            refusal = staticmethod(heavy.refusal)

        before = replay(rows, module=OldRules, avail_gb=18.0, foreign_mib=1800)
        for prof in ("const", "ramp", "late60"):
            after = replay(rows, module=heavy, pre_rows=pre, avail_gb=18.0, foreign_mib=1800, profile=prof)
            self.assertLess(after["total_wait_s"], before["total_wait_s"] * 0.5, (prof, before, after))
            self.assertEqual((after["ram_overshoots"], after["vram_overshoots"]), (0, 0), (prof, after))

    def test_faster_gpu_settle_admits_waiting_shared_job_before_first_ends(self):
        t0 = 1_000_000
        rows = [
            {"ended": t0 + 50, "worktree": f"/w/j{i}", "command": f"brand_new_share_{i}",
             "waited": 0, "ran": 50, "asked_gb": 4, "peak_gb": 1.0, "card": True, "share": True,
             "asked_gpu_gb": 4, "peak_gpu_gb": 1.0, "card_use": 20, "exit": 0, "limit": False}
            for i in range(2)
        ]
        with mock.patch.multiple(heavy, GPU_SETTLE=heavy.SETTLE, GPU_STEADY=heavy.STEADY):
            before = replay(rows, module=heavy, avail_gb=26.0, foreign_mib=1800, profile="const")
        after = replay(rows, module=heavy, avail_gb=26.0, foreign_mib=1800, profile="const")
        self.assertEqual(before["card_wait_s"], 50.0)
        self.assertEqual(after["card_wait_s"], 15.0)
        self.assertEqual((after["ram_overshoots"], after["vram_overshoots"]), (0, 0))

    def test_paused_time_is_excluded_from_settle_and_steady(self):
        desk = FakeDesk(free=20)
        desk.clock = 100
        _, opts, cmd = heavy.parse(["4", "--share", "--gpu", "4", "--", "echo", "hi"], self.files)
        run = heavy.Run(desk, self.files, opts, cmd)
        run.job.update(state="running", started=100, need_mem=4.0, need_vram=4.0)
        group = self.at / "cg"
        group.mkdir()
        run.scope = {"group": group, "max": 4 * GB, "now": 1 * GB}
        key = heavy.job_key(run.job)
        unit = run.job["unit"]
        desk.clock = 102
        (group / "memory.peak").write_text(str(1 * GB))
        run.read_peak()
        desk.card_now = {**QUIET, "scopes": {unit: 1024}}
        run.sample_peaks()
        self.assertEqual((run.job["peak_paused"], run.job["gpu_peak_paused"]), (0.0, 0.0))
        heavy.save_as(self.files.quiet_state, json.dumps({
            "token": "q1", "since": 104, "deadline": 124, "units": [unit], "keys": {unit: key},
        }))
        self.assertAlmostEqual(
            heavy.unclaimed(desk.card_now, [run.job], 118, files=self.files)["free"], 9000 - 3072, places=0)
        heavy.save_as(self.files.pauses, json.dumps({key: {"total": 15.0, "token": "q1", "at": 119}}))
        self.files.quiet_state.unlink()
        self.assertAlmostEqual(
            heavy.unclaimed(desk.card_now, [run.job], 129, files=self.files)["free"], 9000 - 3072, places=0)
        self.assertAlmostEqual(
            heavy.unclaimed(desk.card_now, [run.job], 130, files=self.files)["free"], 9000 - 0.35 * 1024, places=0)
        # Second spike after 15 s paused: flat RAM and VRAM during second pause must not count as steady.
        desk.clock = 132
        (group / "memory.peak").write_text(str(int(1.5 * GB)))
        run.read_peak()
        desk.card_now = {**QUIET, "scopes": {unit: 1536}}
        run.sample_peaks()
        self.assertEqual((run.job["peak_paused"], run.job["gpu_peak_paused"]), (15.0, 15.0))
        heavy.save_as(self.files.quiet_state, json.dumps({
            "token": "q2", "since": 134, "deadline": 149, "units": [unit], "keys": {unit: key},
        }))
        self.assertAlmostEqual(
            heavy.unclaimed(desk.card_now, [run.job], 148, files=self.files)["free"], 9000 - (4096 - 1536), places=0)
        heavy.save_as(self.files.pauses, json.dumps({key: {"total": 30.0, "token": "q2", "at": 149}}))
        self.files.quiet_state.unlink()
        self.assertAlmostEqual(
            heavy.unclaimed(desk.card_now, [run.job], 156, files=self.files)["free"], 9000 - (4096 - 1536), places=0)
        self.assertAlmostEqual(
            heavy.unclaimed(desk.card_now, [run.job], 157, files=self.files)["free"],
            9000 - (1.5 * heavy.RUN_MARGIN * 1024 - 1536), places=0)
        # RAM settle excludes the 30 s paused: at t=189 active elapsed is 59 s (< SETTLE=60); at t=190 it settles.
        scope = {"max": 4 * GB, "now": int(1.5 * GB), "peak": int(1.5 * GB)}
        self.assertAlmostEqual(heavy.counted_mem(run.job, scope, 189, paused=30.0), 4.0, places=2)
        self.assertAlmostEqual(heavy.counted_mem(run.job, scope, 190, paused=30.0), 1.5 * heavy.RUN_MARGIN, places=2)
        # RAM steady also excludes paused time after a peak: spike at t=192, then 15 s pause -> 45 s total paused.
        desk.clock = 192
        (group / "memory.peak").write_text(str(int(1.8 * GB)))
        run.read_peak()
        run.sample_peaks()
        scope2 = {"max": 4 * GB, "now": int(1.8 * GB), "peak": int(1.8 * GB)}
        # At t=236: 44 s wall - 15 s paused since peak = 29 s active (< STEADY=30); at t=237: 30 s -> lowers.
        self.assertAlmostEqual(heavy.counted_mem(run.job, scope2, 236, paused=45.0), 4.0, places=2)
        self.assertAlmostEqual(heavy.counted_mem(run.job, scope2, 237, paused=45.0), 1.8 * heavy.RUN_MARGIN, places=2)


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
    """Unit tests for quiet-window rules using a fake Desk."""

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

    def running_ticket(self, card=True, pause_budget=300, minutes=10):
        proc = subprocess.Popen(["sleep", "60"])
        self.children.append(proc)
        unit = f"telperion-heavy-{proc.pid}.scope"
        t = {
            **job(proc.pid, self.desk.clock - 5, 4, share=card, vram=2 if card else 0),
            "born": heavy.born(proc.pid), "state": "running", "started": self.desk.clock - 5,
            "unit": unit, "worktree": "/w/a", "command": "x",
            "minutes": minutes if card else None,
        }
        if pause_budget is not None:
            t["pause_budget"] = pause_budget
        heavy.save(self.files, t)
        self.desk.running[unit] = {"max": 4 * GB, "now": 1 * GB, "peak": 1 * GB}
        return t

    def run_quiet(self, owner_unit, seconds, *, close_after=0.05, on_ready=None):
        r_fd, w_fd = os.pipe()
        out, err = io.StringIO(), io.StringIO()
        ready_ev, stop_ev = threading.Event(), threading.Event()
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
        cpu = self.running_ticket(card=False)
        with mock.patch.object(heavy, "own_scope", return_value=cpu["unit"]), \
                contextlib.redirect_stderr(io.StringIO()) as err:
            self.assertEqual(heavy.quiet(self.desk, self.files, 5), 2)
            self.assertIn("--card or --share", err.getvalue())

    def test_quiet_freezes_only_other_ticketed_scopes_and_holds_queue_lock(self):
        owner = self.running_ticket(card=True)
        peer = self.running_ticket(card=True)
        cpu = self.running_ticket(card=False)
        row_wait = self.running_ticket(card=False)
        (self.files.runtime / f"{row_wait['unit']}.row-waiting").touch()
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
        self.assertEqual(self.desk.frozen, set())
        self.assertFalse(self.files.quiet_state.exists())
        self.assertEqual(len(self.desk.guards_started), 1)
        self.assertEqual(self.desk.guards_stopped, [self.desk.guards_started[0][0]])
        self.assertAlmostEqual(heavy.paused_seconds(self.files, heavy.job_key(peer), self.desk.clock), 3.0, places=2)
        self.assertAlmostEqual(heavy.paused_seconds(self.files, heavy.job_key(cpu), self.desk.clock), 3.0, places=2)
        self.assertEqual(heavy.paused_seconds(self.files, heavy.job_key(owner), self.desk.clock), 0.0)

    def test_quiet_serializes_concurrent_callers(self):
        self.running_ticket(card=True)
        b = self.running_ticket(card=True)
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

    def test_quiet_respects_pause_budget(self):
        owner = self.running_ticket(card=True)
        capped = self.running_ticket(card=True, pause_budget=10)
        heavy.save_as(self.files.pauses, json.dumps(
            {heavy.job_key(capped): {"total": 8.0, "token": "prev", "at": self.desk.clock - 10}}))
        released = threading.Event()

        def finish_blocker():
            time.sleep(0.25)
            self.assertEqual(self.desk.freeze_calls, [])
            self.desk.running.pop(capped["unit"], None)
            (self.files.jobs / f"{capped['pid']}.json").unlink(missing_ok=True)
            released.set()

        t = threading.Thread(target=finish_blocker, daemon=True)
        t.start()
        code, out, _ = self.run_quiet(owner["unit"], 5, close_after=0.05)
        t.join(timeout=2.0)
        self.assertTrue(released.is_set())
        self.assertEqual((code, out, self.desk.freeze_calls), (0, "quiet\n", []))

    def test_quiet_exits_124_when_cut_short_by_limit(self):
        owner = self.running_ticket(card=True)
        self.running_ticket(card=True)
        code, out, err = self.run_quiet(owner["unit"], 1, close_after=0.5,
                                        on_ready=lambda: setattr(self.desk, "clock", self.desk.clock + 2.0))
        self.assertEqual((code, out), (heavy.LIMIT_EXIT, "quiet\n"))
        self.assertIn("1 s limit", err)
        self.assertEqual(self.desk.frozen, set())

    def test_quiet_exits_75_when_disturbed_by_outside_gpu_job(self):
        owner = self.running_ticket(card=True)
        peer = self.running_ticket(card=True)
        live_pid = os.getpid()

        self.desk.apps = {"total": 10240, "foreign": 6000, "pids": {}}
        code, out, err = self.run_quiet(owner["unit"], 5, close_after=0.05)
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, ""))
        self.assertIn("half the card", err)

        self.desk.apps = {"total": 10240, "foreign": 500,
                          "pids": {live_pid: ("user.slice", b"target/ci/examples/frames telperion", 400)}}
        code, out, err = self.run_quiet(owner["unit"], 5, close_after=0.05)
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, ""))
        self.assertIn("unqueued telperion", err)

        self.desk.apps = {"total": 10240, "foreign": 500,
                          "pids": {live_pid: ("app.slice", b"Hyprland", 200)}}
        self.desk.busy = {live_pid: 5}
        code, out, _ = self.run_quiet(
            owner["unit"], 5, close_after=0.1,
            on_ready=lambda: self.desk.apps["pids"].__setitem__(
                os.getppid(), (owner["unit"], b"frames", 300)))
        self.assertEqual((code, out), (0, "quiet\n"))

        self.desk.apps = {"total": 10240, "foreign": 500, "pids": {}}
        self.desk.busy = {}
        code, out, err = self.run_quiet(
            owner["unit"], 5, close_after=0.3,
            on_ready=lambda: self.desk.apps["pids"].__setitem__(live_pid, ("app.slice", b"blender", 500)))
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, "quiet\n"))
        self.assertIn("started on the card", err)

        self.desk.apps = {"total": 10240, "foreign": 500,
                          "pids": {live_pid: ("app.slice", b"chrome", 300)}}
        self.desk.busy = {live_pid: 2}
        code, out, err = self.run_quiet(
            owner["unit"], 5, close_after=0.3,
            on_ready=lambda: self.desk.busy.__setitem__(live_pid, heavy.FOREIGN_SM))
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, "quiet\n"))
        self.assertIn("active at", err)

        self.desk.apps = {"total": 10240, "foreign": 500, "pids": {}}
        self.desk.busy = None
        code, out, err = self.run_quiet(owner["unit"], 5, close_after=0.05)
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, ""))
        self.assertIn("pmon", err)

        self.desk.apps = {"total": 10240, "foreign": 500, "pids": {}}
        self.desk.busy = {}
        code, out, err = self.run_quiet(
            owner["unit"], 5, close_after=0.3,
            on_ready=lambda: self.desk.frozen.discard(peer["unit"]))
        self.assertEqual((code, out), (heavy.DISTURBED_EXIT, "quiet\n"))
        self.assertIn("did not stay frozen", err)

    def test_failed_freeze_aborts_and_thaws_already_frozen_and_failed_thaw_keeps_guard(self):
        owner = self.running_ticket(card=True)
        peer1 = self.running_ticket(card=True)
        peer2 = self.running_ticket(card=True)
        self.desk.fail_freeze.add(peer2["unit"])
        code, out, err = self.run_quiet(owner["unit"], 5, close_after=0.05)
        self.assertEqual((code, out), (1, ""))
        self.assertIn("could not freeze", err)
        self.assertEqual(self.desk.frozen, set())
        self.assertFalse(self.files.quiet_state.exists())

        self.desk.fail_freeze.clear()
        self.desk.fail_thaw.add(peer1["unit"])
        code, out, err = self.run_quiet(owner["unit"], 5, close_after=0.05)
        self.assertEqual((code, out), (1, "quiet\n"))
        self.assertIn("could not thaw", err)
        self.assertTrue(self.files.quiet_state.exists())
        self.desk.fail_thaw.clear()
        tok = heavy.read_json(self.files.quiet_state)["token"]
        self.assertTrue(heavy.finish_quiet(self.desk, self.files, tok))
        self.assertFalse(self.files.quiet_state.exists())

    def test_deadline_checked_before_readiness_and_before_accepting_eof(self):
        owner = self.running_ticket(card=True)
        self.running_ticket(card=True)
        orig_apps = self.desk.card_apps
        def slow_apps():
            self.desk.clock += 5.0
            return orig_apps()
        self.desk.card_apps = slow_apps
        code, out, err = self.run_quiet(owner["unit"], 2, close_after=0.05)
        self.desk.card_apps = orig_apps
        self.assertEqual((code, out), (heavy.LIMIT_EXIT, ""))
        self.assertIn("before readiness", err)

        code, out, err = self.run_quiet(
            owner["unit"], 2, close_after=0.0,
            on_ready=lambda: setattr(self.desk, "clock", self.desk.clock + 5.0))
        self.assertEqual((code, out), (heavy.LIMIT_EXIT, "quiet\n"))
        self.assertIn("2 s limit", err)

    def test_paused_seconds_no_gap_no_double_count_pid_reuse_and_run_close(self):
        u = "telperion-heavy-42.scope"
        key1, key2 = "42 100.0", "42 200.0"
        heavy.save_as(self.files.quiet_state, json.dumps({
            "token": "tok1", "pid": os.getpid(), "born": heavy.born(os.getpid()),
            "owner": "owner.scope", "units": [u], "keys": {u: key1},
            "since": 1000.0, "deadline": 1020.0, "guard": None,
        }))
        self.assertAlmostEqual(heavy.paused_seconds(self.files, key1, 1007.0), 7.0)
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
        self.assertAlmostEqual(heavy.paused_seconds(self.files, key1, 1009.0), 7.0)
        self.assertEqual(heavy.paused_seconds(self.files, key2, 1009.0), 0.0)
        _, opts, cmd = heavy.parse(["4", "--share", "--", "echo", "hi"], self.files)
        run = heavy.Run(self.desk, self.files, opts, cmd)
        run.job.update(pid=42, born=100.0, unit=u, state="running", started=self.desk.clock - 20)
        run.child = object()
        run.close(0)
        logged = heavy.log_lines(self.files)[0][-1]
        self.assertEqual((logged["ran"], logged["paused"]), (13, 7))
        # Legacy --card now shares and receives the normal shared pause budget.
        _, card_opts, _ = heavy.parse(["4", "--card", "--", "echo", "hi"], self.files)
        self.assertGreater(heavy.Run(self.desk, self.files, card_opts, cmd).job["pause_budget"], 0)

    def test_reap_stale_quiet_and_thaw_guard_recover_and_ignore_old_tokens(self):
        peer = self.running_ticket(card=True)
        other = self.running_ticket(card=True)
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
        self.desk.frozen.add(peer["unit"])
        heavy.save_as(self.files.quiet_state, json.dumps({
            "token": "new-tok", "pid": os.getpid(), "born": heavy.born(os.getpid()),
            "owner": "owner.scope", "units": [peer["unit"]],
            "keys": {peer["unit"]: heavy.job_key(peer)},
            "since": self.desk.clock, "deadline": self.desk.clock + 10.0, "guard": None,
        }))
        self.assertEqual(heavy._thaw(self.desk, self.files, dead.pid, 0.1, "dead-tok", self.desk.clock), 0)
        self.assertIn(peer["unit"], self.desk.frozen)

    def test_status_reports_paused_job_owner_active_time_and_zero_sibling_quiet(self):
        owner = self.running_ticket(card=True)
        paused = self.running_ticket(card=True)
        owner["started"] = self.desk.clock - 180
        paused["started"] = self.desk.clock - 300
        heavy.save(self.files, owner)
        heavy.save(self.files, paused)
        heavy.save_as(self.files.pauses, json.dumps({
            heavy.job_key(paused): {"total": 110.0, "token": "prev", "at": self.desk.clock - 30},
        }))
        heavy.save_as(self.files.quiet_state, json.dumps({
            "token": "now", "pid": owner["pid"], "born": owner["born"],
            "owner": owner["unit"], "units": [paused["unit"]],
            "keys": {paused["unit"]: heavy.job_key(paused)},
            "since": self.desk.clock - 10.0, "deadline": self.desk.clock + 10.0, "guard": None,
        }))
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            heavy.main(["status"], self.desk, self.files)
        text = out.getvalue()
        self.assertIn(f"Card: shared by 2 (quiet for job {owner['pid']})", text)
        self.assertIn(f"{paused['pid']}: 4 GB + card, 2 GB of it, 3 min of 10, paused by job {owner['pid']}", text)

    def test_start_guard_resolves_relative_state_path(self):
        captured = {}
        def fake_run(argv, **_kw):
            captured["argv"] = argv
            return mock.Mock(returncode=0)
        with mock.patch.dict(os.environ, {"TELPERION_HEAVY_STATE": "rel-state"}), \
                mock.patch.object(heavy.subprocess, "run", side_effect=fake_run):
            unit = heavy.Desk().start_guard(self.files, 123, 1.0, "tok", 999.0)
        self.assertEqual(unit, "telperion-quiet-guard-123.service")
        self.assertIn(f"--setenv=TELPERION_HEAVY_STATE={Path('rel-state').resolve()}", captured["argv"])


class QuietRealScope(OwnState):
    """End-to-end quiet tests on real systemd scopes and real freeze/thaw."""

    def setUp(self):
        super().setUp()
        try:
            subprocess.run(["systemd-run", "--user", "--scope", "--quiet", "true"], check=True,
                           stderr=subprocess.DEVNULL, timeout=10)
        except (OSError, subprocess.SubprocessError):
            self.skipTest("no systemd user manager")
        (self.at / "bin").mkdir()
        smi = self.at / "bin" / "nvidia-smi"
        smi.write_text(f"#!/bin/bash\nif [[ $1 == pmon ]]; then exit 0; fi\necho '{SMI.replace('APPS', '')}'\n")
        smi.chmod(0o755)
        self.env = {
            **os.environ, **self.env, "TELPERION_HEAVY_RESERVE": "-1000",
            "PATH": f"{self.at}/bin:{os.environ['PATH']}",
        }
        self.env.pop("TELPERION_CARD", None)
        self.env.pop("TELPERION_UNIT", None)
        self.procs, self.units = [], []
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
        ticks, stop = self.at / "ticks", self.at / "stop"
        sib_cmd = f"while [ ! -e {stop} ]; do echo x >> {ticks}; sleep 0.05; done"
        sib, sib_unit = self.spawn_job("1", "--share", "--", "bash", "-c", sib_cmd)
        self.assertTrue(eventually(lambda: ticks.exists() and len(ticks.read_text().splitlines()) >= 3))

        def assert_frozen_then_resumed(check_ticks=True):
            self.assertTrue(eventually(lambda: self.freezer_state(sib_unit) == "frozen", 8))
            if check_ticks:
                n0 = len(ticks.read_text().splitlines())
                time.sleep(0.25)
                self.assertEqual(len(ticks.read_text().splitlines()), n0)

        def assert_thawed_and_advancing():
            self.assertTrue(eventually(lambda: self.freezer_state(sib_unit) == "running", 8))
            n0 = len(ticks.read_text().splitlines())
            self.assertTrue(eventually(lambda: len(ticks.read_text().splitlines()) >= n0 + 3, 5))

        heavy_py = str(HERE / "telperion_heavy.py")

        mark1, go1 = self.at / "m1", self.at / "go1"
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

        mark2, hpid2 = self.at / "m2", self.at / "hpid2"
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

        mark3, qpid3 = self.at / "m3", self.at / "qpid3"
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

        p5, _ = self.spawn_job(
            "1", "--share", "--", sys.executable, "-c",
            f"import subprocess, sys\n"
            f"q = subprocess.Popen([sys.executable, {heavy_py!r}, 'quiet', '--seconds', '1'], "
            f"stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)\n"
            f"assert q.stdout.readline().strip() == 'quiet'\n"
            f"sys.exit(q.wait())\n")
        self.assertEqual(p5.wait(15), heavy.LIMIT_EXIT)
        assert_thawed_and_advancing()

        mark6, go6 = self.at / "m6", self.at / "go6"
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
        self.assertEqual(p6.wait(10), heavy.DISTURBED_EXIT)

    def test_real_scope_paused_time_excluded_from_limit_and_log(self):
        for each in heavy.SIGNALS:
            self.addCleanup(signal.signal, each, signal.getsignal(each))
        for name in ("MINUTE", "KILL_AFTER"):
            self.addCleanup(setattr, heavy, name, getattr(heavy, name))
        heavy.MINUTE = 4
        heavy.KILL_AFTER = 1

        desk = heavy.Desk()
        desk.memory = lambda: (62 * GB, 1000 * GB)
        desk.card = lambda: {**QUIET, "use": 40, "scopes": {}}

        heavy_py = str(HERE / "telperion_heavy.py")
        started_mark = self.at / "victim.started"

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
        self.assertGreaterEqual(wall, 6.0)
        lines = [l for l in heavy.log_lines(self.files)[0] if "victim.started" in l["command"]]
        self.assertEqual(len(lines), 1)
        row = lines[0]
        self.assertTrue(row["limit"])
        self.assertGreaterEqual(row["paused"], 2)
        self.assertLessEqual(row["ran"], 6)

    def test_card_without_share_runs_shared_and_prints_notice_once(self):
        m_card, m_share, done = self.at / "card", self.at / "share", self.at / "done"
        p_card, _ = self.spawn_job(
            "1", "--card", "--", "bash", "-c",
            f"touch {m_card}; while [ ! -e {done} ]; do sleep 0.05; done")
        self.assertTrue(eventually(m_card.exists, 10))
        p_share, _ = self.spawn_job("1", "--share", "--", "bash", "-c", f"touch {m_share}")
        self.assertTrue(eventually(m_share.exists, 10), "--card without --share runs shared alongside --share")
        done.touch()
        self.assertEqual((p_card.wait(10), p_share.wait(10)), (0, 0))
        stderr_card = p_card.stderr.read()
        self.assertIn("shares the card", stderr_card)
        self.assertIn("quiet", stderr_card)


def _replay_cli(argv):
    import argparse
    parser = argparse.ArgumentParser(description="Replay a telperion-heavy log.jsonl before and after.")
    parser.add_argument("--replay", required=True, help="path to log.jsonl")
    parser.add_argument("--hours", type=float, default=24.0, help="trailing hours to replay (0 = all)")
    parser.add_argument("--start", help="start unix timestamp or ISO local time (overrides --hours)")
    parser.add_argument("--until", help="end unix timestamp or ISO local time (default: last row)")
    parser.add_argument("--avail", type=float, default=26.0, help="desk available RAM GB before reserve")
    parser.add_argument("--foreign", type=int, default=1800, help="desktop VRAM MiB")
    parser.add_argument("--ranks", help="JSON file of timed ranks [{worktree, rank, start, end}] (for --before)")
    parser.add_argument("--holds", help="JSON file of external card holds [{start, end}] (for --before)")
    parser.add_argument("--before", help="path to older telperion_heavy.py for before comparison")
    parser.add_argument("--all-share", action="store_true",
                        help="convert legacy exclusive card rows to shared (with CARD_GPU default) for --before too")
    parser.add_argument("--profile", choices=("const", "ramp", "late60"), default="const")
    args = parser.parse_args(argv)
    rows = [json.loads(line) for line in Path(args.replay).read_text().splitlines() if line.strip()]
    until = _parse_time(int(args.until) if args.until and args.until.isdigit() else args.until) if args.until else rows[-1]["ended"]
    if args.start:
        start = _parse_time(int(args.start) if args.start.isdigit() else args.start)
        pre = [row for row in rows if row["ended"] < start]
        window = [row for row in rows if start <= row["ended"] <= until]
    elif args.hours > 0:
        start = until - args.hours * 3600
        pre = [row for row in rows if row["ended"] < start]
        window = [row for row in rows if start <= row["ended"] <= until]
    else:
        pre, window = [], [row for row in rows if row["ended"] <= until]
    ranks = json.loads(Path(args.ranks).read_text()) if args.ranks else ()
    holds = json.loads(Path(args.holds).read_text()) if args.holds else ()
    real_wait = sum(row["waited"] for row in window) / 60
    real_ran = sum(row["ran"] for row in window) / 60
    real_max = max((row["waited"] for row in window), default=0) / 60
    ratio = (real_wait / real_ran) if real_ran > 0 else 0.0
    print(f"Window: {len(window)} jobs (real logged wait: {real_wait:.1f} min, "
          f"ran {real_ran:.1f} min, wait/run {ratio:.2f}, max wait {real_max:.1f} min)")

    def fmt(label, res):
        print(f"{label:7} total={res['total_wait_s']/60:.1f} min ({res['wait_per_run']:.2f} min/min) "
              f"[card={res['card_wait_s']/60:.1f}m, noncard={res['noncard_wait_s']/60:.1f}m | "
              f"mem={res['wait_mem_s']/60:.1f}m, card={res['wait_card_s']/60:.1f}m, "
              f"order={res['wait_order_s']/60:.1f}m] "
              f"max={res['max_wait_s']/60:.1f}m max<3m={res['max_short_wait_s']/60:.1f}m "
              f"peaks=({res['max_peak_ram_gb']}/{res['ram_limit_gb']} GB, "
              f"{res['max_peak_vram_gb']}/{res['vram_free_gb']} GB) "
              f"over=({res['ram_overshoots']},{res['vram_overshoots']})")

    if args.before:
        old_spec = importlib.util.spec_from_file_location("telperion_heavy_old", args.before)
        old_mod = importlib.util.module_from_spec(old_spec)
        old_spec.loader.exec_module(old_mod)
        b_win, b_pre = window, pre
        if args.all_share:
            def to_share(rs):
                return [{**r, "share": True, "asked_gpu_gb": (r.get("asked_gpu_gb") or heavy.CARD_GPU)}
                        if r.get("card") and not r.get("share") else r for r in rs]
            b_win, b_pre = to_share(window), to_share(pre)
        before = replay(b_win, module=old_mod, pre_rows=b_pre, avail_gb=args.avail, foreign_mib=args.foreign,
                        profile=args.profile, ranks=ranks, holds=holds)
        fmt("Before:", before)
    after = replay(window, module=heavy, pre_rows=pre, avail_gb=args.avail, foreign_mib=args.foreign,
                   profile=args.profile, ranks=ranks, holds=holds)
    fmt("After:", after)
    return 0


if __name__ == "__main__":
    if "--replay" in sys.argv:
        sys.exit(_replay_cli(sys.argv[1:]))
    sys.exit(unittest.main())
