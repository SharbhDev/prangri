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
        r#"const HD={HEADER_SIZE},D=document,W=window,$=i=>D.getElementById(i),R=$("arcade-root"),S=D.querySelector('script[data-wasm-url]'),GM=Number(S?.dataset.gameId)||1;
if(R&&S){{
const a=k=>$("arcade-"+k),C=a("canvas"),eS=$("arcade-streak"),eG=$("arcade-grade"),eR=$("arcade-rule");
const day=+S.dataset.seed||Math.floor(Date.now()/864e5),dec=new TextDecoder(),on=(e,v,f,o)=>e?.addEventListener(v,f,o),cl=(e,f)=>on(e,"click",f),tx=(e,v)=>{{if(e)e.textContent=v}},tg=(k,v)=>R.classList.toggle(k,!!v),ap=(e,v)=>e?.setAttribute("aria-pressed",!!v+""),rf=requestAnimationFrame,cf=cancelAnimationFrame,mx=Math.max,mn=Math.min,GP=()=>navigator.getGamepads?.()[0],U8=Uint8Array,U1=Uint16Array,F3=Float32Array,ds=(b,x,n)=>dec.decode(new U8(b,x,n));
let ex,G,P,ac,U={{}},M=[],raf=0,lt=0,cls=0,vis=1,idl=0,ov=0,ps=0,mt=0,pd=0,lc=255,pr=255,op=0,sm="",tx0=0;
if(W.matchMedia?.("(prefers-reduced-motion:reduce)").matches)op|=1;
const mb=()=>ex.memory.buffer,br=()=>C.getBoundingClientRect(),ok=()=>!D.hidden&&!cls&&vis&&!idl&&ex&&!raf,mu=()=>{{mt^=1;ap(a("mute"),mt)}},go=()=>{{lt=performance.now();raf=rf(fr)}},wk=()=>{{idl=0;if(ok())go()}},aw=()=>{{au();wk()}},rst=()=>{{op|=8;aw()}},sc=v=>{{cls=v;tg("arcade-active",!v);if(v&&raf){{cf(raf);raf=0}}else if(ok())go()}};
const au=()=>{{if(!ac&&W.AudioContext)ac=new AudioContext();if(ac?.state==="suspended")ac.resume().catch(()=>{{}})}},fit=()=>{{if(!C)return;const b=br(),d=mn(2,W.devicePixelRatio||1),w=mx(320,Math.round((b.width||960)*d)),h=mx(180,Math.round((b.height||540)*d));if(C.width!==w||C.height!==h){{C.width=w;C.height=h;ex?.arcade_resize(w,h)}}}};
const cue=id=>{{if(mt||ac?.state!=="running")return;const t=ac.currentTime,co=()=>ac.createOscillator(),o=co(),o2=co(),o3=co(),g=ac.createGain(),f=ac.createBiquadFilter(),h=id==4||id==7,lo=id==1||h,fq=[0,110,440,293,185,220,523,98,392][id]||220,sv=(p,v)=>p.setValueAtTime(v,t),er=(p,v,d)=>p.exponentialRampToValueAtTime(v,t+d);o.type=lo?"sawtooth":"triangle";o2.type=o3.type="sine";sv(o.frequency,fq);er(o.frequency,mx(40,id==1?42:fq*1.2),.14);sv(o2.frequency,fq*(id==6?1.5:lo?.5:1.5));sv(o3.frequency,fq*(lo?.25:2));f.type="lowpass";f.Q.value=2.4;sv(f.frequency,id==5?620:1800);er(f.frequency,id==5?240:420,.18);sv(g.gain,.001);g.gain.linearRampToValueAtTime(.14,t+.012);er(g.gain,.001,.19);f.connect(g);g.connect(ac.destination);for(const z of[o,o2,o3]){{z.connect(f);z.start(t);z.stop(t+.2)}}if(!(op&1)&&(id>3||id==1))GP()?.vibrationActuator?.playEffect?.("dual-rumble",{{duration:h?110:55,strongMagnitude:h?.75:.35,weakMagnitude:.5}})?.catch(()=>{{}})}};
const ms=(y,s)=>{{const z=G.createShader(y);G.shaderSource(z,s);G.compileShader(z);return z}};
const mp=(v,f)=>{{const p=G.createProgram(),u=n=>G.getUniformLocation(p,n);G.attachShader(p,ms(35633,v));G.attachShader(p,ms(35632,f));G.linkProgram(p);if(!G.getProgramParameter(p,G.LINK_STATUS))return null;U={{vp:u("uVP"),md:u("uModel"),ey:u("uEye"),co:u("uColor"),ma:u("uMat"),ti:u("uTime"),rp:u("uRipple")}};G.enable(2929);return p}};
const um=(id,v,tr,ln)=>{{const bf=(k,z)=>{{const b=G.createBuffer();G.bindBuffer(k,b);G.bufferData(k,z,35044);return b}},vao=G.createVertexArray();G.bindVertexArray(vao);bf(34962,v);for(let i=0;i<2;i++){{G.enableVertexAttribArray(i);G.vertexAttribPointer(i,3,5126,0,24,i*12)}}const tb=bf(34963,tr),lb=bf(34963,ln);G.bindVertexArray(null);M[id]={{vao,tb,lb,tc:tr.length,lc:ln.length}}}};
const pa=()=>{{const gp=GP();if(!gp)return;const B=gp.buttons,x=gp.axes[0];pd|=x<-.5?1:x>.5?2:0;for(const[i,b]of[[14,1],[15,2],[7,4],[0,8],[6,16],[1,32],[2,64],[3,128]])if(B[i]?.pressed)pd|=b}};
const rc=(m,b,g,c,e)=>{{const gf=x=>m.getFloat32(x,1),gu=x=>m.getUint16(x,1),g8=x=>m.getUint8(x),f3=(x,y)=>new F3(b.slice(x,y)),u1=(x,n)=>new U1(b.slice(x,x+n)),u4=(l,x)=>G.uniform4f(l,gf(x),gf(x+4),gf(x+8),gf(x+12));while(c<e){{const k=g8(c++);if(k==1&&c+12<=e){{G.viewport(0,0,C.width,C.height);G.clearColor(gf(c),gf(c+4),gf(c+8),1);G.clear(16640);c+=12}}else if(k==2&&c+84<=e){{if(P){{G.useProgram(P);G.uniformMatrix4fv(U.vp,0,f3(c,c+64));G.uniform3f(U.ey,gf(c+64),gf(c+68),gf(c+72));G.uniform1f(U.ti,gf(c+76));G.uniform1f(U.rp,gf(c+80))}}c+=84}}else if(k==3&&c+98<=e){{const id=g8(c++),md=g8(c++),s=M[id];if(P&&s){{const l=md&1;G.uniformMatrix4fv(U.md,0,f3(c,c+64));u4(U.co,c+64);u4(U.ma,c+80);G.bindVertexArray(s.vao);G.bindBuffer(34963,l?s.lb:s.tb);G.drawElements(l?1:4,l?s.lc:s.tc,5123,0)}}c+=96}}else if(k==4&&c+8<=e){{const v=g(c),f=g(c+4);c+=8;if(c+v+f>e)break;P=mp(ds(b,c,v),ds(b,c+v,f));c+=v+f}}else if(k==5&&c+7<=e){{const id=g8(c++),v=gu(c)*24,t=gu(c+2)*2,l=gu(c+4)*2;c+=6;if(c+v+t+l>e)break;um(id,f3(c,c+v),u1(c+v,t),u1(c+v+t,l));c+=v+t+l}}else break}}}};
const fr=n=>{{if(cls||!ex||!G||D.hidden||!vis){{raf=0;return}}const dt=mn(5e4,mx(1e3,Math.round((n-lt)*1e3)||16667));lt=n;pa();let b=mb(),ip=ex.arcade_input_ptr()>>>0;if(!ip||ip+4>b.byteLength)return sc(1);new U8(b,ip,4).set([pd,lc,pr,op]);pd=0;lc=255;pr=255;op&=~8;ex.arcade_tick(dt);const rl=ex.arcade_render()>>>0,p=ex.arcade_cmd_ptr()>>>0;b=mb();if(!p||rl<HD||rl>=0xffff0000||p+rl>b.byteLength)return sc(1);const m=new DataView(b),g=x=>m.getUint32(x,1);if(g(p+{om})!=={ARCADE_MAGIC}||g(p+{ov})!=={ARCADE_ABI_VERSION})return sc(1);const na=g(p+{oa}),cl2=g(p+{oc}),ho=g(p+{oh}),hl=g(p+{ol});if(HD+na+cl2>rl||(hl&&(ho<HD||ho+hl>rl)))return sc(1);for(let i=0;i<na;i++)cue(m.getUint8(p+HD+i));rc(m,b,g,p+HD+na,p+HD+na+cl2);if(hl)try{{const h=JSON.parse(ds(b,p+ho,hl));sm=h.summary||"";for(const k of["wave","hp","score","focus"])tx(a(k),h[k]);tx(eS,h.streak);tx(a("mult"),(h.mult||1)+"x");tx(eG,h.grade);tx(eR,h.rule_pg||"");tx(a("status"),h.caption);for(const[k,v]of[["veil",h.veil],["preset",h.preset],["xray",h.xray],["focus",h.focus_on],["boss",h.boss_hp>0],["danger",h.hp<=30],["perfect",h.perfect],["win",h.won],["over",h.over&&!h.won]])tg("arcade-"+k+"-open",v);tg("arcade-overdrive",h.overdrive);ps=!!h.preset;ov=!!(h.over||h.won);idl=!!(h.veil||ov)}}catch{{}}raf=idl?0:rf(fr)}};
on(W,"keydown",e=>{{if(cls||!ex||!vis)return;const ae=D.activeElement;if(ae&&ae!==D.body&&!R.contains(ae))return;const k=e.key.toLowerCase(),km={{arrowleft:1,a:1,h:1,arrowright:2,d:2,l:2,f:4,1:4,p:8,2:8,e:16,3:16," ":32,x:64,"`":64,escape:128}};if(k==="m")return mu();if((k==="r"||k==="enter")&&ov){{e.preventDefault();return rst()}}if(ps&&k>="1"&&k<="3"){{pr=+k-1;return aw()}}if(km[k]){{pd|=km[k];if(" x`".includes(k))e.preventDefault();if(km[k]==128)ae?.blur?.();wk()}}}});
cl(C,e=>{{const b=br();if(b.width>0)lc=mn(2,mx(0,Math.floor(((e.clientX-b.left)/b.width)*3)));R.focus?.();aw()}});
on(C,"touchstart",e=>{{tx0=e.touches[0].clientX;aw()}},{{passive:1}});
on(C,"touchend",e=>{{const dx=e.changedTouches[0].clientX-tx0;if(Math.abs(dx)>24){{pd|=dx<0?1:2;wk()}}}},{{passive:1}});
const q=(s,f)=>{{for(const b of R.querySelectorAll(s))cl(b,()=>f(b))}};q(".arcade-result",rst);q("[data-preset]",b=>{{pr=+b.dataset.preset;aw()}});q("[data-act]",b=>{{pd|=+b.dataset.act;aw()}});
cl($("arcade-cvd"),e=>{{op^=2;ap(e.currentTarget,op&2);aw()}});cl(a("mute"),mu);cl(R.querySelector(".arcade-veil"),()=>{{pd|=128;aw()}});cl(a("classic"),()=>sc(!cls));cl(a("xray-btn"),()=>{{pd|=64;aw()}});
cl(a("copy"),e=>{{const b=e.currentTarget;if(sm&&navigator.clipboard)navigator.clipboard.writeText(sm).then(()=>{{b.textContent="Copied!";setTimeout(()=>b.textContent="Copy Rank Summary",1500)}}).catch(()=>{{}})}});cl(a("start"),rst);on(W,"resize",fit);
if(W.IntersectionObserver)new IntersectionObserver(es=>{{vis=es.some(e=>e.isIntersecting);if(!vis&&raf){{cf(raf);raf=0}}else if(ok())go()}},{{threshold:.01}}).observe(R);
(async()=>{{G=C?.getContext("webgl2",{{antialias:1,alpha:0}});if(!G)return;const wu=S.dataset.wasmUrl||"",wi=S.dataset.wasmIntegrity||"";if(!wu||!wi){{sc(1);return;}}const r=await fetch(wu,{{integrity:wi,credentials:"same-origin"}});if(!r.ok)return sc(1);const mod=await WebAssembly.instantiate(await r.arrayBuffer(),{{}});ex=mod.instance.exports;fit();if(ex.arcade_init(GM,day,C.width,C.height,op))return;on(C,"webglcontextlost",e=>{{e.preventDefault();sc(1)}});on(C,"webglcontextrestored",()=>{{fit();ex.arcade_resize(C.width,C.height);sc(0);wk()}});on(D,"visibilitychange",()=>{{if(ok())go()}});sc(0);if(vis&&!D.hidden)go()}})().catch(()=>sc(1));
}}
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boot_js_fails_closed_without_sri_and_pins_same_origin() {
        let js = render_boot_js();
        assert!(js.contains("if(!wu||!wi){sc(1);return;}"));
        assert!(js.contains(r#"fetch(wu,{integrity:wi,credentials:"same-origin"})"#));
        assert!(js.contains("if(!ip||ip+4>b.byteLength)"));
        assert!(js.contains("if(!p||rl<HD||rl>=0xffff0000||p+rl>b.byteLength)"));
        assert!(js.contains("if(HD+na+cl2>rl||"));
        assert!(js.contains("if(b.width>0)"));
        assert!(!js.contains(":void 0"));
        assert!(js.len() < BOOT_JS_GZIP_HARD_CAP * 2);
    }
}
