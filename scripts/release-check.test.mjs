import { describe, expect, it } from 'vitest';
import { CHECKS, check } from './release-check.mjs';

/** A machine on which the named checks fail and git lists `after` once the pictures are drawn. */
function machine({ red = [], before = '', after = '' } = {}) {
  const ran = [];
  const runner = (command, env = {}) => {
    if (command[0] === 'git') return { status: 0, stdout: ran.length ? after : before };
    const { name } = CHECKS.find(c => c.run === command);
    expect(env).toEqual(CHECKS.find(c => c.name === name).env ?? {});
    ran.push(name);
    return { status: red.includes(name) ? 1 : 0 };
  };
  const lines = [];
  return { ran, lines, of: (...names) => check(names, runner, line => lines.push(line)) };
}

describe('the release check', () => {
  it('runs every check, and goes on after a red one', () => {
    const all = CHECKS.map(c => c.name), m = machine({ red: ['newest'] });
    expect(m.of()).toEqual(['newest']);
    expect(m.ran).toEqual(all);
    expect(machine().of()).toEqual([]);
  });

  it('refuses pictures older than the engine', () => {
    const m = machine({ after: ' M apps/site-assets/finds/finds.json' });
    expect(m.of('pictures')).toEqual(['pictures']);
    expect(m.lines.join('\n')).toContain('older than the engine');
  });

  it('runs the ones named, and starts nothing on a dirty checkout or an unknown name', () => {
    const m = machine();
    expect(m.of('winter')).toEqual([]);
    expect(m.ran).toEqual(['winter']);
    expect(() => machine({ before: ' M Cargo.toml' }).of()).toThrow(/commit or remove/);
    expect(() => machine().of('summer')).toThrow(/no such check: summer/);
  });
});
