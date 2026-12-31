"""Recompute R4 from the paired fixture, optionally checking both survey logs."""
from collections import Counter, defaultdict
from decimal import Decimal
from pathlib import Path
import sys


def survey(lines):
    seen = Counter()
    for line in lines:
        if "ZZK " not in line:
            continue
        species, seed, step, body, count, metres, _ = line.split("ZZK ")[1].split()
        if int(step) >= 100:  # second saw pass
            continue
        assert 2 <= int(step) <= 24 and int(count) > 64
        key = species, seed, step, body
        seen[key] += 1
        yield (*key, str(seen[key])), metres


def paired(before, after):
    for (key, old), (other, new) in zip(survey(before), survey(after), strict=True):
        assert key == other, (key, other)
        yield ' '.join((*key, old, new))


def check(rows):
    groups = defaultdict(list)
    outliers = []
    for row in rows:
        species, seed, step, body, index, old, new = row.split()
        a, b = Decimal(old), Decimal(new)
        groups[species, body].append((a, b))
        change = 100 * (b - a) / a
        if abs(change) > 1:
            outliers.append((species, seed, step, body, index))
            print(row, f'{change:+.2f}%')
    for key, values in groups.items():
        a, b = map(sum, zip(*values))
        n = len(values)
        print(*key, n, f'{a/n:.2f} -> {b/n:.2f} {100*(b-a)/a:+.3f}%')
        assert 100 * abs(b - a) <= a
    print(len(rows), 'bodies,', len(outliers), 'outside 1%')
    assert len(rows) == 615 and len(groups) == 6
    assert len(groups['oregon-white-oak', 'piece']) == 121
    assert len(outliers) == 7 and ('oregon-white-oak', '3', '10', 'piece', '2') in outliers


if __name__ == '__main__':
    rows = Path(__file__).with_name('coverage.txt').read_text().splitlines()
    # Two pieces of the same cut have the same first four fields.
    sample = ['test ... ZZK oak 3 10 piece 299 14.050 63.870',
              'ZZK oak 3 10 piece 67 14.585 14.997',
              'ZZK oak 3 110 piece 70 14.000 15.000']
    assert list(paired(sample, sample)) == [
        'oak 3 10 piece 1 14.050 14.050', 'oak 3 10 piece 2 14.585 14.585']
    if sys.argv[1:]:
        logs = [Path(path).read_text().splitlines() for path in sys.argv[1:]]
        assert list(paired(*logs)) == rows
    check(rows)
