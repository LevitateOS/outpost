#version 300 es
precision highp float;
precision highp int;
uniform sampler2D ring_map;
uniform vec2 viewport,grid;
uniform vec4 bounds;
uniform vec3 eye,axis,sunlight,camera_right,camera_up,camera_forward;
uniform float zoom,lighting;
out vec4 result;
void main(){
    result=vec4(0);
    vec2 p=bounds.xy+gl_FragCoord.xy*bounds.zw/grid;
    vec3 ray=normalize(camera_forward+camera_right*(p.x-viewport.x*0.5)/(viewport.y*0.95*zoom)+camera_up*(viewport.y*0.5-p.y)/(viewport.y*0.95*zoom));
    float denominator=dot(ray,axis);if(abs(denominator)<1e-9)return;
    float distance=-dot(eye,axis)/denominator;if(distance<=0.0)return;
    vec3 point=eye+ray*distance;float radius=length(point);if(radius<1.11||radius>=2.33)return;
    float along=-dot(eye,ray),disc=along*along-dot(eye,eye)+1.0;
    if(disc>0.0 && along-sqrt(disc)>0.0 && along-sqrt(disc)<distance)return;
    ivec2 size=textureSize(ring_map,0);float f=(radius-1.11)/1.22*float(size.x-1);int ix=int(f);
    vec4 color=mix(texelFetch(ring_map,ivec2(ix,size.y/2),0),texelFetch(ring_map,ivec2(min(ix+1,size.x-1),size.y/2),0),fract(f));
    float toward=dot(point,sunlight),perpendicular=length(point-sunlight*toward);
    float footprint=max(distance*bounds.z/grid.x/(viewport.y*0.95*zoom)/max(abs(denominator),0.03),1e-6);
    float shadow=toward<0.0 ? 1.0-smoothstep(0.0,1.0,clamp(0.5+(perpendicular-1.0)/footprint,0.0,1.0)) : 0.0;
    color.rgb*=lighting*(1.0-0.94*shadow);
    result=floor(color*255.0)/255.0;
}
