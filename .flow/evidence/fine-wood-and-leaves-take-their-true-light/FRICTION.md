2026-12-29. The first moving comparison waited over three minutes for
another drawing check on the shared card. Keep collecting both wind
states per turn. A single reserved turn for paired timing avoids drift.
The cold shader build took roughly two minutes. Keep the checkout's
build directory between trials. The Flow links for building and
communication were missing, costing one lookup. Update the links.

2026-12-29. Comparing four widths took 71 seconds of card time after
about eight minutes waiting. The next turn waited over seven minutes
behind a full drawing check. The shared card is busy. Keeping controls
and trials on one loaded page makes these short turns useful.

2026-12-29. Replaying the wind by timestamps cost one 70-second capture
before a repeat draw exposed drift in the solver state. Compare the draws
on the same live page at one wind state and check a repeat after each.
An extra cold build and a card turn (about three minutes) showed that
Studio reused the page's curve program for the reference. Use separate
curve caches in tests that change a drawing program.

2026-12-29. The wind carried the rightmost tip out of the close test
camera. Locating it took a diagnostic turn of 54 seconds plus the wait
for the card. Keep the same image scale with a longer lens in the gust.
The final stills waited about eight minutes. Keep the stand loaded
when comparing several leaf responses.

2026-12-29. Five pans waited about ten minutes for the card. Saving
just the measured bands let the old and new tests read identical
inputs and allowed a second calculation without another card turn.

2026-12-29. A temporary shader probe restored the single-wind entry
point instead of the three-wind test. The native run failed before its
pan, costing a 30-second card turn and about four minutes waiting.
Keep the probe in a separate source copy and check the final diff
against the committed test before rebuilding.

2026-12-29. The material and the tree shaders use the same fields of
the wood varying. Checking their combinations cost three rebuilds of
about 45 seconds, including one syntax error. A shader validation
command reading the files without recompiling Rust would help.

2026-12-29. The first run after the coverage fixes lost its output
when the shell was interrupted after seven minutes waiting for the
card. The time limit still held. Write the results directly from
inside the locked job so that losing the caller leaves the readings.

2026-12-29. Shortening the matched browser study removed the draw that
restored the live geometry after the physical control. The byte repeat
caught it. Discarding the calm run cost 66 seconds plus the lock wait.
Force a geometry refresh on every change of width and fail on the
first repeat mismatch. The two stills use a separate probe.

2026-12-29. The first two-shoot fixture also kept the first half of
the shorter shoot. Moving the longer shoot's midpoint as well as its
tip fixed the fixture after a second 85-second build. Check identities
at both levels before using the card. The sunlight pass attenuated
the first coverage labels and an equality check then lost every label.
Those two probes took about 110 seconds. Read labels by range after
sunlight and check the three nested counts at every pixel.

2026-12-29. The two stills after the join waited nearly sixteen minutes
for a reserved measurement on the same machine. Preparing the timing
summary used part of that wait. Sending the capture request when the
slot ends would avoid holding a builder while the machine stays quiet.

2026-12-29. The approach comparison waited almost 15 minutes for the
card and the first launch exhausted a 28-second allowance before its
first frame. A direct test binary lacked the shared shader cache name
from the drawing gate. Use the gate's cache settings from the start
and let the three short comparisons share one two-minute turn.

2026-12-29. A 38-second spruce comparison waited 16 minutes behind
a drawing run and another renderer. A quiet hold began during that
wait. Checking again after acquiring the lock prevented a draw during
the hold. Launching the remaining comparison after the host clears
the reservation avoids waiting through another whole run.

2026-12-29. A side build resolved the renderer through a linked workspace
and picked up a different checkout’s binary. The byte comparison caught
it before drawing. Linking dependencies separately cost a minute and
keeps the workspace packages local to each build.

2026-12-29. Checking the sky and ground separately, the compiled leaf
probe waited a minute for the reserved card. Run the two bakes and
the regression together when the host releases it.
