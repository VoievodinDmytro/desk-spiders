#version 330
uniform sampler2D cells,font,tone,dark;uniform vec2 cell,off;uniform float bright,clear;uniform int back;uniform float day;out vec4 o;
float ink(ivec2 p){vec2 q=vec2(p)-off;ivec2 c=ivec2(floor(q/cell)),n=textureSize(cells,0);if(c.x<0||c.y<0||c.x>=n.x||c.y>=n.y)return 0.;vec4 v=texelFetch(cells,c,0);ivec2 i=ivec2(q-vec2(c)*cell);return texelFetch(font,ivec2(int(v.a+.5)*int(cell.x)+i.x,int(cell.y)-1-i.y),0).r;}
int k0(ivec2 c){return texelFetch(cells,c,0).a>.5?1:0;}
float mean(sampler2D t,vec2 p,float want){float s=0.,n=0.;ivec2 c=ivec2(floor(p));for(int y=-2;y<3;y++)for(int x=-2;x<3;x++){vec4 q=texelFetch(t,c+ivec2(x,y),0);float w=exp(-dot(vec2(x,y),vec2(x,y))*.35);s+=w*(want>.5?step(.015,q.a):q.r);n+=w;}return s/n;}
void look(){vec2 p=gl_FragCoord.xy-off;ivec2 c=ivec2(floor(p/cell)),n=textureSize(cells,0);o=vec4(0);if(c.x<0||c.y<0||c.x>=n.x||c.y>=n.y)return;vec4 q=texelFetch(cells,c,0);ivec2 i=ivec2(p-vec2(c)*cell);float g=texelFetch(font,ivec2(int(q.a+.5)*int(cell.x)+i.x,int(cell.y)-1-i.y),0).r;vec2 u=p/cell*vec2(3.,6.);
 float any_=float(k0(c));ivec2 w0=ivec2(floor(u));for(int y=-3;y<4;y+=3)for(int x=-3;x<4;x+=3)any_+=texelFetch(tone,w0+ivec2(x,y),0).a+texelFetch(dark,w0+ivec2(x,y),0).r;if(any_<=0.)return; // nothing near: most of the canvas
 float b=.93*smoothstep(.25,.75,mean(tone,u,1.)),d=.42*mean(dark,u,0.);if(back==0){b=0.;d*=.6;}if(back==1||back==4){b=0.;ivec2 P=ivec2(gl_FragCoord.xy);for(int y=-1;y<2;y++)for(int x=-1;x<2;x++)b=max(b,ink(P+ivec2(x,y)));b=max(b*.85,back==4?day*.97*smoothstep(.12,.50,mean(tone,u,1.)):0.);} // 0 bare letters, 1 letters with a thin dark edge, 2 a dark body, 3 the animal's own colour under the letters
 vec3 rgb=min(vec3(1),pow(q.rgb,vec3(.82))*1.45)*g;o=vec4(rgb,max(max(rgb.r,max(rgb.g,rgb.b)),max(b,d)));
 if(back==4&&day>0.){vec3 s=vec3(0);float n=0.;ivec2 k=ivec2(floor(u));for(int y=-2;y<3;y++)for(int x=-1;x<2;x++){vec4 t=texelFetch(tone,k+ivec2(x,y),0);if(t.a>.015){float w=exp(-float(x*x)*.9-float(y*y)*.35);n+=w;s+=w*t.rgb*(.05+.20*t.a);}}if(n>0.)o.rgb=max(o.rgb,s/n*b*day);}
 if(back==3){vec3 s=vec3(0);float n=0.,m=0.;ivec2 k=ivec2(floor(u));for(int y=-2;y<3;y++)for(int x=-1;x<2;x++){vec4 t=texelFetch(tone,k+ivec2(x,y),0);float w=exp(-float(x*x)*.9-float(y*y)*.35);m+=w;if(t.a>.015){n+=w;s+=w*t.rgb*(.13+.62*t.a);}}
  if(n>0.)s/=n;float a=smoothstep(.22,.62,n/m);vec3 h=q.rgb/max(max(q.r,max(q.g,q.b)),.01);h=mix(vec3(dot(h,vec3(.3,.6,.1))),h,1.25);vec3 e=mix(s,max(s,h*(.30+.85*max(q.r,max(q.g,q.b)))),g*.62);o=vec4(clamp(e,0.,1.)*a,a+(1.-a)*d*.85);}
}
void main(){look();vec2 Z=vec2(textureSize(cells,0))*cell;float e=gl_FragCoord.x-off.x;e=min(e,Z.x-e);o*=smoothstep(0.,Z.x*(Z.y>Z.x*1.2?.24:.05),e); // nothing may end at the edge of the picture: a cut thread shows the frame
 o.a=max(o.a,min(1.,max(o.r,max(o.g,o.b))*bright));o=vec4(min(o.rgb*bright,vec3(o.a)),o.a)*clear;} // bright: how much light; clear: how much of it all is there
