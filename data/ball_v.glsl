#version 330
uniform vec3 O,F,X,Y,L;uniform vec2 R,Ce;uniform float K,T;uniform int shade;uniform vec4 G;uniform vec3 Back;uniform float gloss;
vec4 see(vec3 p){if(shade==1)p=p-L*((dot(p,G.xyz)-G.w)/dot(L,G.xyz));vec3 d=p-O;float z=max(dot(d,F),.05),q=K/z;return vec4(Ce+vec2(dot(d,X),-dot(d,Y))*q,z,q);}
vec4 put(vec2 s,float z){return vec4(s.x/R.x*2.-1.,1.-s.y/R.y*2.,clamp(z/40.,0.,1.)*2.-1.,1);}
float h1(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
float noise(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h1(i),h1(i+vec2(1,0)),f.x),mix(h1(i+vec2(0,1)),h1(i+vec2(1,1)),f.x),f.y);}
float light(vec3 n,vec3 see){float side=clamp(-dot(n,see),0.,1.),d=max(dot(n,L),0.),back=clamp(dot(n,Back),0.,1.);return .10+.92*pow(d,1.1)+.26*side*side+pow(1.-side,2.2)*(.22+1.1*back);}
in vec2 q;in vec3 at;in vec3 size;in vec3 a0;in vec3 a1;in vec3 a2;in vec3 col;in float kind;out vec2 p;flat out vec3 c,h,A0,A1,A2,Co;flat out float K_;
void main(){vec4 s=see(at);float g=max(size.x,max(size.y,size.z))*s.w*(shade==1?2.2:1.3)+3.;p=s.xy+(q*2.-1.)*g;c=at;h=size;A0=a0;A1=a1;A2=a2;Co=col;K_=kind;gl_Position=put(p,1.);}