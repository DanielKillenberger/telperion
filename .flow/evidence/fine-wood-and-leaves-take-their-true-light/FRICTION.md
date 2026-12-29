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
