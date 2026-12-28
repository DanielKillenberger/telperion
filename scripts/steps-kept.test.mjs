import { spawn } from 'node:child_process';
import { mkdtempSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { alone, commitOf, complains, keeper, seedsOf, unsound } from './steps-kept.mjs';

let folder;
beforeEach(() => { folder = mkdtempSync(join(tmpdir(), 'steps-kept-')); });
afterEach(() => rmSync(folder, { recursive: true }));

describe('the trees asked for', () => {
  it('are all, some, or none', () => {
    expect(seedsOf(undefined, 4)).toEqual([0, 1, 2, 3]);
    expect(seedsOf('2,0-1', 4)).toEqual([0, 1, 2]);
    expect(seedsOf('none', 4)).toEqual([]);
  });
  it.each(['4', '2-9', '3-1', 'one', '1,'])('are refused as %s', asked => expect(() => seedsOf(asked, 4)).toThrow(/name trees 0 to 3/));
});

describe('a reading', () => {
  it('is unsound with a value that is no number, or when the browser complained', () => {
    const sound = { report: [{ cover: 1, light: [0.9, 1.1], far: false }], adapter: 'card' };
    expect(unsound(sound, [])).toBe('');
    expect(unsound({ report: [{ cover: 1, light: [0.9, NaN] }] }, [])).toBe('report.0.light.1 is NaN');
    expect(unsound({ report: [{ cover: Infinity }] }, [])).toContain('cover is Infinity');
    expect(unsound(sound, ['THREE.WebGPURenderer: out of memory'])).toContain('out of memory');
  });
});

describe('the console', () => {
  it.each([
    'THREE.WebGPURenderer: Not enough memory left', 'WebGL: INVALID_FRAMEBUFFER_OPERATION: readPixels: framebuffer incomplete',
    'GL_OUT_OF_MEMORY: glTexStorage2D: allocation failed', '[Invalid Texture] is invalid.', 'WebGL: CONTEXT_LOST_WEBGL: context lost', 'A valid external Instance reference no longer exists. The device was lost',
  ])('complains with %s', text => expect(complains(text)).toBe(true));
  it.each([
    '[vite] failed to connect to websocket.', '[.WebGL-0x2f6c001ea800]GL Driver Message (OpenGL, Performance, GL_CLOSE_PATH_NV, High): GPU stall due to ReadPixels',
  ])('does not with %s', text => expect(complains(text)).toBe(false));
});

describe('a kept reading', () => {
  const settings = { tree: { presetId: 'oak', api: 'webgl', seed: 1 } }, reading = { report: [{ cover: 1 }] };
  const of = (commit, now = commit) => keeper(commit, folder, () => now);
  it('is found by a later run of the same commit and settings, and by no other', () => {
    expect(of('a').find(settings)).toBeUndefined();
    expect(of('a').keep(settings, reading)).toBe(true);
    expect(of('a').find(settings)).toEqual(reading);
    expect(of('b').find(settings)).toBeUndefined();
    expect(of('a').find({ tree: { ...settings.tree, api: 'webgpu' } })).toBeUndefined();
    expect(of('a').find({ tree: { ...settings.tree, seed: 2 } })).toBeUndefined();
  });
  it('is not kept without a commit, nor once the checkout moved on', () => {
    expect(of('').keep(settings, reading)).toBe(false);
    expect(of('a', 'b').keep(settings, reading)).toBe(false);
    expect(of('a', '').keep(settings, reading)).toBe(false);
    expect(readdirSync(folder)).toEqual([]);
  });
  it('has no commit while a file differs from it', () => {
    const git = status => (...args) => args[0] === 'status' ? status : 'abc';
    expect(commitOf(git(''))).toBe('abc');
    expect(commitOf(git(' M src/index.ts'))).toBe('');
  });
});

describe('the card', () => {
  /** Whether another program gets the lock at once. */
  const free = path => new Promise(done => spawn('flock', ['-n', path, 'true']).once('close', code => done(code === 0)));
  it('is held for the work alone, and let go of when it fails', async () => {
    const path = join(folder, 'card');
    expect(await alone(path, () => free(path))).toBe(false);
    expect(await free(path)).toBe(true);
    await expect(alone(path, async () => { throw Error('no'); })).rejects.toThrow('no');
    expect(await free(path)).toBe(true);
    expect(await alone(undefined, async () => 7)).toBe(7);
  });
});
