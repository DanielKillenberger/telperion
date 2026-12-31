# Species QA sheet measurements

On 31 Dec 2026, the #624 aspen case (26742a761) changed from
“up to 25 cm (mature)” to “25 cm (mature)”. The source gives a typical
diameter at maturity. No verdict or judging criterion changed.

From scripts/tree-check, `python3 -B -m unittest test_tree_check.Measurements`
failed seven assertions on the unchanged formatter (99df44a88). All five
tests passed at 7400c7c88. `python3 -B -m unittest test_refs test_tree_check`
passed 24 tests with unclosed-file warnings in the reference checker.

## Pilot replay

Compared bundle.sheet line by line using bundle and refs from acc05f8f6
and 7400c7c88, matching the 20 pilot target slugs to cached checked.json
and separately pack.json. Used identical dummy age, phase and empty seed
measurements to isolate the published sources. Each set had 262 facts,
34 with equal endpoints. All 24 changed lines formerly read “up to”.
After removing that prefix and the two new “or more” suffixes, each pair
matched exactly. Five quoted “up to” lines and five existing lower bounds
retained their wording.

The table gives the new measurements and original contexts. Hornbeam's
12.2 m spread, red maple's 15.2 m spread and sycamore's 35 m height have
upper or maximum labels in context alone. Paper birch's “can surpass”
directly precedes a diameter, so its 30.5 m height keeps the lower-bound
context without inferring a qualifier. Golden chain's “grows to” and red
maple's “can easily attain” also stay neutral.

| Species | Changed measurement and context |
| --- | --- |
| Copper beech | height — 30 m (over time, cultivated UK, RHS description) |
| European hornbeam | height — 15.2 m (cultivated) |
| European hornbeam | spread — 12.2 m (cultivated, upper bound) |
| European hornbeam | spread — 9.14 m (cultivated) |
| European hornbeam | leaf blade length — 7.62 cm (cultivated) |
| Golden chain tree | height — 9 m (mature cultivated) |
| Golden chain tree | spread — 9 m (mature cultivated) |
| Katsura tree | height at an age — 13.4 m (age about 48, planted, Ohio) |
| Katsura tree | spread_at_age_m — 11.3 m (age about 48, planted, Ohio) |
| Paper birch | height — 21.3 m (typical at rotation (60-80 years), managed, Wisconsin) |
| Paper birch | height — 30.5 m (older trees on excellent sites, can surpass (a lower bound), Wisconsin) |
| Paper birch | height — 13.7 m or more (mature, minimum figure (North Dakota)) |
| Paper birch | spread — 12.2 m (largest tree in North Dakota, a record) |
| Paper birch | leaf blade length — 8.89 cm (one blade, typical (Utah extension)) |
| Paper birch | height at an age — 21.3 m (managed forest at rotation, which the same page gives as 60-80 years; older than the 50 years asked for) |
| Quaking aspen | trunk thickness — 25 cm (mature) |
| Red maple | height — 15.2 m (landscape, cultivated) |
| Red maple | spread — 15.2 m (mature, open-grown, upper figure only) |
| Red maple | trunk thickness — 1.83 m (record, may grow to 120 feet tall) |
| Saucer magnolia | height — 7.6 m (mature, cultivated) |
| Saucer magnolia | spread — 6.1 m (mature, cultivated) |
| Saucer magnolia | leaf blade length — 12.7 cm (one blade) |
| Southern magnolia | trunk thickness — 90 cm or more (large specimens) |
| Sycamore maple | height — 35 m (maximum (Wikipedia)) |
