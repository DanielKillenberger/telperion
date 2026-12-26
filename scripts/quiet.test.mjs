import { chmodSync, existsSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';
import { viewsValid } from './gpu-row.mjs';
import {
  MAX_QUIET_SECONDS,
  QuietError,
  acquireQuiet,
  heavyScopePid,
  parseMode,
  ticketDirFrom,
  ticketIsRunningShared,
  withQuiet,
} from './quiet.mjs';

const dirs = [];
function fakeScript(body) {
  const dir = mkdtempSync(join(tmpdir(), 'telperion-quiet-node-'));
  dirs.push(dir);
  const path = join(dir, 'fake-heavy');
  writeFileSync(path, body);
  chmodSync(path, 0o755);
  return { dir, path };
}

afterEach(() => {
  while (dirs.length) rmSync(dirs.pop(), { recursive: true, force: true });
});

describe('scripts/quiet.mjs', () => {
  it('parses mode, scope cgroup, ticket directories and ticket JSON', () => {
    expect(parseMode('0')).toBe('off');
    expect(parseMode('1')).toBe('required');
    expect(parseMode(undefined)).toBe('auto');
    expect(heavyScopePid('0::/user.slice/user-1000.slice/app.slice/telperion-heavy-42.scope\n')).toBe('42');
    expect(heavyScopePid('0::/user.slice/session-2.scope\n')).toBeNull();
    expect(ticketDirFrom('/tmp/iso', '/run/user/1000')).toBe('/tmp/iso/jobs');
    expect(ticketDirFrom(undefined, '/run/user/1000')).toBe('/run/user/1000/telperion-heavy');
    expect(ticketDirFrom('', undefined)).toBe('/tmp/telperion-heavy');
    expect(ticketIsRunningShared('{"state":"running","card":true,"share":true}')).toBe(true);
    expect(ticketIsRunningShared('{"state":"running","card":true,"share":false}')).toBe(false);
    expect(ticketIsRunningShared('{"state":"waiting","card":true,"share":true}')).toBe(false);
  });

  it('acquires and releases cleanly on exit 0', async () => {
    const { path } = fakeScript('#!/bin/sh\necho quiet\ncat >/dev/null\nexit 0\n');
    const q = await acquireQuiet(5, { program: path, mode: 'required' });
    expect(q.active).toBe(true);
    await q.release();
    const res = await withQuiet(5, () => 42, { program: path, mode: 'required' });
    expect(res).toBe(42);
  });

  it('surfaces exit 124 (cut_short), 75 (disturbed), early exit and missing program in required mode', async () => {
    const cut = fakeScript("#!/bin/sh\necho quiet\ncat >/dev/null\necho 'hit 5 s' >&2\nexit 124\n");
    const q1 = await acquireQuiet(5, { program: cut.path, mode: 'required' });
    await expect(q1.release()).rejects.toMatchObject({ name: 'QuietError', kind: 'cut_short', code: 124 });

    const dist = fakeScript("#!/bin/sh\necho quiet\ncat >/dev/null\necho 'outside pid 9' >&2\nexit 75\n");
    await expect(withQuiet(5, () => 'ok', { program: dist.path, mode: 'required' }))
      .rejects.toMatchObject({ name: 'QuietError', kind: 'disturbed', code: 75 });

    const earlyDist = fakeScript("#!/bin/sh\necho 'pmon failed' >&2\nexit 75\n");
    await expect(acquireQuiet(5, { program: earlyDist.path, mode: 'required' }))
      .rejects.toMatchObject({ name: 'QuietError', kind: 'disturbed', code: 75 });

    await expect(acquireQuiet(5, { program: '/nonexistent/telperion-heavy', mode: 'required' }))
      .rejects.toBeInstanceOf(QuietError);
    await expect(acquireQuiet(0, { program: cut.path, mode: 'required' })).rejects.toBeInstanceOf(QuietError);
    await expect(acquireQuiet(MAX_QUIET_SECONDS + 1, { program: cut.path, mode: 'required' })).rejects.toBeInstanceOf(QuietError);
  });

  it('closes stdin and thaws when withQuiet body throws, and handles >150 KiB stderr without deadlock', async () => {
    const { dir, path } = fakeScript(
      `#!/bin/sh
python3 -c 'import sys; sys.stderr.write("x" * 150000); sys.stderr.flush()'
echo quiet
cat >/dev/null
touch '${join(tmpdir(), 'placeholder')}'
python3 -c 'import sys; sys.stderr.write("y" * 150000); sys.stderr.flush()'
exit 0
`,
    );
    const marker = join(dir, 'thawed');
    writeFileSync(
      path,
      `#!/bin/sh
python3 -c 'import sys; sys.stderr.write("x" * 150000); sys.stderr.flush()'
echo quiet
cat >/dev/null
touch '${marker}'
python3 -c 'import sys; sys.stderr.write("y" * 150000); sys.stderr.flush()'
exit 0
`,
    );
    chmodSync(path, 0o755);
    await expect(withQuiet(5, () => { throw new Error('boom'); }, { program: path, mode: 'required' }))
      .rejects.toThrow('boom');
    expect(existsSync(marker)).toBe(true);
  });

  it('rejects gpu-row probes lacking quiet confirmation, quiet_error, or non-valid view verdicts', () => {
    expect(viewsValid(null)).toBe(false);
    expect(viewsValid({ one_build: true, views: null })).toBe(true);
    expect(viewsValid({ views: [{ view: 'whole', quiet: true, frame_ms: 2.5, timing: { verdict: 'valid' } }] })).toBe(true);
    expect(viewsValid({ views: [{ view: 'whole', frame_ms: 2.5, timing: { verdict: 'valid' } }] })).toBe(false);
    expect(viewsValid({ views: [] })).toBe(false);
    expect(viewsValid({ custom: 123 })).toBe(false);
    expect(viewsValid({ views: [{ view: 'whole', quiet: true, frame_ms: 2.5, timing: null }] })).toBe(false);
    expect(viewsValid({ views: [{ view: 'whole', quiet: true, frame_ms: 2.5 }] })).toBe(false);
    expect(viewsValid({ views: [{ view: 'whole', quiet: false, frame_ms: null, quiet_error: 'disturbed', timing: { verdict: 'valid' } }] })).toBe(false);
    expect(viewsValid({ views: [{ view: 'whole', quiet: true, frame_ms: 2.5, timing: { verdict: 'contended' } }] })).toBe(false);
  });
});
