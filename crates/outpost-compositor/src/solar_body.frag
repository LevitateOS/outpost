#version 300 es
precision highp float;
precision highp int;
uniform sampler2D surface_map, night_map, ring_map;
uniform vec2 viewport, tilt, max_lod;
uniform vec3 eye, camera_right, camera_up, camera_forward, sunlight;
uniform float zoom, spin, base_lod, night_lod, pixel_footprint, edge_band;
uniform int body_map;
out vec4 result;
const float PI=3.141592653589793;
// Match the reference texture addressing, area-filtered mip chain and channel
// rounding. Texture storage is Cairo's little-endian BGRA, not sRGB-converted.
vec3 level_sample(sampler2D tex, vec2 uv, int level) {
    ivec2 size=textureSize(tex,level);
    vec2 f=vec2(fract(uv.x)*float(size.x),clamp(uv.y,0.0,0.999999)*float(size.y-1));
    ivec2 a=ivec2(f);ivec2 b=ivec2((a.x+1)%size.x,min(a.y+1,size.y-1));
    vec2 weight=fract(f);
    vec3 c=mix(mix(texelFetch(tex,a,level).bgr,texelFetch(tex,ivec2(b.x,a.y),level).bgr,weight.x),
               mix(texelFetch(tex,ivec2(a.x,b.y),level).bgr,texelFetch(tex,b,level).bgr,weight.x),weight.y);
    return floor(c*255.0+0.5);
}
vec3 sample_map(sampler2D tex, vec2 uv, float lod, float max_level) {
    lod=clamp(lod,0.0,max_level);int lo=int(floor(lod));int hi=min(lo+1,int(max_level));
    return floor(mix(level_sample(tex,uv,lo),level_sample(tex,uv,hi),fract(lod))+0.5);
}
vec3 sun_sample(vec3 n) {
    vec3 weights=pow(abs(n),vec3(8.0));weights/=weights.x+weights.y+weights.z;
    vec3 a=sample_map(surface_map,vec2(0.5+0.32*n.y,0.5-0.32*n.z),base_lod,max_lod.x);
    vec3 b=sample_map(surface_map,vec2(0.5+0.32*(0.8*n.x+0.6*n.z),0.5-0.32*(-0.6*n.x+0.8*n.z)),base_lod,max_lod.x);
    vec3 c=sample_map(surface_map,vec2(0.5+0.32*(0.6*n.x-0.8*n.y),0.5-0.32*(0.8*n.x+0.6*n.y)),base_lod,max_lod.x);
    return floor(a*weights.x+b*weights.y+c*weights.z+0.5);
}
vec3 ray_at(vec2 p) {
    vec2 f=vec2((p.x/viewport.x-0.5)*viewport.x/viewport.y,0.5-p.y/viewport.y)/(0.95*zoom);
    return normalize(camera_right*f.x+camera_up*f.y+camera_forward);
}
vec4 shade(vec3 ray) {
    float along=-dot(eye,ray);float disc=along*along-dot(eye,eye)+1.0;
    if(along<=0.0 || disc<0.0) return vec4(0);
    vec3 n=eye+ray*(along-sqrt(disc));float limb=max(dot(n,-ray),0.0);
    float ny=n.y*tilt.y+n.z*tilt.x;float nz=-n.y*tilt.x+n.z*tilt.y;
    vec2 uv=vec2(atan(ny,n.x)/(2.0*PI)+0.5+spin,0.5-asin(clamp(nz,-1.0,1.0))/PI);
    float footprint=body_map==0 ? -log2(max(limb,0.05))*0.5 : 0.0;
    bool sun=body_map==-1;
    vec3 rgb=sun ? sun_sample(n) : sample_map(surface_map,uv,base_lod+footprint,max_lod.x);
    float diffuse=sun ? 1.0 : max(dot(n,sunlight),0.0);
    if(body_map==3) {
        vec3 axis=vec3(0,-tilt.x,tilt.y);float denominator=dot(sunlight,axis);
        if(abs(denominator)>1e-8) {
            float distance=-dot(n,axis)/denominator;
            if(distance>0.0) {
                float radius=length(n+sunlight*distance);
                float width=pixel_footprint/max(abs(denominator),0.03)/max(limb,0.1);
                float opacity=0.0;int size=textureSize(ring_map,0).x;
                for(int tap=0;tap<8;tap++) {
                    float r=radius+((float(tap)+0.5)/8.0-0.5)*width;
                    if(r>=1.11 && r<2.33) {
                        float f=(r-1.11)/1.22*float(size-1);int a=int(f);
                        opacity+=mix(texelFetch(ring_map,ivec2(a,0),0).a,texelFetch(ring_map,ivec2(min(a+1,size-1),0),0).a,fract(f))/8.0;
                    }
                }
                diffuse*=1.0-0.92*opacity;
            }
        }
    }
    float light=0.012+0.988*sqrt(diffuse);vec3 color=rgb;
    if(body_map==0) {
        float ocean=clamp((rgb.b-rgb.r)/35.0,0.0,1.0);
        color+=pow(max(dot(n,normalize(sunlight-ray)),0.0),80.0)*ocean*38.0;
        float dark=clamp(1.0-diffuse*8.0,0.0,1.0);
        color=color*light+sample_map(night_map,uv,night_lod+footprint,max_lod.y)*dark*0.65;
    } else {color*=light;}
    if(body_map==0 || body_map==5) color+=pow(1.0-limb,4.0)*sqrt(diffuse)*vec3(12,38,72);
    if(sun) color*=0.55+0.45*sqrt(limb);
    return vec4(floor(clamp(color,0.0,255.0))/255.0,1.0);
}
void main() {
    vec3 ray=ray_at(gl_FragCoord.xy);float along=-dot(eye,ray);
    float disc=along*along-dot(eye,eye)+1.0;
    if(along<=0.0 || disc < -edge_band) {result=vec4(0);return;}
    vec4 color=vec4(0);
    if(abs(disc)<=edge_band) {
        for(int y=0;y<4;y++) for(int x=0;x<4;x++)
            color+=shade(ray_at(floor(gl_FragCoord.xy)+(vec2(x,y)+0.5)/4.0))/16.0;
    } else {color=shade(ray);}
    result=floor(color.bgra*255.0)/255.0;
}
