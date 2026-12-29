#version 330
uniform sampler2D cells,font,tone,dark;uniform vec2 cell,off;uniform float bright,clear;uniform int back;uniform float day,torn,tick;uniform vec2 open;uniform vec3 night,silk;out vec4 o;
float rnd(vec2 p){vec3 q=fract(p.xyx*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
vec2 F;
float ink(ivec2 p){vec2 q=vec2(p)-off;ivec2 c=ivec2(floor(q/cell)),n=textureSize(cells,0);if(c.x<0||c.y<0||c.x>=n.x||c.y>=n.y)return 0.;vec4 v=texelFetch(cells,c,0);ivec2 i=ivec2(q-vec2(c)*cell);return (v.a<0.?min(1.,max(v.r,max(v.g,v.b))*1.7):1.)*texelFetch(font,ivec2(int(abs(v.a)+.5)*int(cell.x)+i.x,int(cell.y)-1-i.y),0).r;}
int k0(ivec2 c){return abs(texelFetch(cells,c,0).a)>.5?1:0;}
float mean(sampler2D t,vec2 p,float want){float s=0.,n=0.;ivec2 c=ivec2(floor(p));for(int y=-2;y<3;y++)for(int x=-2;x<3;x++){vec4 q=texelFetch(t,c+ivec2(x,y),0);float w=exp(-dot(vec2(x,y),vec2(x,y))*(.35+1.0*open.x));s+=w*(want>.5?step(.015,q.a):q.r);n+=w;}return s/n;}
// bad signal: whole rows of letters slip aside, some change, some are lost
void look(){F=gl_FragCoord.xy;float R=floor((F.y-off.y)/cell.y),slip=0.;if(torn>0.){float band=floor((R+floor(tick*3.7))/3.);if(rnd(vec2(band,tick))<torn*.75)slip=(rnd(vec2(band,tick+9.))-.5)*16.*torn;if(rnd(vec2(R,tick+4.))<torn*.35)slip+=(rnd(vec2(R,tick+2.))-.5)*7.;F.x+=floor(slip)*cell.x;}vec2 p=F-off;ivec2 c=ivec2(floor(p/cell)),n=textureSize(cells,0);o=vec4(0);if(c.x<0||c.y<0||c.x>=n.x||c.y>=n.y)return;vec4 q=texelFetch(cells,c,0);bool lost=false;if(torn>0.&&abs(q.a)>.5){float r=rnd(vec2(c)+tick*13.);lost=r<torn*.45;if(r>1.-torn*.4)q.a=1.+floor(rnd(vec2(c)-tick)*93.);if(abs(slip)>.5)q.rgb=mix(q.rgb,slip>0.?vec3(.25,1.,.85):vec3(1.,.25,.45),.55*min(1.,torn))*(1.+.5*torn);}ivec2 i=ivec2(p-vec2(c)*cell);float g=lost?0.:texelFetch(font,ivec2(int(abs(q.a)+.5)*int(cell.x)+i.x,int(cell.y)-1-i.y),0).r;vec2 u=p/cell*vec2(3.,6.);
 float any_=float(k0(c));ivec2 w0=ivec2(floor(u));for(int y=-3;y<4;y+=3)for(int x=-3;x<4;x+=3)any_+=texelFetch(tone,w0+ivec2(x,y),0).a+texelFetch(dark,w0+ivec2(x,y),0).r;if(any_<=0.)return; // nothing near: most of the canvas
 float b=.93*smoothstep(.25,.75,mean(tone,u,1.)),d=.42*mean(dark,u,0.);if(back==0){b=0.;d*=.6;}if(back==1||back==4){b=0.;ivec2 P=ivec2(F);for(int y=-1;y<2;y++)for(int x=-1;x<2;x++)b=max(b,ink(P+ivec2(x,y)));b=max(b*.85,back==4?day*.97*smoothstep(.12-.09*open.x,.50-.30*open.x,mean(tone,u,1.)):0.);if(lost)b=0.;}
 d*=1.-.45*open.x; // 0 bare letters, 1 letters with a thin dark edge, 2 a dark body, 3 the animal's own colour under the letters
 float N=back==4?night.x*(1.-day):0.; // a small one on a dark wall: thicker, brighter letters over a faint ground of its own colour
 vec3 rgb=min(vec3(1),pow(q.rgb,vec3(.82))*(1.45+1.45*open.y*(4.-3.*day)))*g;if(N>0.){float mx=max(q.r,max(q.g,q.b));vec3 lit=min(vec3(1),pow(q.rgb,vec3(.82))*(1.45+1.45*open.y*(4.-3.*day)));lit*=clamp(night.z/max(max(lit.r,max(lit.g,lit.b)),.01),1.,2.6);rgb=mix(rgb,min(vec3(1),lit)*min(1.,g*1.5),N);} /* on a dark wall the letters alone carry the small one */o=vec4(rgb,max(max(rgb.r,max(rgb.g,rgb.b)),max(b,d)));
 if(back==4&&day>0.){vec3 s=vec3(0);float n=0.;ivec2 k=ivec2(floor(u));for(int y=-2;y<3;y++)for(int x=-1;x<2;x++){vec4 t=texelFetch(tone,k+ivec2(x,y),0);if(t.a>.015){float w=exp(-float(x*x)*.9-float(y*y)*.35);n+=w;s+=w*t.rgb*(.05+.20*t.a);}}if(n>0.)o.rgb=max(o.rgb,s/n*b*day*(1.+open.y));}
 if(N>0.){vec3 s=vec3(0);float n=0.,m=0.;ivec2 k=ivec2(floor(u));for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){vec4 t=texelFetch(tone,k+ivec2(x,y),0);float w=exp(-float(x*x)*.7-float(y*y)*.5);m+=w;if(t.a>.015&&distance(t.rgb,silk)>.02){n+=w;s+=w*t.rgb;}}float cv=smoothstep(.10,.42,n/m)*N;float mx=max(s.r,max(s.g,s.b));if(cv>0.&&(silk.r<0.||mx>0.) /* the black rim round a thread is no animal */){vec3 h=mx>.001?s/mx:vec3(1);h=mix(vec3(dot(h,vec3(.3,.6,.1))),h,1.15);h=clamp(h,0.,1.);o.rgb=max(o.rgb,h*(1.6-.75*dot(h,vec3(.3,.6,.1)))*night.y*cv); /* a grey or black animal gets less of it, or it looks chalked */o.a=max(o.a,.94*cv);}} // lines that hold together
 // back 5, the cellar spider: its own colour, half through, letters only as a grain. Red above 1.5 marks a pale trace, green above 1.5 the body
 if(back==5){vec2 px=vec2(3.,6.)/cell;vec3 s=vec3(0);float n=0.,m=0.,body=0.,near=0.,far=0.,sh=0.;
  for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){vec4 t=texelFetch(tone,ivec2(floor(u+vec2(x,y)*.36*px)),0);m+=1.;if(t.a>.028){float w=1.;if(t.r>1.5){t.r-=2.;w=.34;}if(t.g>1.5){t.g-=2.;body+=1.;}n+=w;s+=w*t.rgb*(.80+.34*min(1.,t.a));}sh+=texelFetch(dark,ivec2(floor(u+vec2(x,y)*.6*px)),0).r;}
  for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){vec4 t=texelFetch(tone,ivec2(floor(u+vec2(x,y)*1.15*px)),0);if(t.a>.028&&t.r<1.5){near=1.;if(t.g>1.5)far=1.;}}
  float c=n/m,isb=smoothstep(.0,.5,body/m);vec3 col=n>0.?clamp(s/n,0.,1.):vec3(0);col*=mix(mix(1.40,.90,isb),mix(1.,1.,isb),day);
  float a=min(1.,c*mix(1.5,1.35,isb))*mix(.90,.98,isb)*mix(.44+1.0*g,.52+.82*g,isb);col*=mix(.85+.40*g,.58+.85*g,isb);float e=(1.-min(1.,c*1.5))*near*mix(.07,.55,far)*day;float back_=max(e,.08*sh/m*day);if(torn>0.){float k=min(1.,torn);vec3 lc=min(col*1.4+vec3(.16,.13,.09),vec3(1));if(abs(slip)>.5)lc=mix(lc,slip>0.?vec3(.25,1.,.85):vec3(1.,.25,.45),.5);a=mix(a,min(1.,g*2.4)*max(near*.85,smoothstep(0.,.12,c)),k);col=mix(col,lc,k);back_*=1.-k;} /* a fright, or coming out of letters: it falls apart into the signs it is made of */
  o=vec4(col*a+vec3(.20,.14,.09)*(1.-a)*e,a+(1.-a)*back_);}
 if(back==3){vec3 s=vec3(0);float n=0.,m=0.;ivec2 k=ivec2(floor(u));for(int y=-2;y<3;y++)for(int x=-1;x<2;x++){vec4 t=texelFetch(tone,k+ivec2(x,y),0);float w=exp(-float(x*x)*.9-float(y*y)*.35);m+=w;if(t.a>.015){n+=w;s+=w*t.rgb*(.13+.62*t.a);}}
  if(n>0.)s/=n;float a=smoothstep(.22,.62,n/m);vec3 h=q.rgb/max(max(q.r,max(q.g,q.b)),.01);h=mix(vec3(dot(h,vec3(.3,.6,.1))),h,1.25);vec3 e=mix(s,max(s,h*(.30+.85*max(q.r,max(q.g,q.b)))),g*.62);o=vec4(clamp(e,0.,1.)*a,a+(1.-a)*d*.85);}
}
// the whirl: letters along the circle the body has just been round, thick at the body and thinning out to the tail
uniform vec2 rc;uniform vec4 ra,rt;uniform float rtick;
vec4 ring(){vec2 p=gl_FragCoord.xy-off,c=floor(p/cell),d=(c+.5)*cell-rc;float det=ra.x*ra.w-ra.z*ra.y;if(abs(det)<1.)return vec4(0);
 vec2 u=vec2(d.x*ra.w-ra.z*d.y,ra.x*d.y-d.x*ra.y)/det;float t=mod((rt.x-atan(u.y,u.x))*rt.y,6.28318)/rt.w;if(t>1.)return vec4(0);
 float big=length(ra.xy),far=abs(length(u)-1.)*big,wide=max(mix(.34,.17,t)*big,3.5);if(far>wide)return vec4(0);
 if(rnd(c+7.)<.16+.45*t*t)return vec4(0);
 ivec2 i=ivec2(p-c*cell);int g=1+int(rnd(c*1.7+floor(rtick*.5+t*5.))*93.);float ink_=texelFetch(font,ivec2(g*int(cell.x)+i.x,int(cell.y)-1-i.y),0).r;
 float near=1.-t,a=rt.z*(.38+.62*near)*(1.-.30*far/wide)*min(1.,ink_*2.2+.06*near*near);
 vec3 col=mix(mix(vec3(.80,.62,.40),vec3(.96,.86,.64),near*near),mix(vec3(.50,.36,.20),vec3(.40,.26,.12),near),day);
 return vec4(col*a,a);}
void main(){look();if(back==5&&rt.z>0.)o+=ring()*(1.-o.a);vec2 Z=vec2(textureSize(cells,0))*cell;float e=gl_FragCoord.x-off.x;e=min(e,Z.x-e);o*=smoothstep(0.,Z.x*(Z.y>Z.x*1.2?.24:.05),e); // nothing may end at the edge of the picture: a cut thread shows the frame
 o.a=max(o.a,min(1.,max(o.r,max(o.g,o.b))*bright));o=vec4(min(o.rgb*bright,vec3(o.a)),o.a)*clear;} // bright: how much light; clear: how much of it all is there
