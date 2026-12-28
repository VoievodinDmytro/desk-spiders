#version 330
uniform sampler2D cells,font;uniform vec2 cell,off;out vec4 o;
void main(){vec2 p=gl_FragCoord.xy-off;ivec2 c=ivec2(floor(p/cell)),n=textureSize(cells,0);if(c.x<0||c.y<0||c.x>=n.x||c.y>=n.y){o=vec4(0,0,0,1);return;}vec4 q=texelFetch(cells,c,0);ivec2 i=ivec2(p-vec2(c)*cell);o=vec4(q.rgb*texelFetch(font,ivec2(int(abs(q.a)+.5)*int(cell.x)+i.x,int(cell.y)-1-i.y),0).r,1);}