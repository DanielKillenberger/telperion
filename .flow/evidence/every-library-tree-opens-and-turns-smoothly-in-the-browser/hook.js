// Injected before the page: times every pass, counts what every draw drew, and switches draws off.
(()=>{ const C=window.__cfg||{}; const P=window.__probe={frames:[],bufs:[],lost:null,log:[],peakBuf:0,maxOne:0,live:0};
if(!self.GPUDevice) return;
const lab=new WeakMap; const skip=C.skip?new RegExp(C.skip):null; const skipPass=C.skipPass?new RegExp(C.skipPass):null;
const rd=GPUAdapter.prototype.requestDevice;
GPUAdapter.prototype.requestDevice=async function(d={}){const f=new Set(d.requiredFeatures||[]);P.adapterFeatures=[...this.features];if(C.time!==false&&this.features.has('timestamp-query'))f.add('timestamp-query');d={...d,requiredFeatures:[...f]};
 const dev=await rd.call(this,d);P.limits={maxBufferSize:dev.limits.maxBufferSize,maxStorage:dev.limits.maxStorageBufferBindingSize};P.dev=dev;
 dev.lost.then(i=>{P.lost={reason:i.reason,message:i.message,at:performance.now()}});dev.addEventListener('uncapturederror',e=>P.log.push(e.error.message.slice(0,300)));return dev};
const D=GPUDevice.prototype;
const cb=D.createBuffer;const sz=new WeakMap;D.createBuffer=function(d){if(!(d.usage&(GPUBufferUsage.MAP_READ|GPUBufferUsage.MAP_WRITE)))d={...d,usage:d.usage|GPUBufferUsage.COPY_SRC};const b=cb.call(this,d);sz.set(b,d.size);P.live+=d.size;P.peakBuf=Math.max(P.peakBuf,P.live);P.maxOne=Math.max(P.maxOne,d.size);P.bufs.push([d.label||'',d.size]);return b};
const bd=GPUBuffer.prototype.destroy;GPUBuffer.prototype.destroy=function(){if(sz.has(this)){P.live-=sz.get(this);sz.delete(this)}return bd.call(this)};
const sm=D.createShaderModule;D.createShaderModule=function(d){let code=d.code;for(const [a,b,only] of C.wgsl||[]){if(!only||new RegExp(only).test(d.label||'')){const n=code.split(a).join(b);if(n!==code){P.log.push('patched '+d.label);code=n}}}if(C.dump)(P.src??={})[d.label]=code;return sm.call(this,{...d,code})};
for(const k of ['createRenderPipeline','createRenderPipelineAsync','createComputePipeline','createComputePipelineAsync']){const o=D[k];D[k]=function(d){const r=o.call(this,d);if(r.then)return r.then(p=>{lab.set(p,d.label||'');return p});lab.set(r,d.label||'');return r}}
let cur=null; const N=64;
function frame(dev){if(!cur){cur={t:performance.now(),passes:[],draws:[],dev};if(P.timing!==false&&dev.features.has('timestamp-query')&&P.pool!==undefined?P.pool.length:dev.features.has('timestamp-query')){cur.q=(P.pool??=[]).pop()||dev.createQuerySet({type:'timestamp',count:2*N})}}return cur}
const ce=D.createCommandEncoder;const devOf=new WeakMap;D.createCommandEncoder=function(d){const e=ce.call(this,d);devOf.set(e,this);return e};
const E=GPUCommandEncoder.prototype;const pinfo=new WeakMap;
for(const k of ['beginRenderPass','beginComputePass']){const o=E[k];E[k]=function(d={}){const f=frame(devOf.get(this));const i=f.passes.length;const inf={label:(d.label||k),kind:k,draws:0};f.passes.push(inf);
 if(f.q&&i<N&&!d.timestampWrites)d={...d,timestampWrites:{querySet:f.q,beginningOfPassWriteIndex:2*i,endOfPassWriteIndex:2*i+1}};
 const p=o.call(this,d);pinfo.set(p,{f,inf,pipe:'',pi:i});return p}}
const R=GPURenderPassEncoder.prototype;const sp=R.setPipeline;R.setPipeline=function(p){const s=pinfo.get(this);if(s)s.pipe=lab.get(p)||'';return sp.call(this,p)};
const wl=new WeakMap;const cb2=D.createBuffer;D.createBuffer=function(d){const b=cb2.call(this,d);wl.set(b,d.label||'');return b};
const wb=GPUQueue.prototype.writeBuffer;GPUQueue.prototype.writeBuffer=function(b,o,data,a=0,n){const l=wl.get(b);if(l==='foliage level deviations'||l==='foliage indirect arguments'||l==='selection'){const u=data.buffer?new Uint8Array(data.buffer,data.byteOffset+a*(data.BYTES_PER_ELEMENT||1),n===undefined?undefined:n*(data.BYTES_PER_ELEMENT||1)):new Uint8Array(data,a,n);const c=u.slice();const m=(P.ladder??=new Map);const e=m.get(b)||{l};e.f=[...new Float32Array(c.buffer)];e.u=[...new Uint32Array(c.buffer)];m.set(b,e)}return wb.call(this,b,o,data,a,n)};
const no=s=>s&&((skip&&skip.test(s.pipe))||(skipPass&&skipPass.test(s.inf.label)));
const di=R.drawIndexedIndirect;R.drawIndexedIndirect=function(b,o){const s=pinfo.get(this);if(no(s))return;if(s)s.f.draws.push({pass:s.pi,pipe:s.pipe,b,o});return di.call(this,b,o)};
const dd=R.drawIndirect;R.drawIndirect=function(b,o){const s=pinfo.get(this);if(no(s))return;if(s)s.f.draws.push({pass:s.pi,pipe:s.pipe,b,o,flat:1});return dd.call(this,b,o)};
const dx=R.drawIndexed;R.drawIndexed=function(n,i=1,...a){const s=pinfo.get(this);if(no(s))return;if(s)s.f.draws.push({pass:s.pi,pipe:s.pipe,n,i});return dx.call(this,n,i,...a)};
const dr=R.draw;R.draw=function(n,i=1,...a){const s=pinfo.get(this);if(no(s))return;if(s)s.f.draws.push({pass:s.pi,pipe:s.pipe,n,i});return dr.call(this,n,i,...a)};
const su=GPUQueue.prototype.submit;GPUQueue.prototype.submit=function(c){const f=cur;cur=null;const t=performance.now();
 if(f&&f.dev&&P.dev===f.dev&&f.passes.length){const ind=f.draws.filter(d=>d.b);const size=2*N*8+Math.max(1,ind.length)*20;const e=ce.call(f.dev,{label:'probe'});
  const res=cb.call(f.dev,{size:2*N*8,usage:GPUBufferUsage.QUERY_RESOLVE|GPUBufferUsage.COPY_SRC});const rb=cb.call(f.dev,{size,usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ});
  const n=Math.min(N,f.passes.length);if(f.q){e.resolveQuerySet(f.q,0,2*n,res,0);e.copyBufferToBuffer(res,0,rb,0,2*n*8)}
  ind.forEach((d,i)=>e.copyBufferToBuffer(d.b,d.o,rb,2*N*8+i*20,d.flat?16:20));
  const r=su.call(this,[...c,e.finish()]);const rec={sub:t,done:null,rec:!!window.rec,passes:null,draws:null};P.frames.push(rec);
  this.onSubmittedWorkDone().then(()=>{rec.done=performance.now()});
  rb.mapAsync(GPUMapMode.READ).then(()=>{const a=rb.getMappedRange();const q=new BigUint64Array(a,0,2*N);const w=new Uint32Array(a,2*N*8);
   rec.passes=f.passes.map((p,i)=>({label:p.label,ms:f.q&&i<N?Number(q[2*i+1]-q[2*i])/1e6:null,a:f.q&&i<N?Number(q[2*i]-q[0])/1e6:null}));
   ind.forEach((d,i)=>{d.n=w[i*5];d.i=w[i*5+1]});rec.draws=f.draws.map(d=>({pass:f.passes[d.pass].label,pipe:d.pipe,n:d.n,i:d.i}));rb.unmap();rb.destroy();res.destroy();if(f.q)P.pool.push(f.q)}).catch(()=>{});
  return r}
 return su.call(this,c)};
})();
