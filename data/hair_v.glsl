#version 330
uniform vec3 O,F,X,Y,L;uniform vec2 R,Ce;uniform float K,T;uniform int shade;uniform vec4 G;uniform vec3 Back;uniform float gloss;
vec4 see(vec3 p){if(shade==1)p=p-L*((dot(p,G.xyz)-G.w)/dot(L,G.xyz));vec3 d=p-O;float z=max(dot(d,F),.05),q=K/z;return vec4(Ce+vec2(dot(d,X),-dot(d,Y))*q,z,q);}
vec4 put(vec2 s,float z){return vec4(s.x/R.x*2.-1.,1.-s.y/R.y*2.,clamp(z/40.,0.,1.)*2.-1.,1);}
float h1(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
float noise(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h1(i),h1(i+vec2(1,0)),f.x),mix(h1(i+vec2(0,1)),h1(i+vec2(1,1)),f.x),f.y);}
float light(vec3 n,vec3 see){float side=clamp(-dot(n,see),0.,1.),d=max(dot(n,L),0.),back=clamp(dot(n,Back),0.,1.);return .10+.92*pow(d,1.1)+.26*side*side+pow(1.-side,2.2)*(.22+1.1*back);}
uniform vec3 Edge;in vec2 q;in vec4 s0;in vec4 s1;in vec3 hc;uniform vec4 La[50],Lb[50];uniform vec3 Lc[50],Ld[50],Bp[24],Bs[24];uniform mat3 Bm[24];uniform float bare_;out vec4 C;
void main(){vec3 a,b,c,n;float v;int i=int(s0.x);if(s1.w<.5){vec3 A=La[i].xyz,E=Lb[i].xyz,d=normalize(E-A),n1=normalize(cross(d,vec3(.13,.21,1.))),n2=cross(d,n1);n=n1*cos(s0.z)+n2*sin(s0.z);a=mix(A,E,s0.y)+n*mix(La[i].w,Lb[i].w,s0.y)*.92;b=a+(n+d*s1.y)*s1.x*.75;c=mix(abs(mix(Lc[i],Ld[i],s0.y)),mix(vec3(.95,.72,.45),Edge,step(.001,abs(Edge.g-.70))),.5);float f=1.-abs(dot(n,F));v=s1.z*(.30+.75*f*f)*(.65+.35*n.z);}
 else{mat3 M=Bm[i];a=Bp[i]+M*(s0.yzw*Bs[i]);n=normalize(M*(s0.yzw/Bs[i]));b=a+(n*.55-M[0]*.85+vec3(0,0,-.12))*s1.x;c=hc;float f=1.-abs(dot(n,F));v=s1.z*(.20+.75*f*f)*(.6+.4*n.z);}
 b=a+(b-a)*(1.-.6*bare_);v*=1.-bare_;vec4 A=see(a),B=see(b);vec2 d=B.xy-A.xy;d/=max(length(d),.01);vec2 k=vec2(-d.y,d.x);C=vec4(c,v*mix(.55,1.,q.x));gl_Position=put(mix(A.xy,B.xy,q.x)+k*(q.y-.5)*1.05,mix(A.z,B.z,q.x)-.03);}