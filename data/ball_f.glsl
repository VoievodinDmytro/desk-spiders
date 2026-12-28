#version 330
uniform vec3 O,F,X,Y,L;uniform vec2 R,Ce;uniform float K,T;uniform int shade;uniform vec4 G;uniform vec3 Back;uniform float gloss;
vec4 see(vec3 p){if(shade==1)p=p-L*((dot(p,G.xyz)-G.w)/dot(L,G.xyz));vec3 d=p-O;float z=max(dot(d,F),.05),q=K/z;return vec4(Ce+vec2(dot(d,X),-dot(d,Y))*q,z,q);}
vec4 put(vec2 s,float z){return vec4(s.x/R.x*2.-1.,1.-s.y/R.y*2.,clamp(z/40.,0.,1.)*2.-1.,1);}
float h1(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
float noise(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h1(i),h1(i+vec2(1,0)),f.x),mix(h1(i+vec2(0,1)),h1(i+vec2(1,1)),f.x),f.y);}
float light(vec3 n,vec3 see){float side=clamp(-dot(n,see),0.,1.),d=max(dot(n,L),0.),back=clamp(dot(n,Back),0.,1.);return .10+.92*pow(d,1.1)+.26*side*side+pow(1.-side,2.2)*(.22+1.1*back);}
uniform vec3 Edge,Sign;in vec2 p;flat in vec3 c,h,A0,A1,A2,Co;flat in float K_;out vec4 o;
void main(){vec2 u=(p-Ce)/K;vec3 d=u.x*X-u.y*Y+F,o0=O;if(shade==1){o0=O+d*((G.w-dot(O,G.xyz))/dot(d,G.xyz));d=L;}mat3 M=transpose(mat3(A0,A1,A2));vec3 a=M*(o0-c)/h,e=M*d/h;float A=dot(e,e),B=dot(e,a),D=B*B-A*(dot(a,a)-1.);if(D<=0.)discard;if(shade==1){o=vec4(1);gl_FragDepth=.5;return;}
 float t=(-B-sqrt(D))/A;vec3 q=a+e*t,n=normalize(transpose(M)*(q/h)),v3=normalize(d);float v=light(n,v3),g=0.;vec3 C=Co;
 if(K_==0.){float r=length(q.xy),an=atan(q.y,q.x);v*=.62+.38*smoothstep(.0,.35,abs(sin(an*4.))+.35-.35*smoothstep(.2,.9,r));v*=.80+.40*noise(q.xy*vec2(9.,9.));C=mix(C,Edge,smoothstep(.70,.93,r));v*=1.+.55*smoothstep(.72,.95,r);if(length(q.xy-vec2(-.12,0.))<.13)v*=.25;}
 if(K_==1.){v*=.45+.95*noise(vec2(atan(q.y,q.z)*13.,q.x*5.));}
 if(K_>=3.&&K_<4.5){vec3 r=reflect(v3,n);float f=pow(1.-clamp(-dot(n,v3),0.,1.),2.6),up=dot(r,L);v=.10+.20*max(0.,dot(n,L))+.62*f*(.35+.9*clamp(dot(n,Back)+.3,0.,1.))+smoothstep(.80,.93,up)*.85+.16*smoothstep(.1,.7,up);C=mix(C,vec3(.92,.95,1.),smoothstep(.80,.95,up)*.8); // black lacquer: only the sky in it is seen
  if(K_==3.){float x=q.x-.02,w=abs(x);if(q.z<0.&&w<.50&&abs(q.y)<.055+.62*w*smoothstep(.56,.40,w)){C=Sign;v=.62+.30*max(0.,dot(n,L))+.4*smoothstep(.84,.95,up);}
   if(q.z>0.&&abs(q.y)<.13&&q.x<.1&&sin(q.x*15.)>.1){C=Sign;v=max(v,.6);}}}
 if(K_==5.){float w=.40+.17*cos(q.x*5.6+.4)-.25*smoothstep(.3,.95,q.x),e=abs(q.y)-w,sad=smoothstep(.05,-.05,e);v*=.66+.62*noise(q.xy*vec2(13.,13.)+3.);C=mix(C,C*vec3(.62,.55,.62),sad);v*=mix(1.12,.62,sad);float b=exp(-e*e*260.)*step(-.92,q.x);C=mix(C,Edge,b*.8);v+=.30*b;if(q.x<.05)v*=.72+.28*smoothstep(.0,.5,abs(sin(q.x*13.)));} // one body in rings, with a dark saddle
 vec3 film=.5+.5*cos(6.2832*(vec3(.02,.36,.62)+dot(n,v3)*1.15+q.x*.35+T*.045)); // a thin film: the colour depends on the angle, and slowly runs
 if(K_==9.){float f=1.-clamp(-dot(n,v3),0.,1.);v*=.40+.55*noise(q.xy*vec2(8.,8.));C+=film*(.03+.34*pow(f,1.8));}
 if(K_==8.){float f=1.-clamp(-dot(n,v3),0.,1.);C=mix(vec3(.10,.80,.48),film,.55);v=.12+.62*pow(max(dot(n,L),0.),1.5)+.45*f*f+.18*noise(q.xy*14.);}
 if(K_==6.){float f=1.-clamp(-dot(n,v3),0.,1.);C+=film*(.05+.42*pow(f,1.6));v*=.55+.75*noise(vec2(atan(q.y,q.z)*11.,q.x*6.));float s=min(length((q.xy-vec2(-.02,0.))*vec2(.80,.72)),min(length((q.xy-vec2(-.52,.30))*vec2(1.2,1.2)),length((q.xy-vec2(-.52,-.30))*vec2(1.2,1.2))));s=min(s,abs(q.x-.80)*1.6+.03);if(q.z>-.1){float w=smoothstep(.20,.13,s);C=mix(C,vec3(1.,.94,.82),w);v=mix(v,max(v*1.35,.80),w);}} // a velvet back with pale spots
 vec3 sheen=.5+.5*cos(6.2832*(vec3(.02,.36,.62)+dot(n,v3)*.55+q.x*.80+q.y*.65));sheen=clamp(mix(vec3(dot(sheen,vec3(.3,.6,.1))),sheen,1.35),0.,1.); // the film on an eye: only the angle changes its colour, it gives no light of its own
 if(K_==7.){float e1=1.-clamp(-dot(n,v3),0.,1.);v=.0301+.10*smoothstep(.75,1.,e1);C=vec3(.80,.82,.84);vec2 go=(Co.xy-.5)*2.;float d=length(q.yz-vec2(go.x,go.y));float lit=smoothstep(.95,1.30,d)*smoothstep(.10,.40,length(go))*step(0.,q.x);C=mix(C,sheen,.75*smoothstep(.35,.85,e1));v+=.26*pow(e1,1.6);C=mix(C,vec3(.80,.50,.20),lit*.7);v+=.13*lit; /* the retina looks aside: honey shows in the glass; straight at you the eye is black */ if(dot(n,normalize(-v3+vec3(-.42,.0,.55)))>.945){v=1.;C=vec3(1);}} // a big eye: a drop of black lacquer with the lamp in it
 if(K_==2.&&Co.b>1.5){float w=clamp((Co.b-2.)/.25,0.,1.),e2=1.-clamp(-dot(n,v3),0.,1.);C=sheen;v=.04+mix(.20+.55*e2,.72+.24*e2,w);if(dot(n,normalize(-v3+vec3(-.42,.0,.55)))>.90){v=1.;C=vec3(1);}} // the front eyes: black drops with a glint and a film at the rim; when it watches something the film spreads over the whole eye
 else if(K_==2.){vec3 r=reflect(v3,n);v=.05+.25*pow(1.-clamp(-dot(n,v3),0.,1.),2.);if(dot(r,normalize(vec3(-.35,-.45,.82)))>.80){v=1.;C=vec3(1);}}
 o=vec4(C,clamp(v,.03,1.));gl_FragDepth=t/40.;}