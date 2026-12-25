# Friction

- 2026-12-25, timing 1,000 trees and running the narrow render tests: both jobs waited in the queue
  behind other checkouts' 8 GB and card jobs, the first over 13 minutes for a run of under 10, the
  second over 10 minutes for a compile and a few seconds of tests. A narrow test that has to compile
  asks for the card and 4 GB during the compile, which needs neither. Building first in a job without
  the card and only then asking for it would shorten both queues.
- 2026-12-25, live check of the landscape page: its growth limit of 55 ms failed on master too while other
  checkouts built beside it, so one run says nothing. Telling the change from the desk took five runs and
  about 35 minutes with the queue. Holding the processor as well as the card for this test, or having it
  run master beside the change, would remove the doubt.
- 2026-12-25, after merging #384: the flight was killed at 8 GB and the landscape test at the 6 GB its doc
  named, seven runs in all, without a word in the filtered output. About 12 minutes. The doc now says 10 GB;
  the flight ran with 14.
