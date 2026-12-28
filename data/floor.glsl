#version 330
uniform vec3 O,F,X,Y,L;uniform vec2 R,Ce;uniform float K,T;uniform int shade;uniform vec4 G;uniform vec3 Back;uniform float gloss;
vec4 see(vec3 p){if(shade==1)p=p-L*((dot(p,G.xyz)-G.w)/dot(L,G.xyz));vec3 d=p-O;float z=max(dot(d,F),.05),q=K/z;return vec4(Ce+vec2(dot(d,X),-dot(d,Y))*q,z,q);}
vec4 put(vec2 s,float z){return vec4(s.x/R.x*2.-1.,1.-s.y/R.y*2.,clamp(z/40.,0.,1.)*2.-1.,1);}
float h1(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
float noise(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h1(i),h1(i+vec2(1,0)),f.x),mix(h1(i+vec2(0,1)),h1(i+vec2(1,1)),f.x),f.y);}
float light(vec3 n,vec3 see){float side=clamp(-dot(n,see),0.,1.),d=max(dot(n,L),0.),back=clamp(dot(n,Back),0.,1.);return .10+.92*pow(d,1.1)+.26*side*side+pow(1.-side,2.2)*(.22+1.1*back);}
uniform sampler2D beast,dark;uniform vec4 tap;uniform vec2 lamp;uniform float bare;out vec4 o;
float ground(vec2 p){mat2 r=mat2(.8,.6,-.6,.8);p=r*p*1.7;float s=0.,a=.5;for(int i=0;i<4;i++){s+=a*noise(p);p=r*p*2.13+3.7;a*=.52;}return s;}
void main(){ivec2 I=ivec2(gl_FragCoord.xy);vec4 b=texelFetch(beast,I,0);if(b.a>.02){o=b;return;}if(bare>.5){o=vec4(0);return;}vec2 p=vec2(gl_FragCoord.x,R.y-gl_FragCoord.y);vec2 u=(p-Ce)/K;vec3 d=u.x*X-u.y*Y+F;o=vec4(0);if(d.z>-.03)return;vec3 w=O+d*(-O.z/d.z);
 float sh=0.;for(int y=-2;y<3;y++)for(int x=-2;x<3;x++)sh+=texelFetch(dark,I+ivec2(x*2,y*2),0).r;sh/=25.;
 vec2 e=(w.xy-lamp)/vec2(4.6,3.9);float pool=exp(-dot(e,e)*1.25);float n=ground(w.xy),n2=ground(w.xy+vec2(.055,-.030));
 float v=pool*(.34+2.6*(n-n2)+.30*smoothstep(.5,.75,n));vec2 c=floor(w.xy*5.),f=fract(w.xy*5.)-.5;float s=h1(c+3.);if(s>.90){vec2 k=f-(vec2(h1(c),h1(c+7.))-.5)*.5;float r=.14+.22*h1(c+1.),q=length(k)/r;if(q<1.){vec3 nn=vec3(k/r,sqrt(1.-q*q));v=pool*(.12+.95*max(0.,dot(nn,L)));}else if(q<1.7&&dot(k,L.xy)<0.)v*=.3;}
 float ring=length(w.xy-tap.xy),age=T-tap.z;if(age<1.6)v+=.55*exp(-pow((ring-age*2.6)*5.,2.))*(1.-age/1.6);v*=1.-.93*min(1.,sh*1.25);
 vec2 cell=floor(gl_FragCoord.xy/vec2(3.,6.));float on=h1(floor(w.xy*34.));if(v<.02)return;o=vec4(mix(vec3(.38,.42,.66),vec3(.86,.74,.62),clamp(v*1.7,0.,1.)),-clamp(v,0.,1.)*(on<.30+v?.85:.18));}