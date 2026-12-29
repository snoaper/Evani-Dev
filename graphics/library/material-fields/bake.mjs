// Linear RGBA data maps. Decode without sRGB conversion or alpha premultiplication.
// Run with Node 22.2+ and pass --check to verify without replacing the assets.
import {worldSheets} from './world-sheets.mjs'
import {packed} from './armour-field.mjs'
import {crc32,deflateSync} from 'node:zlib'
import {readFileSync,writeFileSync} from 'node:fs'
import assert from 'node:assert/strict'

function uint(n) {
  const out=Buffer.alloc(4)
  out.writeUInt32BE(n)
  return out
}
function chunk(name,data) {
  const part=Buffer.concat([Buffer.from(name),data])
  return Buffer.concat([uint(data.length),part,uint(crc32(part))])
}
function save(name,size,data) {
  assert.equal(data.length,size*size*4)
  const row=size*4,raw=Buffer.alloc((row+1)*size)
  for(let i=0;i<size;i++) raw.set(data.subarray(row*i,row*(i+1)),(row+1)*i+1)
  const header=Buffer.concat([uint(size),uint(size),Buffer.from([8,6,0,0,0])])
  const png=Buffer.concat([
    Buffer.from([137,80,78,71,13,10,26,10]),
    chunk('IHDR',header),
    chunk('IDAT',deflateSync(raw,{level:9})),
    chunk('IEND',Buffer.alloc(0))
  ])
  const url=new URL('./'+name+'.png',import.meta.url)
  if(process.argv.includes('--check'))assert.deepEqual(readFileSync(url),png)
  else writeFileSync(url,png)
}
const names=['lime','stone','wood','steel','bark','grit','glass','cloth','clay','leaf']
const size=256, mapBytes=size*size*4, maps=worldSheets(size)
assert.equal(maps.length,mapBytes*names.length)
// The world generator writes four planes per material. PNG uses interleaved pixels.
names.forEach((name,i)=>{
  const count=size*size, rgba=Buffer.alloc(mapBytes)
  for(let c=0;c<4;c++)for(let j=0;j<count;j++)rgba[4*j+c]=maps[i*mapBytes+c*count+j]
  save(name+'-relief',size,rgba)
})
save('armour-field',512,packed)
