//! Pure-Rust event-driven (`0 Hz` idle) ES module loader for `/play/studio/`.

/// Zero-dependency ES module that fetches the SRI-pinned `pn_island.wasm`,
/// renders via `Canvas2D` `putImageData` strictly on user control events, and
/// leaves the static normal-DOM fallback visible on failure.
pub const STUDIO_BOOT_JS: &str = r#"const s=document.querySelector('script[data-island="studio"]');
const st=document.getElementById("studio-status");
const cv=document.getElementById("studio-canvas");
const sg=document.getElementById("studio-stage");
const th=document.getElementById("st-theme");
const cd=document.getElementById("st-cvd");
const fm=document.getElementById("st-fmt");
const rk=document.getElementById("st-risk");
const vw=document.getElementById("st-view");
const say=(m)=>{if(st)st.textContent=m;};
if(!s||!cv||!th||!cd||!fm||!rk||!vw){
  say("Studio controls unavailable; showing static proof.");
}else{
  const wu=s.dataset.wasmUrl||"";
  const wi=s.dataset.wasmIntegrity||"";
  const ctx=cv.getContext("2d");
  if(!ctx||!wu||!wi){
    say("Canvas2D or integrity metadata unavailable; showing static proof.");
  }else{
    (async()=>{
      try{
        const res=await fetch(wu,{integrity:wi,credentials:"same-origin"});
        if(!res.ok)throw new Error("HTTP "+res.status);
        const buf=await res.arrayBuffer();
        const {instance}=await WebAssembly.instantiate(buf,{});
        const ex=instance.exports;
        const W=640,H=360;
        if(!ex.studio_init(W,H))throw new Error("init failed");
        const td=new TextDecoder();
        const draw=()=>{
          const ok=ex.studio_render(
            +th.value||0,
            cd.checked?1:0,
            +fm.value||0,
            +rk.value||0,
            +vw.value||0
          );
          if(!ok){say("Render failed; showing static proof.");return;}
          const p=ex.studio_rgba_ptr();
          const n=ex.studio_rgba_len();
          const m=ex.memory.buffer;
          if(n===W*H*4){
            const px=new Uint8ClampedArray(m,p,n);
            ctx.putImageData(new ImageData(px,W,H),0,0);
            if(sg)sg.classList.add("studio-stage-live");
          }
          const sp=ex.studio_status_ptr();
          const sn=ex.studio_status_len();
          say(td.decode(new Uint8Array(m,sp,sn)));
        };
        for(const el of [th,cd,fm,rk,vw])el.addEventListener("change",draw);
        draw();
      }catch(e){
        say("WASM studio failed ("+(e&&e.message?e.message:"error")+"); showing static proof.");
      }
    })();
  }
}
"#;
