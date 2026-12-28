//! Pure-Rust event-driven (`0 Hz` idle) ES module loader for `/play/studio/`.

/// Zero-dependency ES module that fetches the SRI-pinned `pn_island.wasm`,
/// renders via `Canvas2D` `putImageData` strictly on user control events, and
/// leaves the static normal-DOM fallback visible on failure.
pub const STUDIO_BOOT_JS: &str = r##"const $=i=>document.getElementById(i),s=document.querySelector('script[data-island="studio"]'),F="; showing static proof.";
const st=$("studio-status"),cv=$("studio-canvas"),sg=$("studio-stage"),sf=$("st-surf"),th=$("st-theme"),cd=$("st-cvd"),fm=$("st-fmt"),rk=$("st-risk"),vw=$("st-view"),cp=$("studio-copy"),rs=$("studio-reset");
const say=(m,k)=>{if(st){st.textContent=m;if(k)st.dataset.state=k;}};
const node=(id,sub,k)=>{const g=$(id),t=$(id+"-sub");if(g&&k)g.dataset.state=k;if(t)t.textContent=sub;};
const lbl=el=>el&&el.options[el.selectedIndex]?el.options[el.selectedIndex].text:"";
const cl=(v,hi)=>Number.isFinite(v)?Math.max(0,Math.min(hi,Math.round(v))):0;
const on=(e,f)=>e.addEventListener("click",f);
const argb=u=>"rgba("+((u>>>16)&255)+","+((u>>>8)&255)+","+(u&255)+","+(((u>>>24)&255)/255).toFixed(3)+")";
const rr=(c,x,y,w,h,r)=>{const k=Math.max(0,Math.min(r,w/2,h/2));c.beginPath();if(k>0&&c.roundRect){c.roundRect(x,y,w,h,k);}else{c.rect(x,y,w,h);}};
if(!s||!cv||!th||!cd||!fm||!rk||!vw){say("Studio controls unavailable"+F,"warn");}
else{
const wu=s.dataset.wasmUrl||"",wi=s.dataset.wasmIntegrity||"",ctx=cv.getContext("2d");
if(!ctx||!wu||!wi){say("Canvas2D or integrity metadata unavailable"+F,"warn");}
else{(async()=>{try{
const res=await fetch(wu,{integrity:wi,credentials:"same-origin"});
if(!res.ok)throw new Error("HTTP "+res.status);
const {instance}=await WebAssembly.instantiate(await res.arrayBuffer(),{});
const ex=instance.exports,W=640,H=360,LW=1280,LH=720;
if(!ex.studio_init(W,H))throw new Error("init failed");
const td=new TextDecoder();
const replay=(m,cp,cn)=>{
if(cn<20||cn>65536||cp<0||cp+cn>m.byteLength)return 0;
const dv=new DataView(m,cp,cn),u32=p=>dv.getUint32(p,true),i32=p=>dv.getInt32(p,true),u16=p=>dv.getUint16(p,true);
if(u32(0)!==0x31574e50||u16(4)!==1||u16(6)!==0)return 0;
const oc=u32(8),so=u32(12),sl=u32(16);
if(so<20||so+sl!==cn)return 0;
const sb=new Uint8Array(m,cp+so,sl),dpr=Math.min(3,Math.max(1,window.devicePixelRatio||1));
const bw=Math.round(LW*dpr),bh=Math.round(LH*dpr);
if(cv.width!==bw||cv.height!==bh){cv.width=bw;cv.height=bh;}
ctx.setTransform(dpr,0,0,dpr,0,0);ctx.clearRect(0,0,LW,LH);
ctx.textBaseline="top";ctx.font='13px ui-monospace,"Sharbh Mono",monospace';
let o=20,cd=0;
try{
for(let i=0;i<oc;i++){
if(o>=so)return 0;
const tag=dv.getUint8(o++);
if(tag===0){if(o+28>so)return 0;const x=i32(o),y=i32(o+4),w=u32(o+8),h=u32(o+12),col=u32(o+16),rad=u16(o+20),bw2=u16(o+22),bc=u32(o+24);o+=28;if(col>>>24){rr(ctx,x,y,w,h,rad);ctx.fillStyle=argb(col);ctx.fill();}if(bw2>0&&(bc>>>24)){const q=bw2/2;rr(ctx,x+q,y+q,Math.max(0,w-bw2),Math.max(0,h-bw2),Math.max(0,rad-q));ctx.lineWidth=bw2;ctx.strokeStyle=argb(bc);ctx.stroke();}}
else if(tag===1){if(o+28>so)return 0;const x=i32(o),y=i32(o+4),w=u32(o+8),h=u32(o+12),sp=u16(o+16),bl=u16(o+18),rad=u16(o+20),col=u32(o+24);o+=28;ctx.save();ctx.shadowColor=argb(col);ctx.shadowBlur=bl;rr(ctx,x-sp,y-sp,w+sp*2,h+sp*2,rad+sp);ctx.fillStyle=argb(col);ctx.fill();ctx.restore();}
else if(tag===2){if(o+20>so)return 0;const x0=i32(o),y0=i32(o+4),x1=i32(o+8),y1=i32(o+12),col=u32(o+16);o+=20;ctx.beginPath();ctx.moveTo(x0,y0+.5);ctx.lineTo(x1,y1+.5);ctx.lineWidth=1;ctx.strokeStyle=argb(col);ctx.stroke();}
else if(tag===3){if(o+20>so||cd>=64)return 0;const x=i32(o),y=i32(o+4),w=u32(o+8),h=u32(o+12),rad=u16(o+16);o+=20;ctx.save();rr(ctx,x,y,w,h,rad);ctx.clip();cd++;}
else if(tag===4){if(!cd)return 0;cd--;ctx.restore();}
else if(tag===5){if(o+40>so)return 0;const x=i32(o),y=i32(o+4),cw=u16(o+20),ch=u16(o+22),fg=u32(o+24),bg=u32(o+28),to=u32(o+32),tl=u32(o+36);o+=40;if(to+tl>sl)return 0;const tx=td.decode(sb.subarray(to,to+tl));if(bg>>>24){ctx.fillStyle=argb(bg);ctx.fillRect(x,y,tx.length*cw,ch);}ctx.font=ch+'px ui-monospace,"Sharbh Mono",monospace';ctx.fillStyle=argb(fg);ctx.fillText(tx,x,y);}
else if(tag===6){if(o+28>so)return 0;const x=i32(o),y=i32(o+4),fg=u32(o+16),to=u32(o+20),tl=u32(o+24);o+=28;if(to+tl>sl)return 0;ctx.fillStyle=argb(fg);ctx.fillText(td.decode(sb.subarray(to,to+tl)),x,y);}
else if(tag===7){if(o+20>so)return 0;const x=i32(o),y=i32(o+4),w=u32(o+8),col=u32(o+12),ds=dv.getUint8(o+16);o+=20;if(ds>1)return 0;ctx.save();if(ds)ctx.setLineDash([4,3]);ctx.beginPath();ctx.moveTo(x,y);ctx.lineTo(x+w,y);ctx.lineWidth=2;ctx.strokeStyle=argb(col);ctx.stroke();ctx.restore();}
else if(tag===8){if(o+20>so)return 0;const x=i32(o),y=i32(o+4),w=u32(o+8),h=u32(o+12),col=u32(o+16);o+=20;ctx.fillStyle=argb(col);ctx.fillRect(x,y,w,h);}
else if(tag===9){if(o+16>so)return 0;o+=16;}
else return 0;
}
return o===so&&cd===0?1:0;
}finally{while(cd-->0)ctx.restore();}
};
const draw=(sync)=>{
const rawSu=sf?(+sf.value||0):0,su=rawSu===1||rawSu===2?rawSu:0;
const t=+th.value||0,c=cd.checked?1:0,f=+fm.value||0,r=+rk.value||0,v=+vw.value||0;
ex.studio_set_surface?.(su);
if(!ex.studio_render(t,c,f,r,v)){say("Render failed"+F,"danger");return;}
const m=ex.memory.buffer,ml=m.byteLength;
if(su===0){
if(cv.width!==W||cv.height!==H){cv.width=W;cv.height=H;}
ctx.setTransform(1,0,0,1,0,0);
const p=ex.studio_rgba_ptr()>>>0,n=ex.studio_rgba_len()>>>0;
if(n!==W*H*4||p===0||p+n>ml){say("Frame buffer out of bounds"+F,"danger");return;}
ctx.putImageData(new ImageData(new Uint8ClampedArray(m,p,n),W,H),0,0);
}else{
const ptr=ex.studio_cmd_ptr()>>>0,len=ex.studio_cmd_len()>>>0;
if(len<20||len>65536||ptr===0||ptr+len>ml||!replay(m,ptr,len)){say("Wire stream invalid"+F,"danger");return;}
}
if(sg)sg.classList.add("studio-stage-live");
const sp=ex.studio_status_ptr()>>>0,sl=ex.studio_status_len()>>>0;
const msg=sl>0&&sp>0&&sp+sl<=ml?td.decode(new Uint8Array(m,sp,sl)):"";
const rkTone=r===3?"danger":r===2?"warn":r===1?"info":"ok";
say(msg,rkTone);
node("pn-f1",(lbl(th)+(c?" + CVD":"")).slice(0,24),c?"ok":"info");
node("pn-f2",su===2?"Web DPR Wire":su===1?"Desktop DPR Wire":f===1?"RGB565 (5-6-5)":"C8 Indexed PLTE","accent");
node("pn-f3",lbl(rk),rkTone);
node("pn-f4",v===4?"Fidelity F0-F5":v===3?"Overlay Band 2":v===2?"BiDi/C0 Sanitized":v===1?"Pixeldiff Heatmap":"Live Framebuffer",v===1?"warn":"ok");
if(sync)history.replaceState(null,"","#t="+t+"&cvd="+c+"&fmt="+f+"&risk="+r+"&view="+v+"&surf="+su);
};
const pick=(el,v,d)=>{if(!el)return;el.value=v;if(el.selectedIndex<0)el.value=d;};
const hp=new URLSearchParams(location.hash.slice(1));
if(hp.has("t")||hp.has("surf")){
pick(sf,hp.get("surf")||"0","0");pick(th,hp.get("t")||"0","0");cd.checked=hp.get("cvd")==="1";
pick(fm,hp.get("fmt")||"0","0");pick(rk,hp.get("risk")||"2","2");pick(vw,hp.get("view")||"0","0");
}
for(const el of [sf,th,cd,fm,rk,vw])if(el)el.addEventListener("change",()=>draw(1));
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
if(sf)sf.value="0";th.value="0";cd.checked=false;fm.value="0";rk.value="2";vw.value="0";draw(0);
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
        assert!(STUDIO_BOOT_JS.len() <= 8_192);
        assert!(STUDIO_BOOT_JS.contains("el.selectedIndex<0"));
    }

    #[test]
    fn boot_js_guards_memory_bounds_probe_clamping_and_f5_label() {
        assert!(STUDIO_BOOT_JS.len() <= 8_192);
        assert!(STUDIO_BOOT_JS.contains("p===0||p+n>ml"));
        assert!(STUDIO_BOOT_JS.contains("sp>0&&sp+sl<=ml"));
        assert!(STUDIO_BOOT_JS.contains("b.width>0&&b.height>0"));
        assert!(STUDIO_BOOT_JS.contains("cl(+b.dataset.probeX,W-1)"));
        assert!(STUDIO_BOOT_JS.contains("cl(+b.dataset.fidelity,5)"));
        assert!(STUDIO_BOOT_JS.contains("Fidelity F0-F5"));
        assert!(!STUDIO_BOOT_JS.contains("Fidelity F0-F4"));
        assert!(STUDIO_BOOT_JS.contains("0x31574e50"));
        assert!(STUDIO_BOOT_JS.contains("ptr+len>ml"));
        assert!(STUDIO_BOOT_JS.contains("cp+cn>m.byteLength"));
        assert!(STUDIO_BOOT_JS.contains("u16(6)!==0"));
        assert!(STUDIO_BOOT_JS.contains("so+sl!==cn"));
        assert!(STUDIO_BOOT_JS.contains("cd>=64"));
        assert!(STUDIO_BOOT_JS.contains("while(cd-->0)ctx.restore()"));
        assert!(STUDIO_BOOT_JS.contains("if(ds>1)return 0;"));
        assert!(STUDIO_BOOT_JS.contains("o===so&&cd===0?1:0"));
    }
}
