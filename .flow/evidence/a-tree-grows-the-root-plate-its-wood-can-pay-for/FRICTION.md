# Friction

- 2026-12-27, waiting for the count of the refused points: `pgrep -f "refused.py 0 1"` matched the waiting shell itself, so the wait ran to its 400 s limit although the job had ended minutes before. Cost: about 5 minutes. Would have removed it: running the job itself as the background command.
