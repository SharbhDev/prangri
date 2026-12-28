//! Pure-Rust event-driven (`0 Hz` idle) ES module loader for `/play/studio/`.

/// Zero-dependency ES module that fetches the SRI-pinned `pn_island.wasm`,
/// renders via `Canvas2D` `putImageData` strictly on user control events, and
/// leaves the static normal-DOM fallback visible on failure.
pub const STUDIO_BOOT_JS: &str = r##"const $=i=>document.getElementById(i),s=document.querySelector('script[data-island="studio"]'),F="; showing static proof.";
const st=$("studio-status"),cv=$("studio-canvas"),sg=$("studio-stage"),th=$("st-theme"),cd=$("st-cvd"),fm=$("st-fmt"),rk=$("st-risk"),vw=$("st-view"),cp=$("studio-copy"),rs=$("studio-reset");
const say=(m,k)=>{if(st){st.textContent=m;if(k)st.dataset.state=k;}};
const node=(id,sub,k)=>{const g=$(id),t=$(id+"-sub");if(g&&k)g.dataset.state=k;if(t)t.textContent=sub;};
const lbl=el=>el&&el.options[el.selectedIndex]?el.options[el.selectedIndex].text:"";
const cl=(v,hi)=>Number.isFinite(v)?Math.max(0,Math.min(hi,Math.round(v))):0;
const on=(e,f)=>e.addEventListener("click",f);
if(!s||!cv||!th||!cd||!fm||!rk||!vw){say("Studio controls unavailable"+F,"warn");}
else{
const wu=s.dataset.wasmUrl||"",wi=s.dataset.wasmIntegrity||"",ctx=cv.getContext("2d");
if(!ctx||!wu||!wi){say("Canvas2D or integrity metadata unavailable"+F,"warn");}
else{(async()=>{try{
const res=await fetch(wu,{integrity:wi,credentials:"same-origin"});
if(!res.ok)throw new Error("HTTP "+res.status);
const {instance}=await WebAssembly.instantiate(await res.arrayBuffer(),{});
const ex=instance.exports,W=640,H=360;
if(!ex.studio_init(W,H))throw new Error("init failed");
const td=new TextDecoder();
const draw=(sync)=>{
const t=+th.value||0,c=cd.checked?1:0,f=+fm.value||0,r=+rk.value||0,v=+vw.value||0;
if(!ex.studio_render(t,c,f,r,v)){say("Render failed"+F,"danger");return;}
const m=ex.memory.buffer,ml=m.byteLength,p=ex.studio_rgba_ptr()>>>0,n=ex.studio_rgba_len()>>>0;
if(n!==W*H*4||p===0||p+n>ml){say("Frame buffer out of bounds"+F,"danger");return;}
ctx.putImageData(new ImageData(new Uint8ClampedArray(m,p,n),W,H),0,0);
if(sg)sg.classList.add("studio-stage-live");
const sp=ex.studio_status_ptr()>>>0,sl=ex.studio_status_len()>>>0;
const msg=sl>0&&sp>0&&sp+sl<=ml?td.decode(new Uint8Array(m,sp,sl)):"";
const rkTone=r===3?"danger":r===2?"warn":r===1?"info":"ok";
say(msg,rkTone);
node("pn-f1",(lbl(th)+(c?" + CVD":"")).slice(0,24),c?"ok":"info");
node("pn-f2",f===1?"RGB565 (5-6-5)":"C8 Indexed PLTE","accent");
node("pn-f3",lbl(rk),rkTone);
node("pn-f4",v===4?"Fidelity F0-F5":v===3?"Overlay Band 2":v===2?"BiDi/C0 Sanitized":v===1?"Pixeldiff Heatmap":"Live Framebuffer",v===1?"warn":"ok");
if(sync)history.replaceState(null,"","#t="+t+"&cvd="+c+"&fmt="+f+"&risk="+r+"&view="+v);
};
const pick=(el,v,d)=>{el.value=v;if(el.selectedIndex<0)el.value=d;};
const hp=new URLSearchParams(location.hash.slice(1));
if(hp.has("t")){
pick(th,hp.get("t")||"0","0");cd.checked=hp.get("cvd")==="1";
pick(fm,hp.get("fmt")||"0","0");pick(rk,hp.get("risk")||"2","2");pick(vw,hp.get("view")||"0","0");
}
for(const el of [th,cd,fm,rk,vw])el.addEventListener("change",()=>draw(1));
on(cv,e=>{if(+vw.value!==3)return;const b=cv.getBoundingClientRect();if(!(b.width>0&&b.height>0))return;ex.studio_probe?.(cl((e.clientX-b.left)*W/b.width,W-1),cl((e.clientY-b.top)*H/b.height,H-1));draw(1);});
for(const b of document.querySelectorAll("[data-probe-x]"))on(b,()=>{vw.value="3";ex.studio_probe?.(cl(+b.dataset.probeX,W-1),cl(+b.dataset.probeY,H-1));draw(1);});
for(const b of document.querySelectorAll("[data-fidelity]"))on(b,()=>{vw.value="4";ex.studio_probe?.(65535,cl(+b.dataset.fidelity,5));draw(1);});
if(cp)on(cp,()=>{
draw(1);const ok=navigator.clipboard?.writeText;
if(!ok){say("Copy URL from address bar.","warn");return;}
navigator.clipboard.writeText(location.href).then(()=>{cp.textContent="Copied";say("Permalink copied.","info");setTimeout(()=>cp.textContent="Copy Permalink",1500);}).catch(()=>say("Copy URL from address bar.","warn"));
});
if(rs)on(rs,()=>{
history.replaceState(null,"",location.pathname+location.search);
th.value="0";cd.checked=false;fm.value="0";rk.value="2";vw.value="0";draw(0);
});
draw(0);
}catch(e){say("WASM studio failed ("+(e&&e.message?e.message:"error")+")"+F,"warn");}})();}
}
"##;

#[cfg(test)]
mod tests {
    use super::STUDIO_BOOT_JS;

    #[test]
    fn hash_select_validation_guards_present_within_budget() {
        assert!(STUDIO_BOOT_JS.len() < 4096);
        assert!(STUDIO_BOOT_JS.contains("el.selectedIndex<0"));
    }

    #[test]
    fn boot_js_guards_memory_bounds_probe_clamping_and_f5_label() {
        assert!(STUDIO_BOOT_JS.len() < 4096);
        assert!(STUDIO_BOOT_JS.contains("p===0||p+n>ml"));
        assert!(STUDIO_BOOT_JS.contains("sp>0&&sp+sl<=ml"));
        assert!(STUDIO_BOOT_JS.contains("b.width>0&&b.height>0"));
        assert!(STUDIO_BOOT_JS.contains("cl(+b.dataset.probeX,W-1)"));
        assert!(STUDIO_BOOT_JS.contains("cl(+b.dataset.fidelity,5)"));
        assert!(STUDIO_BOOT_JS.contains("Fidelity F0-F5"));
        assert!(!STUDIO_BOOT_JS.contains("Fidelity F0-F4"));
    }
}
