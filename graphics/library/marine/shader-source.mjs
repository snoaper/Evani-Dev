// An esbuild-compatible source loader for the archived marine shader modules.
// The historical sky shader uses a spelling now reserved in WGSL.
// Keep its source intact and normalize the four code tokens at import time.
import { readFile } from 'node:fs/promises';

export function oceanWGSL(source) {
  return source.replace(/\blet where=/g, 'let grainWeight=')
    .replace(/\*where,/g, '*grainWeight,')
    .replace(/,where\);/g, ',grainWeight);');
}

export const oceanShaderPlugin = {
  name: 'marine-shader-source',
  setup(build) {
    build.onLoad({filter: /\.wgsl$/}, async ({path}) => {
      const original = await readFile(path, 'utf8');
      return {contents: /[/\\]sky\.wgsl$/.test(path) ? oceanWGSL(original) : original, loader: 'text'};
    });
  }
};
