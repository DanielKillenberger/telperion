# Friction

- 2026-12-25, timing 1,000 trees and running the narrow render tests: both jobs waited in the queue
  behind other checkouts' 8 GB and card jobs, the first over 13 minutes for a run of under 10, the
  second over 10 minutes for a compile and a few seconds of tests. A narrow test that has to compile
  asks for the card and 4 GB during the compile, which needs neither. Building first in a job without
  the card and only then asking for it would shorten both queues.
