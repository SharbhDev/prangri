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
in vec3 vPos;
in vec3 vNrm;
uniform vec3 uEye;
uniform vec4 uColor;
uniform vec4 uMat;
uniform float uTime;
uniform float uRipple;
out vec4 fragColor;
float ggx(float nh, float r){
  float a = max(0.05, r * r);
  float a2 = a * a;
  float d = nh * nh * (a2 - 1.0) + 1.0;
  return a2 / max(3.14159 * d * d, 0.0001);
}
vec3 aces(vec3 x){
  return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), 0.0, 1.0);
}
void main(){
  vec3 N = normalize(vNrm);
  if (vPos.y < 0.08) {
    N = normalize(N + vec3(sin(vPos.x * 8.0) * 0.03, 0.0, sin(vPos.z * 3.0 - uTime * 2.0) * 0.02));
  }
  vec3 V = normalize(uEye - vPos);
  vec3 L = normalize(vec3(0.45, 0.82, 0.48));
  vec3 L2 = normalize(vec3(-0.55, 0.35, -0.75));
  vec3 H = normalize(V + L);
  vec3 gp = vec3(uEye.x * 3.33, 0.95, -2.2);
  vec3 pg = gp - vPos;
  float gd = length(pg);
  vec3 Lg = pg / max(gd, 0.001);
  float att = 1.0 / (1.0 + 0.16 * gd * gd);
  vec3 Hg = normalize(V + Lg);
  float ndl = max(dot(N, L), 0.0);
  float ndl2 = max(dot(N, L2), 0.0);
  float ndlg = max(dot(N, Lg), 0.0);
  float ndv = max(dot(N, V), 0.0);
  float ndh = max(dot(N, H), 0.0);
  float ndhg = max(dot(N, Hg), 0.0);
  float metal = uMat.x;
  float rough = uMat.y;
  float em = uMat.z;
  float fl = uMat.w;
  vec3 base = uColor.rgb;
  vec3 rimTint = vec3(0.22, 0.74, 0.97);
  vec3 gateTint = vec3(0.20, 0.83, 0.60);
  if (vPos.y < 0.08) {
    float gx = abs(fract(vPos.x * 0.869) - 0.5);
    float gz = abs(fract(vPos.z * 0.25 - uTime * 0.7) - 0.5);
    float gl = smoothstep(0.47, 0.50, max(gx, gz));
    base = mix(base, vec3(0.93, 0.61, 0.04) * 0.34, gl * 0.55);
    float r1 = smoothstep(0.22, 0.0, abs(abs(vPos.x) - 1.15));
    float r2 = smoothstep(0.26, 0.0, abs(abs(vPos.x) - 3.40));
    base += rimTint * (r1 + r2) * 0.14;
    float pz = smoothstep(1.15, 0.0, abs(vPos.z + 2.2));
    float bar = smoothstep(0.14, 0.0, abs(vPos.z + 2.2));
    base += gateTint * (pz * 0.16 + bar * (0.45 + 0.15 * sin(uTime * 6.0)));
    float ch = smoothstep(0.42, 0.50, abs(fract((vPos.z + abs(fract(vPos.x * 0.435 + 0.5) - 0.5) * 2.2) * 0.35 - uTime * 0.9) - 0.5)) * smoothstep(3.4, 2.8, abs(vPos.x));
    base += rimTint * ch * 0.14;
    base += gateTint * exp(-dot(vPos.xz - gp.xz, vPos.xz - gp.xz) * 0.22) * 0.22;
    base+=rimTint*smoothstep(2.6, 0.0, abs(vPos.x))*(0.10 + 0.04 * sin(uTime * 3.0 + vPos.z * 0.25));
    base+=mix(rimTint,gateTint,.5)*smoothstep(.35,0.,abs(fract(vPos.z*.08-uTime*.45)-.5))*.12;
  }
  vec3 F0 = mix(vec3(0.04), base, metal);
  vec3 F = F0 + (1.0 - F0) * pow(1.0 - ndv, 5.0);
  float ao = mix(0.68, 1.0, smoothstep(0.0, 0.45, vPos.y));
  vec3 hemi = mix(vec3(0.03, 0.08, 0.13), vec3(0.14, 0.22, 0.33), N.y * 0.5 + 0.5) * ao;
  vec3 spec=(ggx(ndh,rough)*F*ndl*0.72)+(ggx(ndhg,max(rough,0.12))*F*ndlg*att*0.85*gateTint);
  spec+=rimTint*pow(1.0-ndv,4.0)*smoothstep(0.12,0.0,vPos.y)*0.35;
  spec+=mix(rimTint,gateTint,.35)*pow(max(dot(reflect(-V,N),L2),0.),14.)*smoothstep(.12,0.,vPos.y)*smoothstep(3.4,0.,abs(vPos.x))*.32;
  vec3 irid=0.5+0.5*cos(6.283*(ndv*0.7+vec3(0.0,0.33,0.67)));
  spec+=irid*F*ndl*metal*0.22;
  spec+=vec3(1.0)*ggx(ndh,0.08)*ndl*(0.06+0.16*metal);
  spec+=mix(vec3(0.03,0.05,0.08),rimTint*.38,clamp(reflect(-V,N).y*.5+.5,0.,1.))*F*metal;
  vec3 diff=base*(1.0-metal)*(hemi+vec3(1.0,0.96,0.90)*ndl*0.88+rimTint*ndl2*0.34+gateTint*ndlg*att*0.55);
  float rim=pow(1.0-ndv,3.0);
  vec3 rimCol=rimTint*rim*0.60;
  float pulse=0.0;
  if (uRipple>0.01) {
    float d=abs(length(vec2(vPos.x,vPos.z+2.2))-(uRipple*14.0));
    pulse=smoothstep(0.85,0.0,d)*(1.0-uRipple)*0.65;
    pulse+=smoothstep(0.45,0.0,abs(d-0.75))*(1.0-uRipple)*0.35;
  }
  float vein=em>0.12?(0.86+0.14*sin(vPos.z*5.0-uTime*9.0)):1.0;
  float holo=em>0.35?(0.88+0.12*sin(vPos.y*28.0-uTime*14.0)):1.0;
  vec3 col=diff+spec+rimCol+base*(em*vein*holo+fl*0.28+pow(1.0-ndv,3.5)*(em>0.35?0.42:0.0))+mix(rimTint,gateTint,0.45)*pulse;
  col+=base*max(em-.55,0.)*.34;
  col+=vec3(rimTint.r*.9,rimTint.g,gateTint.b+.4)*pow(1.-ndv,4.)*metal*.22;
  if (vPos.y > 4.10 && N.y < -0.5) {
    col+=rimTint*smoothstep(3.8,0.6,abs(vPos.x))*(0.48+0.12*sin(uTime*3.0+vPos.z*0.25));
  }
  float dist=length(uEye-vPos);
  float fog=clamp((dist-10.0)/36.0,0.0,1.0);
  float shaft=smoothstep(4.5,0.0,abs(vPos.x))*smoothstep(12.0,34.0,-vPos.z)*0.22;
  vec3 fogCol=mix(vec3(0.020,0.098,0.145),rimTint*0.20,smoothstep(14.0,38.0,-vPos.z))+rimTint*shaft;
  fogCol+=gateTint*smoothstep(3.2,0.0,length(vec2(vPos.x,vPos.y - 1.6)))*smoothstep(18.0,34.0,-vPos.z)*0.24;
  fogCol+=rimTint*smoothstep(0.42,0.50,abs(fract(vPos.z*0.12-uTime*0.18)-0.5))*smoothstep(8.0,28.0,-vPos.z)*0.14;
  col=mix(col,fogCol,fog);
  col*=1.0-0.16*smoothstep(0.55,0.96,abs(V.x));
  fragColor=vec4(pow(aces(max(col,vec3(0.0))),vec3(0.4545)),uColor.a);
}
"#;
