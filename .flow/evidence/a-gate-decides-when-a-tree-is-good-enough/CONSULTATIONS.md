# Consultations

Two separate sessions, Neon (`gemini-4-neon`) and Astra (`gpt-6.3-astra`), apart from every judging session. Round 1 asked each for its own design before it saw mine; round 2 gave both my protocol, briefs and code to attack.

## Round 1: their own designs

| Question | Neon | Astra |
|---|---|---|
| Shape | code checks, frozen reference pack, two passes by a model of another family than the tuner, a person on disagreement | an examination with the right to abstain: identity, botany, appearance and operation answered apart |
| References | separate curator, 4 to 6 photographs, 2 held out from the tuner, sources in three tiers | pack made before the candidate is seen, a second agent checks the claims against the sources |
| Numbers | gap to the range, normalised; add foot flare, crown anisotropy, seed divergence, foliage brightness | per seed, never the mean; a descriptive range never fails a tree alone |
| Judges | one for the library, two for a preset | Astra and Neon independently, blind first and then informed |
| Jev | delete it first | no vote at release |
| Bar they proposed | at most 2 % fatal false passes, at most 25 % to a person | no critical false pass, 10 of 12 sound accepted, at most 25 % to a person |

Taken into the benchmark: the pack made by a session that sees no tree of ours, code checks on quotes, per-seed readings, abstention as its own outcome, blind and informed arms, the plain rule outside the judge, the portrait drawn by us, a stranger's words never evidence. Not taken: scores on several axes (more words, no decision hangs on them), foot flare and crown anisotropy as new measurements (first see whether pictures catch those faults without them).

## Round 2: their attack on the protocol

Both said: do not freeze it yet. Both found, independently, that the confirmation set held faulty trees only, so a judge who refuses everything would have scored perfectly; that wrong picture marks were counted and never acted on; that answers missing from one judge silently shrank the others' sets; and that "10 m or more" was read as an upper limit.

What changed: sound trees in the confirmation set; a floor for sound trees passed; false passes ranked before cost; no fallback winner; unread items count as questions; nine errors in `rules.py` and `score.py`; a length must stand in its quote with its own unit; five sentences of the brief. Astra's example "10 m tall, leaves 5 cm" would have supported a 5 m tree under the first version of the check.

What I refused, and why: dropping the one-word, blind and Jev arms, because the request asks those questions; one tree a session for every judge, because it triples the cost and the one-tree arm measures the difference; "ignore what you know of the species", because a wrong reference photograph would then pass unnoticed, so a conflict is now reported as `unsure` instead.
