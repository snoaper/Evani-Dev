// Pack a wasm-bindgen --target web sgrass build into a local WebGPU viewer.
// node tools/grass/lawn-viewer.mjs <binding-directory> <output.html>
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const [, , dir, output] = process.argv;
const docs = readFileSync(new URL("../../docs/LAWN_PRESETS.md", import.meta.url), "utf8");
const options = [...docs.matchAll(/^\| (\d+) \| (.*?) \|/gm)]
  .map(([, id, name]) => `<option value="${id}">${name}</option>`).join("");
const encode = path => readFileSync(join(dir, path)).toString("base64");
const js = readFileSync(join(dir, "evani-proc-field.js"), "utf8")
  .replace(/from '(\.\/snippets\/[^']+)'/g, (_, path) =>
    `from 'data:text/javascript;base64,${encode(path)}'`);
const wasm = encode("evani-proc-field_bg.wasm");
writeFileSync(output, `<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Evani · Grass study</title>
<style>
body{margin:0;background:#121913;color:white;font:16px system-ui;overflow:hidden}
#evani-canvas{display:block;width:100vw;height:100vh}
#evani-overlay,#evani-panel{display:none!important}
form{position:fixed;inset:auto 0 max(12px,env(safe-area-inset-bottom));z-index:100;margin:auto;display:grid;grid-template-columns:minmax(0,235px) minmax(0,178px) 108px auto;gap:10px;align-items:end;padding:12px;width:fit-content;max-width:calc(100% - 46px);border:1px solid #ffffff38;border-radius:16px;background:#111911f2}
form[hidden]{display:none}
label{min-width:0;font-size:13px;color:#d0e5c9;font-weight:600}
select,input,button{box-sizing:border-box;display:block;width:100%;height:42px;margin-top:4px;font:400 16px system-ui;color:white;background:#304133;border:0;padding:0 8px;border-radius:8px;color-scheme:dark}
input::placeholder{color:white}
button{cursor:pointer;background:transparent;border:1px solid #667a68;font-size:14px}
button:hover{background:#304133}
@media(max-width:680px){form{grid-template-columns:minmax(0,1fr) 95px;width:420px;gap:6px 10px}label:first-child{grid-column:1;grid-row:1}button{grid-column:2;grid-row:1}}
output{position:fixed;top:25%;width:100%;text-align:center;background:#121913cc;padding:12px 0}
</style>
<canvas id="evani-canvas"></canvas><output>Preparing grass…</output>
<form aria-label="Grass study">
<label><span id="family">Grass</span><select aria-label="Grass" name="lawn">${options}</select></label>
<label>Camera<select name="pitch"><option value="22">Across the grass</option><option value="5">Horizon</option><option value="45">Close view</option></select></label>
<label>Eye height (m)<input name="eye" type="number" min="0.3" max="5" step="any" inputmode="decimal" placeholder="Auto" title="0.3 to 5 metres. Clear for automatic height."></label>
<button type="button" aria-keyshortcuts="H" title="Press H or tap the grass to show controls again">Hide · H</button>
</form>
<script type="module">
const params=new URLSearchParams(location.search),form=document.querySelector('form'),status=document.querySelector('output');
const {lawn,pitch,eye}=form.elements;
const groups=new Map([[0,'Lawn and pasture'],[3,'Cool-season turf'],[8,'Warm-season turf'],[15,'Prairie'],[20,'Meadow'],[25,'Coastal and wetland']]);
let group;
for(const option of Array.from(lawn.options)){
 const label=groups.get(Number(option.value));
 if(label){
  group=document.createElement('optgroup');
  group.label=label;
  lawn.append(group);
 }
 group.append(option);
}
lawn.value=params.get('lawn')??'1';
if(lawn.selectedIndex===-1)lawn.value='0';
document.querySelector('#family').textContent=lawn.selectedOptions[0].parentElement.label;
const angle=Number(params.get('pitch')||4.85);
if(angle>=-30 && angle<=60){
 if(!Array.from(pitch.options).some(o=>o.value===String(angle)))pitch.add(new Option(angle+'°',angle));
 pitch.value=String(angle);
}
const height=Number(params.get('eye'));
if(height>=0.3 && height<=5)eye.value=String(height);
function apply(){
 if(!form.reportValidity())return;
 const next=new URLSearchParams(new FormData(form));
 if(!eye.value)next.delete('eye');
 if(next.toString()!==params.toString())location.search=next;
}
form.onchange=apply;
form.onsubmit=e=>{e.preventDefault();apply()};
form.querySelector('button').onclick=()=>{form.hidden=true};
document.querySelector('canvas').addEventListener('click',()=>{form.hidden=false});
window.addEventListener('keydown',e=>{
 if(e.key.toLowerCase()!=='h'||e.metaKey||e.ctrlKey||e.altKey||e.repeat)return;
 e.preventDefault();
 form.hidden=!form.hidden;
});
if(!params.has('lawn')){
 params.set('lawn','1');
 if(!params.has('pitch'))params.set('pitch','22');
 location.replace('?'+params);
}
else try{
 if(!navigator.gpu||!await navigator.gpu.requestAdapter())throw Error('Open in a WebGPU-enabled browser or use the still atlas.');
 const {default:init}=await import('data:text/javascript;base64,${Buffer.from(js).toString("base64")}');
 const bytes=Uint8Array.from(atob('${wasm}'),c=>c.charCodeAt(0));
 await init({module_or_path:bytes});
 status.hidden=true;
}catch(e){status.textContent=e.message}
</script></html>`);
