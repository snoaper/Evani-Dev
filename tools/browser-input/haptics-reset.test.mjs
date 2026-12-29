import {test} from "node:test";
import assert from "node:assert/strict";
import {resetHaptics, watchHapticResets} from "./haptics-reset.mjs";

function motor() {
  return {
    resets: 0, starts: 0,
    reset() { this.resets++; return Promise.resolve("complete"); },
    playEffect() { this.starts++; },
    pulse() { this.starts++; },
  };
}
function host(pads) {
  const page = Object.assign(new EventTarget(), {hidden: false});
  let reads = 0;
  const target = Object.assign(new EventTarget(), {
    navigator: {getGamepads() { ++reads; return pads; }}, document: page,
  });
  return {target,page,reads:()=>reads};
}
test("one request per distinct actuator including two controllers and a legacy surface", () => {
  const a = motor(), b = motor(), c = motor();
  const pad = {vibrationActuator:a,hapticActuators:[a,b]};
  assert.equal(resetHaptics([null,pad,pad,{hapticActuators:[b,c]}]),3);
  for (const m of [a,b,c]) {
    assert.equal(m.resets,1); assert.equal(m.starts,0);
  }
});
test("absent APIs, thrown accessors and rejected resets cannot block the next controller", async () => {
  const a = motor(), b = motor();
  const pad = {get vibrationActuator(){throw Error("gone");},hapticActuators:[a]};
  const bad = {reset(){throw Error("unplugged");}};
  const rejected = {reset(){return Promise.reject(Error("closed"));}};
  const missing = {get reset(){throw Error("gone");}};
  assert.equal(resetHaptics(),0);
  assert.equal(resetHaptics([{},pad,{hapticActuators:[bad,missing,rejected]}, {vibrationActuator:b}]),4);
  await new Promise(resolve=>setImmediate(resolve));
  assert.equal(a.resets,1);assert.equal(b.resets,1);assert.equal(a.starts+b.starts,0);
});
test("watcher is event driven, reset only and disposable", () => {
  const a=motor(),pad={vibrationActuator:a};
  const {target,page,reads}=host([pad]);
  assert.equal(reads(),0);
  const watcher=watchHapticResets(target);
  assert.equal(reads(),1);assert.equal(a.resets,1);
  target.dispatchEvent(Object.assign(new Event("gamepadconnected"),{gamepad:pad}));
  target.dispatchEvent(new Event("blur"));
  target.dispatchEvent(new Event("pagehide"));
  page.dispatchEvent(new Event("visibilitychange"));
  assert.equal(a.resets,4);
  page.hidden=true;page.dispatchEvent(new Event("visibilitychange"));
  assert.equal(watcher.stop(),1);assert.equal(a.resets,6);
  watcher.dispose();watcher.dispose();
  target.dispatchEvent(new Event("blur"));page.dispatchEvent(new Event("visibilitychange"));
  assert.equal(watcher.stop(),0);
  assert.equal(a.resets,7);assert.equal(reads(),7);assert.equal(a.starts,0);
});
test("disconnect handles a snapshot that has vanished or become inaccessible", () => {
  const a=motor(),pad={connected:false,vibrationActuator:a};
  const {target}=host([]);
  target.navigator.getGamepads=()=>{throw Error("unavailable");};
  const watcher=watchHapticResets(target);
  target.dispatchEvent(Object.assign(new Event("gamepaddisconnected"),{gamepad:pad}));
  watcher.dispose();
  assert.equal(a.resets,1);assert.equal(a.starts,0);
});
test("no implicit global watcher or polling",()=>{
  assert.throws(()=>watchHapticResets(),TypeError);
  const bare=new EventTarget();
  const guard=watchHapticResets(bare);
  assert.equal(guard.stop(),0);guard.dispose();
});
