#version 330
uniform vec3 O,F,X,Y,L;uniform vec2 R,Ce;uniform float K,T;uniform int shade;uniform vec4 G;uniform vec3 Back;uniform float gloss;
vec4 see(vec3 p){if(shade==1)p=p-L*((dot(p,G.xyz)-G.w)/dot(L,G.xyz));vec3 d=p-O;float z=max(dot(d,F),.05),q=K/z;return vec4(Ce+vec2(dot(d,X),-dot(d,Y))*q,z,q);}
vec4 put(vec2 s,float z){return vec4(s.x/R.x*2.-1.,1.-s.y/R.y*2.,clamp(z/40.,0.,1.)*2.-1.,1);}
float h1(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
float noise(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h1(i),h1(i+vec2(1,0)),f.x),mix(h1(i+vec2(0,1)),h1(i+vec2(1,1)),f.x),f.y);}
float light(vec3 n,vec3 see){float side=clamp(-dot(n,see),0.,1.),d=max(dot(n,L),0.),back=clamp(dot(n,Back),0.,1.);return .10+.92*pow(d,1.1)+.26*side*side+pow(1.-side,2.2)*(.22+1.1*back);}
in vec2 p;flat in vec4 A,B;flat in vec2 w;flat in vec3 Ca,Cb;flat in float id;out vec4 o;
void main(){vec2 d=B.xy-A.xy;float t=clamp(dot(p-A.xy,d)/max(dot(d,d),1e-5),0.,1.);vec2 k=p-A.xy-t*d;float r=mix(w.x,w.y,t),e=length(k)/r,z=mix(A.z,B.z,t);if(shade==1){if(e>1.)discard;o=vec4(1);gl_FragDepth=.5;return;}
 if(e>1.+1.5/r)discard;if(e>1.){o=vec4(0,0,0,.021);gl_FragDepth=(z+.10)/40.;return;}
 float s=sqrt(1.-e*e);vec3 n=(k.x*X-k.y*Y)/r-s*F;vec2 u=normalize(d);float across=dot(k,vec2(-u.y,u.x)),fur=noise(vec2(across*.75+id*7.,t*length(d)*.16+id*3.));o=vec4(mix(abs(Ca),abs(Cb),smoothstep(.45,.95,t)),clamp(gloss>.5?.13+.26*max(0.,dot(n,L))+.95*pow(max(0.,dot(n,normalize(L-F))),14.)+.42*pow(1.-s,2.)*(.3+clamp(dot(n,Back),0.,1.)):light(n,F)*(.42+1.05*fur),.03,1.));if(Ca.b<0.){o.a=clamp(o.a*1.55+.10,0.,1.);float q=mod(floor(id+.5),5.),spot=(q==0.||q==2.)?max(1.-smoothstep(.085,.125,abs(t-.34)),1.-smoothstep(.085,.125,abs(t-.74))):0.;o.rgb=mix(o.rgb,vec3(.16,.08,.03),spot);o.a=mix(o.a,.85,spot);} // the huntsman's dark speckles
 float pale=smoothstep(.80,.88,min(o.r,min(o.g,o.b)));o.a=mix(o.a,max(min(o.a*1.25,1.),.50+.30*s+.12*fur),pale);gl_FragDepth=(z-s*r/A.w)/40.;} // white hair scatters light and is seen in the shade too