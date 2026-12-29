// Pipelines compile side by side instead of one after the other, which was most
// of the wait before the first start. compile() returns a holder at once. Its
// "now" is the pipeline as soon as compiled() has resolved.
let jobs=[];
export function compile(device,desc){
 const holder={now:null};
 const made=desc.compute?device.createComputePipelineAsync(desc):device.createRenderPipelineAsync(desc);
 jobs.push(made.then(pipeline=>{holder.now=pipeline}));
 return holder;
}
// Rejects with the first error, so a faulty shader still stops the start.
export function compiled(){
 const all=Promise.all(jobs);
 jobs=[];
 return all;
}
