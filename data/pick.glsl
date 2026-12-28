#version 330
uniform sampler2D tone,shape,before;uniform int count,thin;uniform ivec2 move;out vec4 O;
void main(){ivec2 c=ivec2(gl_FragCoord.xy);float v[20];v[18]=0.;v[19]=0.;float body=0.,top=0.,sum=0.,least=1.;vec3 col=vec3(0);
 for(int j=0;j<6;j++)for(int i=0;i<3;i++){vec4 q=texelFetch(tone,ivec2(c.x*3+i,c.y*6+5-j),0);if(q.a>.02)body+=1.;float a=min(1.,abs(q.a));v[j*3+i]=a;top=max(top,a);least=min(least,a);sum+=a;col+=q.rgb*a;}
 if(top<.035){O=vec4(0);return;}col/=sum;bool solid=body>2.5,even=solid&&least>.30&&top-least<.14;float low=solid?.36:0.,best=1e9,k=0.;int at=0,n=even?thin+14:solid?count:thin,old=int(texelFetch(before,clamp(c+move,ivec2(0),textureSize(before,0)-1),0).a+.5);vec4 V[5];for(int i=0;i<5;i++)V[i]=vec4(v[i*4],v[i*4+1],v[i*4+2],v[i*4+3]);
 for(int g=even?thin:0;g<n;g++){float d=0.;for(int i=0;i<5;i++)d+=dot(V[i],texelFetch(shape,ivec2(i,g),0));float p=texelFetch(shape,ivec2(5,g),0).r,a=clamp(d/p,low,1.),e=a*a*p-2.*a*d;if(g==old)e-=abs(e)*.05;if(e<best){best=e;k=a;at=g;}}
 float q=sum/18.;if(solid){col=mix(col*.32,col*1.15,clamp((q-.05)/.50,0.,1.));col+=(1.-min(col,vec3(1)))*clamp(top-.86,0.,1.)*1.6;}O=vec4(clamp(col,0.,1.)*pow(k,solid?.55:.8),at);}