import { describe, expect, it } from 'vitest';
import { CHECKS, check, whole } from './release-check.mjs';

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
  return { ran, lines, of: (...names) => check(names, runner, line => lines.push(line), '') };
}

describe('the release check', () => {
  it('runs every check, and goes on after a red one', () => {
    const all = CHECKS.map(c => c.name), m = machine({ red: ['newest'] });
    expect(m.of()).toEqual(['newest']);
    expect(m.ran).toEqual(all);
    expect(machine().of()).toEqual([]);
  });

  it('builds before it waits for a card others use, and leaves the lock to the steps themselves', () => {
    const ran = [];
    const runner = command => { ran.push(command.join(' ')); return { status: 0, stdout: '' }; };
    expect(check(['bake', 'webgl'], runner, () => {}, '/a/lock')).toEqual([]);
    const [webgl, built, bake] = ran.filter(command => !command.startsWith('git'));
    expect(built).toMatch(/^cargo test .*--no-run$/);
    expect(bake).toMatch(/^flock \/a\/lock cargo test .*the_bake/);
    expect(webgl).toBe('npm run test:three -- three-steps');
  });

  it('hands on no setting that would leave some of a check out', () => {
    expect(whole({ PATH: '/bin', CARD_LOCK: '/a/lock', STEPS_SEEDS: '0-3', STEPS_TREES: 'silver-birch', STEPS_ARGS: '', WASM_BUILT: '1', BROWSER_URL: 'x' }))
      .toEqual({ PATH: '/bin', CARD_LOCK: '/a/lock' });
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
