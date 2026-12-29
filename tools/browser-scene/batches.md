# Scheduling instances with several primitives

Import [batches.mjs](batches.mjs) only in hosts that submit explicit instance matrices. The module has no dependencies, startup work, renderer or scene graph. Omit the import and keep the existing draw path to turn it off.

An object can have several parts with different transforms and draw bindings. A placement must position every part in the same instance slot. This planner returns one independent matrix stream per part, in input order, even if two parts have the same key. The renderer’s [automatic batching](../../crates/evani-render/web/auto-batch.mjs) operates later on eligible adjacent draw rows.

## Adapt an existing host

Keep the host’s ordered array of records, each with an `offset` and its original draw handle. Replace only the placement loop and the range calculation. The following adapter lets callers keep their `place(index, transform)` and `finish(count)` calls. The host supplies `submit` and retains its existing cleanup.

```js
import { createInstanceBatches } from "./batches.mjs";

function schedule(parts, capacity, submit) {
  const plan = createInstanceBatches({ parts, capacity });
  return {
    capacity,
    place: plan.place,
    finish(count) {
      const frame = plan.finish(count);
      for (const { part, matrices } of frame.batches) {
        submit(part, matrices, frame.elementCount, count, frame.visible);
      }
    },
    dispose: plan.dispose,
  };
}
```

- Supply a **static offset** from each primitive’s local space into the coordinate system being placed. Preserve nested transforms. For a detached source with its root transform included, use the evaluated world matrix of the part. For an attached source, remove the enclosing transform once before passing the offset. Express the placement in the destination parent’s local coordinates.
- Inputs are column-major arrays of 16 finite numbers or matrices with those `elements`. Offsets are copied at creation. Placement matrices may be reused immediately. The product is `placement × offset`, rounded to float32 for upload. Zero scale is valid. The host decides whether its renderer supports reflected transforms.
- Pass one record per independently submitted draw. All fields except `offset` are opaque. The host retains material groups, resource identity, static pose policy, bounds and culling. Keep animated or independently moving parts on their existing draw path.
- In `submit`, set the active count and visibility even at zero. For a nonempty draw, copy or upload `matrices` from element 0 through `elementCount` exclusive. Replace the previous dirty range with this prefix. A byte-based upload uses `elementCount * 4`. Each stream reuses its storage. Consume it before further placements. Do not modify or transfer its buffer.
- Slots may be written in any order. Repeated writes replace a whole slot. `finish(count)` requires every slot below `count` to have been written at least once. Smaller counts hide trailing slots while retaining their transforms. `finish(0)` hides every part and requests zero elements. Use a new planner when the roster or capacity changes.
- Capacity is a nonnegative integer. Out-of-range slots, incomplete prefixes and invalid matrices throw. A float32 overflow in any part leaves the whole placement unchanged. Matrix streams occupy `64 × capacity × parts.length` bytes plus one byte per slot and fixed scratch per part.
- Drop any retained frames and call `dispose()` at teardown. It releases the planner’s references, is safe to repeat and never follows host handles. The host releases its own draw resources. Later calls to `place` or `finish` throw.

Run `node --test --test-concurrency=1 tools/browser-scene/batches.test.mjs` from the engine root. The tests exercise a standalone import, independent streams, agreement with Evani’s matrix math, partial updates, hiding, invalid inputs and teardown. They require no graphics device.
