# Friction

- **2026-12-30, the core's test build.** Every change to the grower rebuilds the core's unit tests in one crate: 3 to 5 minutes on the shared machine, for a test that then runs a second. Nine rebuilds took about 35 minutes. What would remove it: a grower test target of its own that links the library, so that one changed file does not rebuild 1,450 tests.
- **2026-12-30, seven of the ten red tests asked one named tree.** To tell chance from harm each needed a throwaway build that printed the same measure on master and here, about 40 minutes in all. What would remove it: those tests asking many trees through `over_seeds`, whose report already says it.
