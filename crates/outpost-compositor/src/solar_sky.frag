#version 300 es
precision highp float;
precision highp int;
uniform sampler2D sky_map;
uniform vec2 viewport;
uniform vec3 camera_right, camera_up, camera_forward;
uniform float zoom,bend,exposure;
out vec4 result;
const float PI=3.141592653589793;
float angle(float y,float x) {
    float ax=abs(x),ay=abs(y),a=min(ax,ay)/max(max(ax,ay),1e-30),s=a*a;
    float v=((-0.0464964749*s+0.15931422)*s-0.327622764)*s*a+a;
    if(ay>ax)v=PI*0.5-v;if(x<0.0)v=PI-v;return y<0.0?-v:v;
}
vec3 sky_pixel(vec2 p,vec2 grid) {
    vec2 xy=vec2(p.x/grid.x*2.0-1.0,1.0-p.y/grid.y*2.0);
    xy*=1.0+bend*dot(xy,xy);
    vec3 ray=normalize(camera_forward+camera_right*xy.x*viewport.x/(viewport.y*1.9*zoom)+camera_up*xy.y/(1.9*zoom));
    float gy=ray.y*0.5-ray.z*0.866,gz=clamp(ray.y*0.866+ray.z*0.5,-1.0,1.0);
    vec2 uv=vec2(angle(gy,ray.x)/(2.0*PI)+0.5,angle(gz,sqrt(max(0.0,1.0-gz*gz)))/PI+0.5);
    ivec2 size=textureSize(sky_map,0);
    vec2 f=vec2(fract(uv.x)*float(size.x),clamp(uv.y,0.0,0.999999)*float(size.y-1));
    ivec2 a=ivec2(f),b=ivec2((a.x+1)%size.x,min(a.y+1,size.y-1));vec2 weight=fract(f);
    vec3 c=mix(mix(texelFetch(sky_map,a,0).bgr,texelFetch(sky_map,ivec2(b.x,a.y),0).bgr,weight.x),mix(texelFetch(sky_map,ivec2(a.x,b.y),0).bgr,texelFetch(sky_map,b,0).bgr,weight.x),weight.y);
    return floor(floor(c*255.0+0.5)*exposure*0.55/10.0)/255.0;
}
void main() {
    // Preserve the original diffuse-sky sampling grid and bilinear upscale.
    // Only execution moves to the GPU; stellar detail is drawn separately.
    vec2 grid=vec2(384.0,floor(384.0*viewport.y/viewport.x+0.5));
    result=vec4(sky_pixel(floor(gl_FragCoord.xy),grid).bgr,1);
}
