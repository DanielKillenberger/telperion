# Friction

## 27 Dec 2026

- **The Unreal harness cannot only compile.** `scripts/ue-visual-qa.sh` always starts the editor after its build, so checking that the plugin compiles needs a copy of the script with an `exit` in it. Cost: a few minutes per checkout. A `--compile-only` flag would remove it.
- **The harness has one stage folder for the whole machine.** Comparing the plugin with its base needs two, so the copy also had to change the folder and the lock. A `--stage=` flag would remove it.
- **Editing the C page alone ran no test.** `tests.yml` leaves out `docs/**`, and `docs/native-entry.md` is now compiled by a test. It is on the list since this change; the list is kept by hand, twice.
