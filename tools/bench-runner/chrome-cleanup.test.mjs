// node --test tools/bench-runner/chrome-cleanup.test.mjs
// No real child, signal, browser, socket or shared capture lock.
import { after, test } from 'node:test';
import assert from 'node:assert/strict';
import children from 'node:child_process';
import { EventEmitter } from 'node:events';
import { existsSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { syncBuiltinESMExports } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const dir = mkdtempSync(join(tmpdir(), 'evani-chrome-test-'));
after(() => rmSync(dir, { recursive: true, force: true }));
const lock = join(dir, 'fake.lock');
const previous = process.env.EVANI_GPU_LOCK_FILE;
process.env.EVANI_GPU_LOCK_FILE = lock;
const { startChrome, Cdp } = await import('./chrome.mjs');
assert.equal((await import('./gpu-lock.mjs')).LOCK_FILE, lock);
if (previous === undefined) delete process.env.EVANI_GPU_LOCK_FILE;
else process.env.EVANI_GPU_LOCK_FILE = previous;

const posix = process.platform !== 'win32';
const pid = 2_000_000_001;
function fake(t) {
  const child = Object.assign(new EventEmitter(), { pid, exitCode: null, signalCode: null });
  const f = {
    child, calls: [], probes: [], live: true,
    start: () => startChrome({ chrome: dir }),
    exit(helpers = false) {
      f.live = helpers;
      if (child.exitCode === null) {
        child.exitCode = 0;
        child.emit('exit', 0, null);
      }
    },
  };
  t.mock.method(children, 'spawn', (_, args, options) => {
    f.options = options;
    f.profile = args.find(arg => arg.startsWith('--user-data-dir=')).slice('--user-data-dir='.length);
    if (f.throwOnSpawn) throw new Error('spawn threw');
    writeFileSync(join(f.profile, 'DevToolsActivePort'), '12345\n/fake');
    queueMicrotask(() => f.failSpawn ? child.emit('error', new Error('spawn failed')) : child.emit('spawn'));
    return child;
  });
  t.mock.method(children, 'spawnSync', (command, args) => {
    f.calls.push([command, ...args]);
    f.exit();
  });
  syncBuiltinESMExports();
  t.mock.method(Cdp, 'connect', async () => {
    if (f.failConnect) throw new Error('cannot connect');
    return {
      async send(method) {
        if (method === 'Browser.getVersion') return { product: 'fake' };
        f.calls.push(method);
        f.onClose?.();
      },
      ws: { readyState: 1, close() { f.calls.push('socket.close'); } },
    };
  });
  t.mock.method(process, 'kill', (target, signal) => {
    f.probes.push([target, existsSync(lock), existsSync(f.profile)]);
    if (!f.live) throw Object.assign(new Error('gone'), { code: 'ESRCH' });
    if (signal) f.calls.push(signal);
    f.onSignal?.(signal);
    return true;
  });
  // Advance polling without wall-clock sleeps.
  t.mock.method(globalThis, 'setTimeout', fn => queueMicrotask(fn));
  t.after(() => {
    t.mock.restoreAll();
    syncBuiltinESMExports();
    assert.ok(f.probes.every(([target, held, profile]) => target === -pid && held && profile));
    assert.equal(existsSync(lock), false);
    if (f.profile) assert.equal(existsSync(f.profile), false);
  });
  return f;
}

test('graceful exit closes once, even when the socket drops and callers race', async t => {
  const f = fake(t);
  f.onClose = () => { f.exit(); throw new Error('socket gone'); };
  const chrome = await f.start();
  assert.equal(f.options.detached, posix);
  assert.equal(existsSync(lock), true);
  const first = chrome.stop();
  assert.equal(chrome.stop(), first);
  await first;
  assert.deepEqual(f.calls, ['Browser.close', 'socket.close']);
});

test('a stuck browser receives only the necessary escalation', async t => {
  const f = fake(t);
  f.onSignal = signal => { if (signal === 'SIGTERM') f.exit(); };
  const chrome = await f.start();
  await chrome.stop();
  const force = posix ? 'SIGTERM' : ['taskkill', '/PID', String(pid), '/T', '/F'];
  assert.deepEqual(f.calls, ['Browser.close', 'socket.close', force]);
});

test('a disconnected socket cannot block shutdown or leave a pending CDP call', async t => {
  const f = fake(t);
  const chrome = await f.start();
  chrome.cdp.ws.readyState = 3;
  chrome.cdp.ws.close = () => { throw new Error('already closed'); };
  f.onSignal = signal => { if (signal === 'SIGTERM') f.exit(); };
  await chrome.stop();
  assert.deepEqual(f.calls, [posix ? 'SIGTERM' : ['taskkill', '/PID', String(pid), '/T', '/F']]);
});

test('a helper outliving the browser keeps the lock through TERM, KILL and reaping', { skip: !posix }, async t => {
  const f = fake(t);
  f.onClose = () => f.exit(true);
  f.onSignal = signal => {
    if (signal === 'SIGKILL') queueMicrotask(() => f.exit());
  };
  const chrome = await f.start();
  await chrome.stop();
  assert.deepEqual(f.calls, ['Browser.close', 'socket.close', 'SIGTERM', 'SIGKILL']);
  assert.equal(f.live, false);
});

test('a failed group probe after a crash cannot trigger a blind kill', { skip: !posix }, async t => {
  const f = fake(t);
  const messages = t.mock.method(console, 'error', () => {});
  f.onSignal = () => { throw Object.assign(new Error('permission denied'), { code: 'EPERM' }); };
  const chrome = await f.start();
  f.exit(true);
  await chrome.stop();
  assert.deepEqual(f.calls, ['socket.close']);
  assert.equal(f.probes.length, 1);
  assert.match(messages.mock.calls.at(-1).arguments.join(' '), /permission denied/);
});

test('interruption stops only the detached group and removes its hooks', { skip: !posix }, async t => {
  const f = fake(t);
  f.onSignal = signal => { if (signal === 'SIGKILL') f.exit(); };
  const hooks = t.mock.method(process, 'prependOnceListener');
  const chrome = await f.start();
  const interrupt = hooks.mock.calls.find(c => c.arguments[0] === 'SIGTERM').arguments[1];
  interrupt(); // Invoke only the Chrome hook. Never emit a process signal.
  await chrome.stop();
  assert.deepEqual(f.calls, ['SIGKILL', 'socket.close']);
  for (const event of ['exit', 'SIGTERM', 'SIGINT', 'SIGHUP']) {
    assert.ok(!process.listeners(event).includes(interrupt));
  }
});

test('failed connection cleans up the launched tree and preserves the startup error', async t => {
  const f = fake(t);
  f.failConnect = true;
  f.onSignal = signal => { if (signal === 'SIGTERM') f.exit(); };
  await assert.rejects(f.start(), /cannot connect/);
  assert.deepEqual(f.calls, [posix ? 'SIGTERM' : ['taskkill', '/PID', String(pid), '/T', '/F']]);
});

test('failed setup and spawn never signal anything and always release the lock', async t => {
  const f = fake(t);
  await assert.rejects(startChrome({ chrome: dir, prefix: 'bad\0profile' }), /null bytes/);
  assert.equal(existsSync(lock), false);
  f.throwOnSpawn = true;
  await assert.rejects(f.start(), /spawn threw/);
  assert.equal(existsSync(lock) || existsSync(f.profile), false);
  f.throwOnSpawn = false;
  f.failSpawn = true;
  await assert.rejects(f.start(), /spawn failed/);
  assert.deepEqual(f.probes, []);
  assert.deepEqual(f.calls, []);
});

test('invalid or unsafe child PIDs cannot be used for group signals', async t => {
  const f = fake(t);
  for (f.child.pid of [undefined, -1, 0, 1, process.pid]) {
    await assert.rejects(f.start(), /Invalid Chrome PID/);
    assert.equal(existsSync(lock) || existsSync(f.profile), false);
  }
  assert.deepEqual(f.probes, []);
  assert.deepEqual(f.calls, []);
});
