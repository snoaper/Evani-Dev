// Node 22.2+ • Run "node bake.mjs" to rebuild, or "node bake.mjs --check"
// to compare the committed textures byte for byte without rewriting them.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { crc32, inflateSync } from 'node:zlib'
import assert from 'node:assert/strict'
import { mineralDetail } from './mineral-detail.mjs'
import { field } from '../surfaces/field.mjs'

const folder = new URL('./textures/', import.meta.url)
const checking = process.argv.includes('--check')
if (!checking) mkdirSync(folder, { recursive: true })
let bytes = 0
let count = 0

function uint32(value) {
  const b = Buffer.alloc(4)
  b.writeUInt32BE(value)
  return b
}

function chunk(name, payload) {
  const body = Buffer.concat([Buffer.from(name, 'ascii'), payload])
  return Buffer.concat([uint32(payload.length), body, uint32(crc32(body))])
}

// Use fixed-size stored DEFLATE blocks for identical PNGs across zlib versions.
function stored(raw) {
  const parts = [Buffer.from([0x78, 0x01])]
  for (let i = 0; i < raw.length; i += 65535) {
    const data = raw.subarray(i, i + 65535)
    const header = Buffer.alloc(5)
    header[0] = Number(i + data.length === raw.length)
    header.writeUInt16LE(data.length, 1)
    header.writeUInt16LE(65535 - data.length, 3)
    parts.push(header, data)
  }
  let a = 1, b = 0
  for (const v of raw) {
    a = (a + v) % 65521
    b = (b + a) % 65521
  }
  parts.push(uint32(b * 65536 + a))
  return Buffer.concat(parts)
}

function save(name, size, type, depth, pixels, srgb = false) {
  const stride = size * ({0: 1, 2: 3, 6: 4})[type] * depth / 8
  assert.equal(pixels.length, size * stride)
  const rows = Buffer.alloc(size * (stride + 1))
  for (let y = 0; y < size; y++)
    rows.set(pixels.subarray(y * stride, (y + 1) * stride), y * (stride + 1) + 1)
  const stream = stored(rows)
  assert.deepEqual(inflateSync(stream), rows)
  const header = Buffer.concat([uint32(size), uint32(size), Buffer.from([depth, type, 0, 0, 0])])
  const file = Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    chunk('IHDR', header),
    srgb ? chunk('sRGB', Buffer.of(0)) : chunk('gAMA', uint32(100000)),
    chunk('IDAT', stream),
    chunk('IEND', Buffer.alloc(0))
  ])
  const path = new URL(name + '.png', folder)
  if (!checking) writeFileSync(path, file)
  assert.deepEqual(readFileSync(path), file, name)
  bytes += file.length
  count++
}

// Positive green points up in UV space. Wrap all neighbours at the tile boundary.
const seed = 3417141
const n = 256
for (const kind of ['asphalt', 'brick', 'grass', 'ocean', 'soil']) {
  const { albedo, height } = field(kind, seed, n)
  const colour = Buffer.alloc(3 * n * n)
  const normal = Buffer.alloc(3 * n * n)
  const relief = Buffer.alloc(2 * n * n)
  const sample = (x, y) => height[((y + n) % n) * n + (x + n) % n]
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
    const p = y * n + x
    const dx = sample(x - 1, y) - sample(x + 1, y)
    const dy = sample(x, y + 1) - sample(x, y - 1)
    const scale = 127.5 / Math.sqrt(1 + dx * dx + dy * dy)
    colour.set(albedo.subarray(4 * p, 4 * p + 3), 3 * p)
    normal[3 * p] = Math.round(127.5 + dx * scale)
    normal[3 * p + 1] = Math.round(127.5 + dy * scale)
    normal[3 * p + 2] = Math.round(127.5 + scale)
    relief.writeUInt16BE(Math.round(height[p] * 65535), 2 * p)
  }
  save(kind + '-albedo', n, 2, 8, colour, true)
  save(kind + '-normal-gl', n, 2, 8, normal)
  save(kind + '-height', n, 0, 16, relief)
}

// RG gradient, B mineral deposit and A pitting. Load without premultiplication.
save('mineral-detail', 512, 6, 8, mineralDetail(seed, 512))
console.log(checking ? 'Verified' : 'Wrote', count, 'textures,', bytes, 'bytes')
