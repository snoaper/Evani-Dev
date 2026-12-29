// Specialize before reflection: inactive declarations must not cost a vertex
// location, a texture binding or space in the dynamic uniform arena. Shader
// expressions are parsed as data, never evaluated as JavaScript.
const identifier=/[A-Za-z_]\w*/g
const operators=[
 ['||'],['&&'],['|'],['^'],['&'],['==','!='],['<','<=','>','>='],['<<','>>'],['+','-'],['*','/','%']
]
const priority=new Map(operators.flatMap((group,i)=>group.map(k=>[k,i+1])))
function apply(k,a,b){
 switch(k){
 case '||':return +(!!a||!!b)
 case '&&':return +(!!a&&!!b)
 case '|':return a|b
 case '^':return a^b
 case '&':return a&b
 case '==':return +(a===b)
 case '!=':return +(a!==b)
 case '<':return +(a<b)
 case '>':return +(a>b)
 case '<=':return +(a<=b)
 case '>=':return +(a>=b)
 case '<<':return a<<b
 case '>>':return a>>b
 case '+':return a+b
 case '-':return a-b
 case '*':return a*b
 case '/':return Math.trunc(a/b)
 case '%':return a%b
 }
}
export function integer(source,names=null){
 const tokens=source.match(/0[xX][\da-fA-F]+[uU]?|\d+[uU]?|[a-zA-Z_]\w*|\|\||&&|<<|>>|==|!=|<=|>=|\S/g)??[]
 let pos=0
 function invalid(){throw Error('Invalid constant expression: '+source)}
 function read(min){
  const k=tokens[pos++]
  let a
  if(k==='('){
   a=read(0)
   if(tokens[pos++]!==')')invalid()
  }else if(k==='!')a=+!read(11)
  else if(k==='~')a=~read(11)
  else if(k==='-')a=-read(11)
  else if(k==='+')a=read(11)
  else if(k&&/^\d/.test(k))a=Number(k.replace(/[uU]$/,''))
  else if(k&&/^[a-zA-Z_]/.test(k))a=names?(names.get(k)??invalid()):0
  else invalid()
  while(priority.get(tokens[pos])>=min){
   const op=tokens[pos++]
   a=apply(op,a,read(priority.get(op)+1))
  }
  return a
 }
 const result=read(0)
 if(pos!==tokens.length||!Number.isSafeInteger(result))invalid()
 return result
}

// Expand a whole section rather than separate lines: a macro call can
// contain nested constructors, array indices and line breaks.
function argumentsAt(text,cursor){
 const args=[]
 let depth=0,start=cursor+1
 for(let i=start;i<text.length;i++){
  const c=text[i]
  if(!depth&&(c===','||c===')')){
   const arg=text.slice(start,i).trim()
   if(arg||args.length)args.push(arg)
   if(c===')')return {args,end:i+1}
   start=i+1
  }else if(c==='('||c==='[')depth++
  else if(c===')'||c===']')depth--
 }
 throw Error('Unclosed material macro argument list')
}

function expand(text,defs,disabled=null,depth=0){
 if(!defs.size||!text)return text
 if(depth>64)throw Error('Material macro expansion too deep')
 const tokens=/\b[A-Za-z_]\w*/g
 let cursor=0,out='',m
 while((m=tokens.exec(text))){
  const name=m[0],def=defs.get(name)
  if(!def||disabled?.has(name))continue
  let body=def.body
  if(def.params){
   let i=tokens.lastIndex
   while(i<text.length&&/\s/.test(text[i]))i++
   if(text[i]!=='(')continue
   const {args,end}=argumentsAt(text,i)
   if(args.length!==def.params.length)throw Error('Wrong argument count for material macro '+name)
   const values=new Map(def.params.map((p,j)=>[p,expand(args[j],defs,disabled,depth+1)]))
   body=body.replace(identifier,term=>values.get(term)??term)
   tokens.lastIndex=end
  }
  disabled??=new Set()
  disabled.add(name)
  // Spaces preserve token boundaries for adjacent +, -, and number tokens.
  out+=text.slice(cursor,m.index)+' '+expand(body,defs,disabled,depth+1)+' '
  disabled.delete(name)
  if(out.length>4194304)throw Error('Material macro expansion too large')
  cursor=tokens.lastIndex
 }
 return cursor?out+text.slice(cursor):text
}
function condition(text,defs){
 const expr=text.replace(/\bdefined\s*(?:\(\s*(\w+)\s*\)|(\w+))/g,(_,a,b)=>defs.has(a??b)?'1':'0')
 return integer(expand(expr,defs))!==0
}
// An opt-in hint for short, fixed shader loops. The author promises that
// the induction variable is read-only. Expand only the canonical local
// counter form, after conditionals and macro bounds have been resolved.
// In particular, never transform a break or continue into a jump across
// another loop. Retain the source unchanged for unsupported loop shapes.
const unrollMark='\0evani-unroll\0'
function shortLoops(text){
 const chunks=[]
 let start=0,marker,budget=32768
 while((marker=text.indexOf(unrollMark,start))!==-1){
  chunks.push(text.slice(start,marker))
  start=marker+unrollMark.length
  const head=/^\s*for\s*\(\s*int\s+([A-Za-z_]\w*)\s*=\s*0\s*;\s*\1\s*<\s*([1-8])\s*;\s*(?:\1\s*\+\+|\+\+\s*\1)\s*\)\s*\{/.exec(text.slice(start))
  if(!head)continue
  const [,counter,count]=head,begin=start+head[0].length
  let end=begin,depth=1
  while(end<text.length&&depth){
   if(text[end]==='{')depth++
   if(text[end]==='}')depth--
   end++
  }
  const body=text.slice(begin,end-1)
  if(depth||body.includes(unrollMark)||/\b(?:break|continue)\b/.test(body)||body.length*count>budget)continue
  budget-=body.length*count
  // Nested scopes let each iteration declare the same temporaries, even
  // when a local in the original body shadows the induction variable.
  // Some translators lower a local GLSL const to a mutable WGSL variable.
  // Preserve direct array indices as literals so drivers need no dynamic
  // bounds check. Leave possible local declarations or comma declarators
  // alone. Everything except a bare subscript uses the local counter.
  const index=body.includes('[')&&!new RegExp('(?:\\b[A-Za-z_]\\w*\\s+|[,\\]]\\s*)'+counter+'\\b').test(body)?
   new RegExp('\\[\\s*'+counter+'\\s*\\]','g'):null
  chunks.push('{\n')
  for(let n=0;n<count;n++){
   const code=index?body.replace(index,'['+n+']'):body
   chunks.push('{const int '+counter+'='+n+';{'+code+'}}\n')
  }
  chunks.push('}\n')
  start=end
 }
 return chunks.join('')+text.slice(start)
}
export function specialize(source,flags){
 const defs=new Map(),result=[],levels=[]
 for(const [name,value] of Object.entries(flags??{})){
  if(value!==false&&value!=null)defs.set(name,{body:value===true?'1':String(value)})
 }
 let on=true
 if(source.includes('\\'))source=source.replace(/\\\r?\n/g,'')
 const code=source.replace(/\/\*[\s\S]*?\*\/|\/\/[^\n]*/g,' ')
 const commands=/^[ \t]*#[ \t]*(\w+)[ \t]*([^\n\r]*)/gm
 let cursor=0
 for(const m of code.matchAll(commands)){
  if(on)result.push(expand(code.slice(cursor,m.index),defs))
  cursor=m.index+m[0].length
  const key=m[1],arg=m[2].trim()
  if(key==='if'||key==='ifdef'||key==='ifndef'){
   const active=on&&(key==='if'?condition(arg,defs):defs.has(arg)===(key==='ifdef'))
   levels.push({parent:on,hit:active});on=active
  }else if(key==='elif'||key==='else'){
   const last=levels.at(-1)
   if(!last||last.closed)throw Error('Unexpected '+key)
   on=last.parent&&!last.hit&&(key==='else'||condition(arg,defs))
   last.hit||=on;last.closed=key==='else'
  }else if(key==='endif'){
   if(!levels.length)throw Error('Unexpected endif')
   on=levels.pop().parent
  }else if(on&&key==='define'){
   const def=/^(\w+)(?:\(([^()]*)\))?(.*)$/.exec(arg)
   if(!def)throw Error('Invalid material macro '+arg)
   const [,name,params,body]=def
   defs.set(name,{params:params==null?null:params.split(',').map(p=>p.trim()).filter(Boolean),body:body.trim()})
  }else if(on&&key==='undef')defs.delete(arg)
  else if(on&&key==='pragma'&&/^evani\s+unroll$/.test(arg))result.push(unrollMark)
  else if(on&&key==='error')throw Error('Material error: '+arg)
  else if(on&&key==='include')throw Error('Unresolved material layer '+arg)
 }
 if(levels.length)throw Error('Unclosed material condition')
 result.push(expand(code.slice(cursor),defs))
 const text=result.join('').replace(/\bprecision\s+\w+\s+\w+\s*;/g,'').replace(/\b(?:highp|mediump|lowp)\s+/g,'')
 return text.includes(unrollMark)?shortLoops(text):text
}

// Shared layer libraries provide helpers for many materials. Remove only
// wholly unreachable definitions and keep every overload of a live name.
// Besides reducing compilation latency this prevents unused noise, shadow
// and reflection helpers from occupying scarce mobile texture bindings.
function reachable(text){
 const headers=/\b\w+\s+(\w+)\s*\([^;{}()]*\)\s*\{/g
 const defs=new Map(),parts=[],work=['main']
 const calls=/\b(\w+)\s*\(/g
 let cursor=0,m,forward=false
 function globals(src){
  // GLSL prototypes allocate handles before their dependencies exist in
  // Naga. Where prototypes are present, emit the definitions in call order.
  const head=src.replace(/\b\w+\s+\w+\s*\([^;{}()]*\)\s*;/g,()=>{forward=true;return ''})
  for(const c of head.matchAll(calls))work.push(c[1])
  return head
 }
 while((m=headers.exec(text))){
  // Skip flow-control keywords in case a malformed declaration slipped by.
  if(m[1]==='if'||m[1]==='for'||m[1]==='while'||m[1]==='switch')continue
  let i=headers.lastIndex,depth=1
  for(;i<text.length&&depth;i++){
   if(text[i]==='{')depth++
   if(text[i]==='}')depth--
  }
  if(depth)return text
  headers.lastIndex=i
  const head=globals(text.slice(cursor,m.index)),body=text.slice(m.index,i)
  const name=m[1]
  parts.push({name,head,body})
  if(!defs.has(name))defs.set(name,[])
  defs.get(name).push(body)
  cursor=i
 }
 if(!defs.has('main'))return text
 const tail=globals(text.slice(cursor)),live=new Set(),sorted=[]
 function visit(name){
  if(live.has(name)||!defs.has(name))return
  live.add(name)
  for(const body of defs.get(name)){
   for(const c of body.matchAll(calls))visit(c[1])
   if(forward)sorted.push(body)
  }
 }
 for(const name of work)visit(name)
 if(forward)return parts.map(part=>part.head).join('\n')+tail+'\n'+sorted.join('\n')
 return parts.map(({name,head,body})=>live.has(name)?head+body:head).join('')+tail
}

// WGSL has no outerProduct intrinsic. A GLSL matrix stores the first
// argument multiplied by each component of the second, column by column.
function outerProducts(){
 let result=''
 for(let cols=2;cols<=4;cols++)for(let rows=2;rows<=4;rows++){
  const type='mat'+cols+'x'+rows
  const values=Array.from({length:cols},(_,i)=>'a*b['+i+']')
  result+=type+' evOuter(vec'+rows+' a,vec'+cols+' b){return '+type+'('+values.join(',')+');}\n'
 }
 return result
}
// Constant bitcasts in a lookup table must be resolved before translation.
// Nine significant decimal digits round-trip a finite binary32 value.
function constantFloats(source){
 const data=new DataView(new ArrayBuffer(4))
 function decimal(bits){
  data.setUint32(0,Number(bits.trim().replace(/[uU]$/,'')))
  const n=data.getFloat32(0)
  if(!Number.isFinite(n))throw Error('Non-finite material constant')
  return Object.is(n,-0)?'-0.0':n.toPrecision(9)
 }
 return source.replace(/\buintBitsToFloat\s*\(\s*(?:uvec([234])\s*\(\s*([\d,uU\s]+)\s*\)|(\d+[uU]))\s*\)/g,
  (_,n,values,scalar)=>scalar?decimal(scalar):'vec'+n+'('+values.split(',').map(decimal).join(',')+')')
}
export function normalize(source,flags){
 let s=reachable(specialize(source,flags))
 // Function parameters are "in" by default. Some frontends accept only one
 // of the two equivalent qualifiers on read-only parameters.
 if(s.includes('const'))s=s.replace(/\b(?:const\s+in|in\s+const)\b/g,'const')
 // GLSL promotes scalar integer divisors of vector remainders. Make
 // that conversion explicit where the divisor is a literal.
 if(s.includes('%'))s=s.replace(/\b([iu]vec[234])\s*\(([^;()]*)\)\s*%\s*(\d+[uU]?)\b/g,'$1($2)%$1($3)')
 if(/\bouterProduct\s*\(/.test(s))s=outerProducts()+s.replace(/\bouterProduct\b/g,'evOuter')
 return s.includes('uintBitsToFloat')?constantFloats(s):s
}
