30 Dec 2026. The comparison waited for the shared card for at least four
minutes while other drawing checks had priority. Shader validation and the
spec could proceed on the CPU. A reserved turn for the pictures would remove
the wait.

30 Dec 2026, 14:15. After 12 minutes the card still had five waiters.
The CPU checks finished, so the shared code can be reviewed while the
drawing checks retain priority. A notification when the card has no
waiters would avoid checking the lock between tasks.

30 Dec 2026. The three short diagnostic and picture turns waited roughly
8, 16 and 10 minutes respectively for the card after the host allowed
joining the line. Combining the lighting and black-surface controls in
one browser start would save one wait.
