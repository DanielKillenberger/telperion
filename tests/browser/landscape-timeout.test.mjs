import assert from 'node:assert/strict';
import test from 'node:test';
import { reportGrowthTimeout } from './landscape-timeout.mjs';

async function diagnostic(t, evaluate) {
  const error = new Error('deadline');
  error.name = 'TimeoutError';
  const log = t.mock.method(console, 'error', () => {});
  const status = process.exitCode;
  await assert.rejects(reportGrowthTimeout({ evaluate }, error), (caught) => caught === error);
  assert.equal(process.exitCode, status);
  assert.equal(log.mock.callCount(), 1);
  return JSON.parse(log.mock.calls[0].arguments[1]);
}

for (const simulated of [50, 40]) {
  test(simulated === 50 ? 'advancing' : 'unchanged', async (t) => {
    const previous = { simulated: 40, applied: 36, presented: 32 };
    globalThis.window = {
      __landscapeMetrics: {
        growthStepsSimulated: simulated, growthStepsApplied: 36, growthStepsPresented: 32,
        treesMature: 0, heroUploads: 8, skippedFrames: 3, totalFrames: 500, url: 'private',
      },
      growthProbe: { previous: { ...previous, ms: 1000 } },
    };
    t.after(() => { delete globalThis.window; });
    t.mock.method(performance, 'now', () => 7000);
    assert.deepEqual(await diagnostic(t, (read) => read()), {
      simulated, applied: 36, presented: 32, totalUpdates: null,
      treesMature: 0, heroUploads: 8, skippedFrames: 3, totalFrames: 500,
      previous: { secondsAgo: 6, ...previous },
    });
  });
}

test('absent and nonnumeric counters stay explicit', async (t) => {
  globalThis.window = { __landscapeMetrics: { heroUploads: 'private' } };
  t.after(() => { delete globalThis.window; });
  assert.deepEqual(await diagnostic(t, (read) => read()), {
    simulated: null, applied: null, presented: null, totalUpdates: null,
    treesMature: null, heroUploads: null, skippedFrames: null, totalFrames: null, previous: null,
  });
});

test('unreadable page preserves the timeout without logging page errors', async (t) => {
  assert.equal(await diagnostic(t, async () => { throw new Error('private'); }), 'metrics unavailable');
});

test('a stuck page gets at most one second for diagnostics', async (t) => {
  t.mock.timers.enable({ apis: ['setTimeout'] });
  const result = diagnostic(t, () => new Promise(() => {}));
  t.mock.timers.tick(1000);
  assert.equal(await result, 'metrics unavailable');
});

test('other errors bypass the diagnostic', async () => {
  const error = new Error('navigation');
  await assert.rejects(reportGrowthTimeout({ evaluate: assert.fail }, error), (caught) => caught === error);
});
