"""Runs library tests of telperion-core on other trees than the ones they name.

    python3 scripts/shift-seeds.py                    the nine tests found so far
    python3 scripts/shift-seeds.py --sets 20 NAME...  any library tests, by full name

Each set adds the same number to the seed of every tree a test grows (1000 for
the first set, 2000 for the second), so no seed is picked. Set 0 is the seeds as
written and must agree with a plain run. The bars of the tests are untouched.
Not for master: it needs the two lines in `GrowthSession::begin` of this branch, which
only a test build has. A test that compares against a stored number of one named
tree fails here for that reason alone.
"""
import argparse
import concurrent.futures
import json
import os
import pathlib
import re
import subprocess

ROOT = pathlib.Path(__file__).resolve().parent.parent
NINE = """
mesh::cut::saved_tests::leaves_on_a_limb_s_own_wood_stay_where_the_saw_left_them
mesh::cut::saved_tests::a_sawn_dead_limb_shows_its_own_rings_and_shows_them_again
mesh::cut::width_tests::a_cut_limb_ends_as_wide_as_it_was_drawn
pipeline::grow::thorn::tests::a_limb_ends_in_a_point_at_every_thickness
pipeline::grow::cut_tests::a_topped_spruce_is_led_by_a_side_branch
pipeline::grow::cut_twig_tests::a_cut_leaves_nothing_drawn_inside_it
pipeline::surface::curve::saw::tests::stump::a_stump_grows_on_from_below_its_face
pipeline::grow::across_seed_diversity_tests::a_walk_between_two_species_changes_the_crown_by_degree
pipeline::grow::umbellate_tests::a_swollen_baobab_trunk_seldom_folds
""".split()


def built() -> str:
    """The library's test binary, built if it is not."""
    command = "cargo test --profile ci -p telperion-core --lib --no-run -j 4 --message-format json"
    out = subprocess.run(command.split(), cwd=ROOT, stdout=subprocess.PIPE, text=True, check=True).stdout
    found = [json.loads(line).get("executable") for line in out.splitlines() if line.startswith("{")]
    return [f for f in found if f][-1]


def ask(binary: str, name: str, shift: int) -> tuple[bool, str]:
    env = dict(os.environ, SEED_SHIFT=str(shift), RAYON_NUM_THREADS="1", RUST_BACKTRACE="0")
    run = subprocess.run([binary, "--exact", name, "--nocapture"], env=env, cwd=ROOT / "crates/telperion-core",
                         capture_output=True, text=True)
    text = run.stdout + run.stderr
    if "running 1 test" not in text:
        raise SystemExit(f"no such test: {name}")
    said = re.search(r"panicked at [^\n]*\n(.*?)(?:\nnote:|\ntest |\Z)", text, re.S)
    return run.returncode == 0, " ".join(said.group(1).split())[:200] if said else ""


def main() -> None:
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("names", nargs="*", default=NINE)
    a.add_argument("--sets", type=int, default=9, help="shifted sets, beside the seeds as written")
    a.add_argument("--jobs", type=int, default=4)
    a = a.parse_args()
    binary = built()
    with concurrent.futures.ThreadPoolExecutor(a.jobs) as pool:
        for n in a.names:
            got = list(pool.map(lambda s: ask(binary, n, 1000 * s), range(a.sets + 1)))
            missed = [s for s in range(1, a.sets + 1) if not got[s][0]]
            written = "holds" if got[0][0] else "FAILS"
            print(f"\n{n.rsplit('::', 1)[1]}\n  as written {written}, fails {len(missed)} of {a.sets} shifted sets", flush=True)
            for s in [0] * (not got[0][0]) + missed:
                print(f"  +{1000 * s}: {got[s][1]}", flush=True)


if __name__ == "__main__":
    main()
