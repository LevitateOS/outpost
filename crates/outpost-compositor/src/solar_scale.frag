#version 300 es
precision highp float;
precision highp int;
uniform sampler2D source_image;
uniform vec2 offset;
uniform vec4 bounds;
out vec4 result;
vec4 fetch(ivec2 p,ivec2 size) {
    if(any(lessThan(p,ivec2(0)))||any(greaterThanEqual(p,size)))return vec4(0);
    return texelFetch(source_image,p,0);
}
void main(){
    ivec2 size=textureSize(source_image,0);
    vec2 f=(gl_FragCoord.xy+offset-bounds.xy)/bounds.zw*vec2(size)-0.5;
    ivec2 a=ivec2(floor(f));vec2 t=fract(f);
    result=mix(mix(fetch(a,size),fetch(a+ivec2(1,0),size),t.x),mix(fetch(a+ivec2(0,1),size),fetch(a+ivec2(1,1),size),t.x),t.y);
}
