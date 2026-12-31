import { readFileSync } from 'node:fs';
import { describe, expect, it, vi } from 'vitest';
import { digest, examples, external, figures, installation, links } from './readme.mjs';

const text = readFileSync('README.md', 'utf8');
const pkg = JSON.parse(readFileSync('package.json'));
const presets = Number(/(\d+) presets/.exec(text)[1]);
const ok = async () => ({ ok: true });
const raw = 'https://raw.githubusercontent.com/DanielKillenberger/telperion/master/docs/readme/';
// A small local fixture lets the Node job run before either build.
const picture = `![Maple](${raw}maple.webp)`;
const gallery = { version: pkg.version, pictures: { 'maple.webp': digest('docs/readme/maple.webp') } };

describe('what holds a release back', () => {
  it('requires each example, including new blocks, to have a browser case', () => {
    expect(() => examples(text + '\n```js\nthrow Error()\n```\n')).toThrow(/every README block/);
    expect(() => examples(text.replace('```html', '```'))).toThrow();
  });
  it('checks the npm commands before running them', () => {
    const { install } = examples(text);
    installation(install);
    for (const dep of ['three', 'vite']) {
      expect(() => installation(install.replace(dep + '@', dep + '@1'))).toThrow();
    }
    expect(() => installation(install + '\nnpm run extra')).toThrow();
  });
  it('checks the version, preset count, Studio settings and Unreal target', () => {
    figures(text, presets);
    for (const wrong of [
      text.replace(pkg.version, '0.0.0'), text.replace(/Engine \d+\.\d+/, 'Engine 1.0'),
      text.replace('100%', '10%'), text.replace('0.4', '0.9'), text + ' 900 FPS',
    ]) expect(() => figures(wrong, presets)).toThrow();
    expect(() => figures(text, presets + 1)).toThrow(/preset count/);
  });
  it('reads local targets, headings and the exact picture bytes for this version', async () => {
    await links(picture, gallery, ok);
    for (const link of ['#no-heading', 'docs/sight.md', 'https://github.com/DanielKillenberger/telperion/blob/master/docs/sight.md#no-heading',
      'https://github.com/DanielKillenberger/telperion/blob/master/docs/gone.md']) {
      await expect(links(picture + `\n[Read](${link})`, gallery, ok)).rejects.toThrow();
    }
    await expect(links(picture, { ...gallery, version: '0.0.0' }, ok)).rejects.toThrow(/Redraw/);
    await expect(links(picture, { ...gallery, pictures: {} }, ok)).rejects.toThrow(/pictures differ/);
    await expect(links(picture.replace('maple.webp', 'gone.webp'), gallery, ok)).rejects.toThrow();
  });
  it.each([404, 410])('rejects a definite %i on a public page', async status => {
    const gone = async () => ({ status });
    await expect(links(picture + '\n[Site](https://example.org)', gallery, gone)).rejects.toThrow(String(status));
  });
  it('retries a timeout or server error, then warns', async () => {
    const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
    try {
      const down = vi.fn().mockRejectedValueOnce(Error('timeout')).mockResolvedValue({ status: 503 });
      await external('https://example.org', down);
      expect(down).toHaveBeenCalledTimes(2);
      expect(warn).toHaveBeenCalledWith(expect.stringContaining('503'));
    } finally { warn.mockRestore(); }
  });
});
