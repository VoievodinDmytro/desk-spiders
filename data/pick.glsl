#version 330
uniform sampler2D tone,shape,before;uniform int count,thin;uniform ivec2 move,cell0;uniform float fade,trail,tick;uniform vec2 rim;out vec4 O;
float rnd(vec3 p){p=fract(p*vec3(.1031,.1030,.0973));p+=dot(p,p.yxz+33.33);return fract((p.x+p.y)*p.z);}
// where the animal was a moment ago its letters stay and go out; a letter below zero is such a ghost, its light is its life
vec4 ghost(ivec2 c){ivec2 k=c+move,n=textureSize(before,0);if(k.x<0||k.y<0||k.x>=n.x||k.y>=n.y)return vec4(0);vec4 q=texelFetch(before,k,0);if(abs(q.a)<.5)return vec4(0);vec3 w=vec3(vec2(c.x+cell0.x,c.y-cell0.y),tick);
 // on a quick run the cloud is longer than the canvas: near its border letters go out one by one, or they would end in a straight line
 if(rnd(w+9.)<smoothstep(.62,.97,length(((vec2(c)+.5)/vec2(n)*2.-1.)*rim)))return vec4(0);
 if(q.a>0.){if(rnd(w)>trail)return vec4(0);q.rgb*=.85;}q.rgb*=fade*(.90+.1*rnd(w+7.));if(max(q.r,max(q.g,q.b))<.05)return vec4(0);float a=abs(q.a);if(rnd(w+3.)<.10)a=1.+floor(rnd(w+5.)*float(count-2));return vec4(q.rgb,-a);}
void main(){ivec2 c=ivec2(gl_FragCoord.xy);float v[20];v[18]=0.;v[19]=0.;float body=0.,top=0.,sum=0.,least=1.;vec3 col=vec3(0);
 for(int j=0;j<6;j++)for(int i=0;i<3;i++){vec4 q=texelFetch(tone,ivec2(c.x*3+i,c.y*6+5-j),0);if(q.a>.02)body+=1.;float a=min(1.,abs(q.a));v[j*3+i]=a;top=max(top,a);least=min(least,a);sum+=a;col+=q.rgb*a;}
 if(top<.035){O=ghost(c);return;}col/=sum;bool solid=body>2.5,even=solid&&least>.30&&top-least<.14;float low=solid?.36:0.,best=1e9,k=0.;int at=0,n=even?thin+14:solid?count:thin,old=int(abs(texelFetch(before,clamp(c+move,ivec2(0),textureSize(before,0)-1),0).a)+.5);vec4 V[5];for(int i=0;i<5;i++)V[i]=vec4(v[i*4],v[i*4+1],v[i*4+2],v[i*4+3]);
 for(int g=even?thin:0;g<n;g++){float d=0.;for(int i=0;i<5;i++)d+=dot(V[i],texelFetch(shape,ivec2(i,g),0));float p=texelFetch(shape,ivec2(5,g),0).r,a=clamp(d/p,low,1.),e=a*a*p-2.*a*d;if(g==old)e-=abs(e)*.05;if(e<best){best=e;k=a;at=g;}}
 float q=sum/18.;if(solid){col=mix(col*.32,col*1.15,clamp((q-.05)/.50,0.,1.));col+=(1.-min(col,vec3(1)))*clamp(top-.86,0.,1.)*1.6;}O=vec4(clamp(col,0.,1.)*pow(k,solid?.55:.8),at);}