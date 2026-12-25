//! Analytical Cook-Torrance GGX PBR shaders (`GLSL ES 3.00`, `<= 5_120 B` combined).

/// Hard byte ceiling for combined vertex and fragment GLSL sources.
pub const GLSL_MAX_BYTES: usize = 5_120;

/// WebGL2 vertex shader source (`GLSL ES 3.00`).
pub const VS_SRC: &str = r#"#version 300 es
precision highp float;
layout(location=0) in vec3 aPos;
layout(location=1) in vec3 aNrm;
uniform mat4 uVP;
uniform mat4 uModel;
out vec3 vPos;
out vec3 vNrm;
void main(){
  vec4 w = uModel * vec4(aPos, 1.0);
  vPos = w.xyz;
  vNrm = mat3(uModel) * aNrm;
  gl_Position = uVP * w;
}
"#;

/// WebGL2 fragment shader source (`GLSL ES 3.00`) tinted for Prangri Indranila with dynamic gate light and ACES.
pub const FS_SRC: &str = r#"#version 300 es
precision highp float;
in vec3 vPos,vNrm;
uniform vec3 uEye;
uniform vec4 uColor,uMat;
uniform float uTime,uRipple;
out vec4 fragColor;
float ggx(float nh,float r){
float a=max(.05,r*r);
float a2=a*a;
float d=nh*nh*(a2-1.)+1.;
return a2/max(3.14159*d*d,.0001);
}
vec3 aces(vec3 x){
return clamp((x*(2.51*x+.03))/(x*(2.43*x+.59)+.14),0.,1.);
}
void main(){
vec3 N=normalize(vNrm);
if(vPos.y<.08)N=normalize(N+vec3(sin(vPos.x*8.)*.03,0.,sin(vPos.z*3.-uTime*2.)*.02));
vec3 V=normalize(uEye-vPos);
vec3 L=normalize(vec3(.45,.82,.48));
vec3 L2=normalize(vec3(-.55,.35,-.75));
vec3 H=normalize(V+L);
vec3 gp=vec3(uEye.x * 3.33,.95,-2.2);
vec3 pg=gp-vPos;
float gd=length(pg);
vec3 Lg=pg/max(gd,.001);
float att=1./(1.+.16*gd*gd);
vec3 Hg=normalize(V+Lg);
float ndl=max(dot(N,L),0.),ndl2=max(dot(N,L2),0.),ndlg=max(dot(N,Lg),0.),ndv=max(dot(N,V),0.),ndh=max(dot(N,H),0.),ndhg=max(dot(N,Hg),0.);
float metal=uMat.x,rough=uMat.y,em=uMat.z,fl=uMat.w;
vec3 base=uColor.rgb,rimTint=vec3(0.22,0.74,0.97),gateTint=vec3(0.20,0.83,0.60);
if(vPos.y<.08){
float gx=abs(fract(vPos.x*.869)-.5);
float gz=abs(fract(vPos.z*.25-uTime*.7)-.5);
float gl=smoothstep(.47,.5,max(gx,gz));
rough=mix(.24,.62,gl);
base=mix(base,vec3(0.93,0.61,0.04)*.34,gl*.55);
float r1=smoothstep(.22,0.,abs(abs(vPos.x)-1.15));
float r2=smoothstep(.26,0.,abs(abs(vPos.x)-3.4));
base+=rimTint*(r1+r2)*.14;
float pz=smoothstep(1.15,0.,abs(vPos.z + 2.2));
float bar=smoothstep(.14,0.,abs(vPos.z + 2.2));
base+=gateTint*(pz*.16+bar*(.45+.15*sin(uTime*6.)));
float ch=smoothstep(.42,.5,abs(fract((vPos.z+abs(fract(vPos.x*.435+.5)-.5)*2.2)*.35-uTime*.9)-.5))*smoothstep(3.4,2.8,abs(vPos.x));
base+=rimTint*ch*.14;
base+=gateTint*exp(-dot(vPos.xz-gp.xz,vPos.xz-gp.xz)*.22)*(.22+.05*sin(gd*5.-uTime*7.));
base+=rimTint*smoothstep(2.6,0.,abs(vPos.x))*(.1+.04*sin(uTime*3.+vPos.z*.25));
base+=mix(rimTint,gateTint,.5)*smoothstep(.35,0.,abs(fract(vPos.z*.08-uTime*.45)-.5))*.12;
base+=rimTint*smoothstep(.45,0.,abs(fract(vPos.z*.118-.05)-.5))*smoothstep(3.4,0.,abs(vPos.x))*.10;
}
vec3 F0=mix(vec3(.04),base,metal);
vec3 F=F0+(1.-F0)*pow(1.-ndv,5.);
float ao=mix(.68,1.,smoothstep(0.0, 0.45, vPos.y));
if(vPos.y<.08)ao*=mix(.78,1.,smoothstep(0.,.35,abs(abs(vPos.x)-1.15)));
vec3 hemi=mix(vec3(.03,.08,.13),vec3(.14,.22,.33),N.y*.5+.5)*ao;
vec3 spec=(ggx(ndh,rough)*F*ndl*.72)+(ggx(ndhg,max(rough,.12))*F*ndlg*att*.85*gateTint);
spec+=rimTint*pow(1.-ndv,4.)*smoothstep(.12,0.,vPos.y)*.35;
spec+=mix(rimTint,gateTint,.35)*pow(max(dot(reflect(-V,N),L2),0.),14.)*smoothstep(.12,0.,vPos.y)*smoothstep(3.4,0.,abs(vPos.x))*.32;
spec+=rimTint*pow(max(reflect(-V,N).y,0.),6.)*smoothstep(.10,0.,vPos.y)*smoothstep(2.8,0.,abs(vPos.x))*.28;
vec3 irid=.5+.5*cos(6.283*(ndv*.7+vec3(0.,.33,.67)));
spec+=irid*F*ndl*metal*.22;
spec+=vec3(1.)*ggx(ndh,.08)*ndl*(.06+.16*metal);
spec+=mix(vec3(.03,.05,.08),rimTint*.38,clamp(reflect(-V,N).y*.5+.5,0.,1.))*F*metal;
vec3 diff=base*(1.-metal)*(hemi+vec3(1.,.96,.9)*ndl*.88+rimTint*ndl2*.34+gateTint*ndlg*att*.55);
vec3 rimCol=mix(rimTint,gateTint,smoothstep(0.,.8,N.y)*.45)*pow(1.-ndv,3.)*.6;
float pulse=0.;
if(uRipple>.01){
float d=abs(length(vec2(vPos.x,vPos.z+2.2))-(uRipple*14.));
pulse=smoothstep(.85,0.,d)*(1.-uRipple)*.65+smoothstep(.45,0.,abs(d-.75))*(1.-uRipple)*.35;
}
float vein=em>.12?(.86+.14*sin(vPos.z*5.-uTime*9.)):1.;
float holo=em>.35?(.88+.12*sin(vPos.y*28.-uTime*14.)):1.;
vec3 col=diff+spec+rimCol+base*(em*vein*holo+fl*.28+pow(1.-ndv,3.5)*(em>.35?.42:0.))+mix(rimTint,gateTint,.45)*pulse;
col+=base*max(em-.55,0.)*.34;
col+=gateTint*pow(ndh,24.)*em*.45;
col+=vec3(rimTint.r*.9,rimTint.g,gateTint.b+.4)*pow(1.-ndv,4.)*metal*.22;
if(vPos.y>4.1&&N.y<-.5)col+=rimTint*smoothstep(3.8,.6,abs(vPos.x))*(.48+.12*sin(uTime*3.+vPos.z*.25));
float fog=clamp((length(uEye-vPos)-10.)/36.,0.,1.);
float shaft=smoothstep(4.5,0.,abs(vPos.x))*smoothstep(12.,34.,-vPos.z)*.22;
vec3 fogCol=mix(vec3(0.020,0.098,0.145),rimTint*.2,smoothstep(14.,38.,-vPos.z))+rimTint*shaft;
fogCol+=gateTint*smoothstep(3.2,0.,length(vec2(vPos.x,vPos.y - 1.6)))*smoothstep(18.,34.,-vPos.z)*.24;
fogCol+=rimTint*smoothstep(.42,.5,abs(fract(vPos.z*.12-uTime*.18)-.5))*smoothstep(8.,28.,-vPos.z)*.14;
fogCol+=rimTint*exp(-abs(vPos.x)*1.4)*smoothstep(20.,36.,-vPos.z)*(.22+.08*sin(uTime*4.));
col=mix(col,fogCol,fog)*(1.-.18*smoothstep(.55,1.05,length(V.xy)));
vec3 outC=pow(aces(max(col,vec3(0.))),vec3(.4545));
outC+=(fract(sin(dot(gl_FragCoord.xy,vec2(12.99,78.23)))*43758.5)-.5)/255.;
fragColor=vec4(clamp(outC,0.,1.),uColor.a);
}
"#;
