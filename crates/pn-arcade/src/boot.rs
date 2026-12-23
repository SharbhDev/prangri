//! Build-time generator for `boot.js` keeping Rust and JS ABI offsets single-source.

use crate::protocol::{ARCADE_ABI_VERSION, ARCADE_MAGIC, ArcadeHeader, HEADER_SIZE};
use core::mem::offset_of;

/// Hard gzip budget for emitted `boot.js` (`4 KiB`).
pub const BOOT_JS_GZIP_HARD_CAP: usize = 4_096;

/// Render the minimal WebGL2 bootstrap JS module from Rust layout constants.
pub fn render_boot_js() -> String {
    let om = offset_of!(ArcadeHeader, magic);
    let ov = offset_of!(ArcadeHeader, abi_version);
    let oc = offset_of!(ArcadeHeader, cmd_bytes);
    let oa = offset_of!(ArcadeHeader, audio_event_count);
    let oh = offset_of!(ArcadeHeader, hud_offset);
    let ol = offset_of!(ArcadeHeader, hud_bytes);

    format!(
        r#"const MG={ARCADE_MAGIC},AB={ARCADE_ABI_VERSION},HD={HEADER_SIZE},OM={om},OV={ov},OC={oc},OA={oa},OH={oh},OL={ol};
const D=document,W=window,$=i=>D.getElementById(i),R=$("arcade-root"),S=D.querySelector('script[data-wasm-url]'),GM=Number(S?.dataset.gameId)||1;
if(R&&S){{
const C=$("arcade-canvas"),elStr=$("arcade-streak"),elGr=$("arcade-grade"),elRu=$("arcade-rule"),a=k=>$("arcade-"+k);
const day=Math.floor(Date.now()/864e5),dec=new TextDecoder(),on=(e,v,f,o)=>e?.addEventListener(v,f,o),cl=(e,f)=>on(e,"click",f),tx=(e,v)=>{{if(e)e.textContent=v;}},tg=(k,v)=>R.classList.toggle(k,!!v),qa=s=>R.querySelectorAll(s),rf=requestAnimationFrame,mx=Math.max,mn=Math.min,GP=()=>navigator.getGamepads?.()[0];
let ex=null,gl=null,prog=null,U={{}},M=[],ac=null,raf=0,last=0,cls=false,pd=0,lc=255,pr=255,op=0,sum="",tx0=0;
if(W.matchMedia?.("(prefers-reduced-motion:reduce)").matches)op|=1;
const dv=()=>new DataView(ex.memory.buffer),go=()=>{{last=performance.now();raf=rf(frame);}},rst=()=>{{audio();op|=8;if(!raf&&ex)go();}};
const setC=v=>{{cls=v;tg("arcade-active",!v);if(v&&raf){{cancelAnimationFrame(raf);raf=0;}}else if(!v&&ex&&!raf)go();}};
const audio=()=>{{if(!ac&&W.AudioContext)ac=new AudioContext();if(ac?.state==="suspended")ac.resume().catch(()=>{{}});}};
const fit=()=>{{if(!C)return;const b=C.getBoundingClientRect(),d=mn(2,W.devicePixelRatio||1),w=mx(320,Math.round((b.width||960)*d)),h=mx(180,Math.round((b.height||540)*d));if(C.width!==w||C.height!==h){{C.width=w;C.height=h;if(ex)ex.arcade_resize(w,h);}}}};
const cue=id=>{{
if(ac?.state!=="running")return;
const t=ac.currentTime,co=()=>ac.createOscillator(),o=co(),o2=co(),g=ac.createGain(),f=ac.createBiquadFilter(),lo=id===1||id===4||id===7,fq=[0,110,440,293,185,220,523,98,392][id]||220,sv=(p,v)=>p.setValueAtTime(v,t),er=(p,v,d)=>p.exponentialRampToValueAtTime(v,t+d);
o.type=lo?"sawtooth":"triangle";o2.type="sine";
sv(o.frequency,fq);er(o.frequency,mx(40,id===1?42:fq*1.2),.14);
sv(o2.frequency,fq*(id===6?1.5:lo?.5:1.5));
f.type="lowpass";f.Q.value=2.4;sv(f.frequency,id===5?620:1800);
sv(g.gain,.001);g.gain.linearRampToValueAtTime(.14,t+.012);er(g.gain,.001,.19);
o.connect(f);o2.connect(f);f.connect(g);g.connect(ac.destination);o.start(t);o2.start(t);o.stop(t+.2);o2.stop(t+.2);
if(!(op&1)&&(lo||id===8))GP()?.vibrationActuator?.playEffect?.("dual-rumble",{{duration:id===4||id===7?110:55,strongMagnitude:id===4||id===7?.75:.35,weakMagnitude:.5}})?.catch(()=>{{}});
}};
const mkSh=(ty,src)=>{{const s=gl.createShader(ty);gl.shaderSource(s,src);gl.compileShader(s);return s;}};
const mkPr=(vs,fs)=>{{
const p=gl.createProgram(),u=n=>gl.getUniformLocation(p,n);
gl.attachShader(p,mkSh(gl.VERTEX_SHADER,vs));gl.attachShader(p,mkSh(gl.FRAGMENT_SHADER,fs));gl.linkProgram(p);
if(!gl.getProgramParameter(p,gl.LINK_STATUS))return null;
U={{vp:u("uVP"),md:u("uModel"),ey:u("uEye"),co:u("uColor"),ma:u("uMat"),ti:u("uTime"),rp:u("uRipple")}};
gl.enable(gl.DEPTH_TEST);return p;
}};
const upM=(id,v,tr,ln)=>{{
const E=gl.ELEMENT_ARRAY_BUFFER,SD=gl.STATIC_DRAW,bf=(k,a)=>{{const b=gl.createBuffer();gl.bindBuffer(k,b);gl.bufferData(k,a,SD);return b;}};
const vao=gl.createVertexArray();gl.bindVertexArray(vao);bf(gl.ARRAY_BUFFER,v);
gl.enableVertexAttribArray(0);gl.vertexAttribPointer(0,3,gl.FLOAT,false,24,0);
gl.enableVertexAttribArray(1);gl.vertexAttribPointer(1,3,gl.FLOAT,false,24,12);
const tb=bf(E,tr),lb=bf(E,ln);gl.bindVertexArray(null);M[id]={{vao,tb,lb,tc:tr.length,lc:ln.length}};
}};
const pad=()=>{{
const gp=GP();if(!gp)return;const B=gp.buttons,x=gp.axes[0];
pd|=x<-.5?1:x>.5?2:0;
[[14,1],[15,2],[7,4],[0,8],[6,16],[1,32],[2,64],[3,128]].forEach(([i,b])=>{{if(B[i]?.pressed)pd|=b;}});
}};
const runCmd=(p,off,end)=>{{
let c=off;const m=dv(),buf=ex.memory.buffer,gf=o=>m.getFloat32(o,true),gu=o=>m.getUint16(o,true),g8=o=>m.getUint8(o),f32=(a,b)=>new Float32Array(buf.slice(a,b)),E=gl.ELEMENT_ARRAY_BUFFER;
while(c<end){{
const k=g8(c++);
if(k===1){{gl.viewport(0,0,C.width,C.height);gl.clearColor(gf(c),gf(c+4),gf(c+8),1);gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT);c+=12;}}
else if(k===2){{if(prog){{gl.useProgram(prog);gl.uniformMatrix4fv(U.vp,false,f32(c,c+64));gl.uniform3f(U.ey,gf(c+64),gf(c+68),gf(c+72));gl.uniform1f(U.ti,gf(c+76));gl.uniform1f(U.rp,gf(c+80));}}c+=84;}}
else if(k===3){{
const id=g8(c++),md=g8(c++),ms=M[id];
if(prog&&ms){{gl.uniformMatrix4fv(U.md,false,f32(c,c+64));gl.uniform4f(U.co,gf(c+64),gf(c+68),gf(c+72),gf(c+76));gl.uniform4f(U.ma,gf(c+80),gf(c+84),gf(c+88),gf(c+92));
gl.bindVertexArray(ms.vao);gl.bindBuffer(E,md&1?ms.lb:ms.tb);gl.drawElements(md&1?gl.LINES:gl.TRIANGLES,md&1?ms.lc:ms.tc,gl.UNSIGNED_SHORT,0);}}c+=96;}}
else if(k===4){{const vl=m.getUint32(c,true),fl=m.getUint32(c+4,true);c+=8;prog=mkPr(dec.decode(new Uint8Array(buf,c,vl)),dec.decode(new Uint8Array(buf,c+vl,fl)));c+=vl+fl;}}
else if(k===5){{
const id=g8(c++),vc=gu(c),tc=gu(c+2),l2=gu(c+4);c+=6;
const v=f32(c,c+vc*24);c+=vc*24;
const tr=new Uint16Array(buf.slice(c,c+tc*2));c+=tc*2;
const ln=new Uint16Array(buf.slice(c,c+l2*2));c+=l2*2;upM(id,v,tr,ln);}}
else break;
}}}};
const frame=now=>{{
if(cls||!ex||!gl||D.hidden){{raf=0;return;}}
const dt=mn(5e4,mx(1e3,Math.round((now-last)*1e3)||16667));last=now;pad();
new Uint8Array(ex.memory.buffer,ex.arcade_input_ptr(),4).set([pd,lc,pr,op]);
pd=0;lc=255;pr=255;op&=~8;ex.arcade_tick(dt);ex.arcade_render();
const p=ex.arcade_cmd_ptr(),m=dv(),g32=o=>m.getUint32(o,true);
if(g32(p+OM)!==MG||g32(p+OV)!==AB){{setC(true);return;}}
const na=g32(p+OA),cl2=g32(p+OC);
for(let i=0;i<na;i++)cue(m.getUint8(p+HD+i));
runCmd(p,p+HD+na,p+HD+na+cl2);
const ho=g32(p+OH),hl=g32(p+OL);
if(hl>0)try{{
const h=JSON.parse(dec.decode(new Uint8Array(ex.memory.buffer,p+ho,hl)));sum=h.summary||"";
tx(a("wave"),h.wave);tx(a("hp"),h.hp);tx(a("score"),h.score);tx(a("focus"),h.focus);tx(elStr,h.streak);tx(a("mult"),(h.mult||1)+"x");tx(elGr,h.grade);tx(elRu,h.rule_pg||"");tx(a("status"),h.caption);
[["veil",h.veil],["preset",h.preset],["xray",h.xray],["focus",h.focus_on],["boss",h.boss_hp>0],["danger",h.hp<=30],["perfect",h.perfect],["win",h.won],["over",h.over&&!h.won]].forEach(([k,v])=>tg("arcade-"+k+"-open",v));tg("arcade-overdrive",h.overdrive);
}}catch{{}}
raf=rf(frame);
}};
on(W,"keydown",e=>{{
if(cls||!ex)return;const k=e.key.toLowerCase();
const km={{arrowleft:1,a:1,h:1,arrowright:2,d:2,l:2,f:4,"1":4,p:8,"2":8,e:16,"3":16," ":32,x:64,"`":64,escape:128}};
if(km[k]){{pd|=km[k];if(k===" "||k==="x"||k==="`")e.preventDefault();if(k==="escape")D.activeElement?.blur?.();}}
}});
cl(C,e=>{{const b=C.getBoundingClientRect();lc=mn(2,mx(0,Math.floor(((e.clientX-b.left)/b.width)*3)));audio();}});
on(C,"touchstart",e=>{{tx0=e.touches[0].clientX;audio();}},{{passive:true}});
on(C,"touchend",e=>{{const dx=e.changedTouches[0].clientX-tx0;if(Math.abs(dx)>24)pd|=dx<0?1:2;}},{{passive:true}});
qa(".arcade-result").forEach(b=>cl(b,rst));
qa("[data-preset]").forEach(b=>cl(b,()=>{{pr=Number(b.dataset.preset);audio();}}));
qa("[data-act]").forEach(b=>cl(b,()=>{{pd|=Number(b.dataset.act);audio();}}));
cl($("arcade-cvd"),e=>{{op^=2;e.currentTarget.setAttribute("aria-pressed",String(!!(op&2)));audio();}});
cl(R.querySelector(".arcade-veil"),()=>{{pd|=128;audio();}});
cl(a("classic"),()=>setC(!cls));
cl(a("xray-btn"),()=>{{pd|=64;audio();}});
cl(a("copy"),e=>{{const b=e.currentTarget;if(sum&&navigator.clipboard)navigator.clipboard.writeText(sum).then(()=>{{b.textContent="Copied!";setTimeout(()=>b.textContent="Copy Rank Summary",1500);}}).catch(()=>{{}});}});
cl(a("start"),rst);
on(W,"resize",fit);
(async()=>{{
gl=C?.getContext("webgl2",{{antialias:true,alpha:false}});if(!gl)return;
const res=await fetch(S.dataset.wasmUrl,S.dataset.wasmIntegrity?{{integrity:S.dataset.wasmIntegrity}}:undefined);
if(!res.ok)return;const mod=await WebAssembly.instantiate(await res.arrayBuffer(),{{}});
ex=mod.instance.exports;if(ex.arcade_init(GM,day,C.width||960,C.height||540,op)!==0)return;
on(C,"webglcontextlost",e=>{{e.preventDefault();setC(true);}});
on(C,"webglcontextrestored",()=>{{fit();ex.arcade_resize(C.width||960,C.height||540);setC(false);go();}});
on(D,"visibilitychange",()=>{{if(!D.hidden&&!cls&&!raf)go();}});
setC(false);fit();go();
}})().catch(()=>setC(true));
}}
"#
    )
}
