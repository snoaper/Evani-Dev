// Chrome's own sandbox is turned off only inside an outer sandbox (Codex's MXC
// sandbox / an AppContainer). Run: node --test tools/bench-runner/chrome-sandbox.test.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import { insideOuterSandbox, chromeArgs } from './chrome.mjs';

const NORMAL = { LOCALAPPDATA: 'C:\\Users\\Chris\\AppData\\Local' };
const AC = { LOCALAPPDATA: 'C:\\Users\\Chris\\AppData\\Local\\Packages\\codex_8wekyb3d8bbwe\\AC' };

test('insideOuterSandbox: true for EVANI_SANDBOX=mxc', () => {
  assert.equal(insideOuterSandbox({ EVANI_SANDBOX: 'mxc', ...NORMAL }), true);
});

test('insideOuterSandbox: true for an AppContainer LOCALAPPDATA (any case, trailing slash)', () => {
  assert.equal(insideOuterSandbox(AC), true);
  assert.equal(insideOuterSandbox({ LOCALAPPDATA: AC.LOCALAPPDATA.toLowerCase() }), true);
  assert.equal(insideOuterSandbox({ LOCALAPPDATA: AC.LOCALAPPDATA + '\\' }), true);
});

test('insideOuterSandbox: false for a normal seat and an empty env', () => {
  assert.equal(insideOuterSandbox(NORMAL), false);
  assert.equal(insideOuterSandbox({}), false);
  assert.equal(insideOuterSandbox({ EVANI_SANDBOX: 'other', ...NORMAL }), false);
  // a Packages folder that is not an AC folder
  assert.equal(insideOuterSandbox({ LOCALAPPDATA: 'C:\\Users\\Chris\\AppData\\Local\\Packages\\x\\LocalState' }), false);
});

test('chromeArgs: --no-sandbox only inside an outer sandbox', () => {
  const base = { profile: 'C:\\tmp\\p' };
  assert.equal(chromeArgs({ ...base, env: NORMAL }).includes('--no-sandbox'), false);
  assert.equal(chromeArgs({ ...base, env: {} }).includes('--no-sandbox'), false);
  const mxc = chromeArgs({ ...base, env: { EVANI_SANDBOX: 'mxc' } });
  assert.equal(mxc.filter((a) => a === '--no-sandbox').length, 1);
  assert.equal(chromeArgs({ ...base, env: AC }).includes('--no-sandbox'), true);
  // the rest of the command line is unchanged
  const plain = chromeArgs({ ...base, env: NORMAL });
  assert.deepEqual(mxc.filter((a) => a !== '--no-sandbox'), plain);
  assert.ok(plain.includes('--mute-audio') && plain.includes('--headless=new'));
});

test('chromeArgs: a caller-supplied --no-sandbox is not doubled', () => {
  const a = chromeArgs({ profile: 'p', flags: ['--no-sandbox'], env: { EVANI_SANDBOX: 'mxc' } });
  assert.equal(a.filter((x) => x === '--no-sandbox').length, 1);
});
