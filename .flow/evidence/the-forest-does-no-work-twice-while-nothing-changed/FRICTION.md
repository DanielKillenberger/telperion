# Friction

- 25 Dec 2026, bounds: the prototype's trees, places and views existed only as a patch for the web page; the native harness (`grove_turn`) had to be written again. A kept native example of the 1,000-tree wood would have removed it.
- 25 Dec 2026, timing: the second timing run waited over 15 minutes for the card behind other checkouts' jobs, and its binary could not be rebuilt meanwhile. Copying the binary before queueing removes the second part.
- 26 Dec 2026, queue: small shared jobs (a 25 s test run, a 20 s compile) waited 5 to 35 minutes each behind other checkouts, and the page timing, which needs the card alone and 14 GB, waited 70 minutes without starting. Cost over three hours of the build. A page harness that needs less memory would start sooner.
- 26 Dec 2026, pictures: native stills of a forest with a terrain show no tree shadows on the ground, on master too, while Chrome shows them. Finding that it was not this change cost over an hour. A native test that a tree darkens the terrain would have shown it.
- 25 Dec 2026, page: the prototype's page patch no longer ran on master, because the worker's planting calls had changed. Porting it cost about half an hour.
- 26 Dec 2026, timing: the second timed run waited 24 minutes for the card alone behind one shared 30-minute job. Nothing of ours would have shortened it; the timing itself took 9 minutes.
