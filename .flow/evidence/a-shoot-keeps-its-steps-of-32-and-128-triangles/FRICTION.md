# Friction

- **24 Dec 2026, waiting for the card and the memory.** Each picture run of the film takes one to four minutes and waited 10 to 25 minutes, with 6 to 12 jobs in the queue all morning. Cost so far: about 2 hours. A build that needs 3 GB waited 20 minutes because its script asks for 7; asking for 4 got it in at once. Would have helped: build scripts that ask for what they measured, and a queue that lets a short job of a session that waited long go first.
- **24 Dec 2026, two picture runs killed for memory.** Changing the detail step of 110 copied trees leaves their old buffers behind, so one Unreal launch that draws three film frames in several states grows past 12 GB, while its own memory stays at 7. Cost: 40 minutes with the waits. Fixed in my script: one launch per frame.
