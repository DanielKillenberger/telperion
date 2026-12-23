# Friction

All 23 December 2026.

- **A short hold waited longer than it ran.** Single holds of one to seven minutes waited 10 to 18 minutes for the card. The new queue (#334) shares memory and card together and shows who waits.
- **A frozen process cannot be read from outside.** `gdb -p` is refused (`ptrace_scope` is 1), which cost one hold. Running the program as gdb's child works.
- **A frozen test held the card with nothing said.** Two programs froze for 10 and 15 minutes before a person looked. `concurrent_request` now ends itself with a sentence, and a card job ends at the queue's time limit.
