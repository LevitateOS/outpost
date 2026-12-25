#version 300 es
precision highp float;
layout(location=0) in vec3 direction;
layout(location=1) in vec2 appearance;
uniform vec2 viewport;
uniform vec3 camera_right, camera_up, camera_forward;
uniform float zoom,bend,exposure;
flat out vec2 center;
flat out vec2 style;
void main() {
    float depth=dot(direction,camera_forward);
    if(depth<=0.000001){gl_Position=vec4(2,2,0,1);gl_PointSize=1.0;center=vec2(-100);style=vec2(0);return;}
    vec2 p=vec2(viewport.y/viewport.x*1.9*zoom*dot(direction,camera_right)/depth,1.9*zoom*dot(direction,camera_up)/depth);
    float source=length(p);
    if(bend>0.0 && source>1e-12) {
        float radius=min(source,pow(source/bend,1.0/3.0));
        for(int i=0;i<6;i++)radius-=(radius+bend*radius*radius*radius-source)/(1.0+3.0*bend*radius*radius);
        p*=radius/source;
    }
    center=viewport*0.5*vec2(1.0+p.x,1.0-p.y);
    style=vec2(appearance.x*(0.55+exposure*0.045),appearance.y);
    if(any(lessThan(center,vec2(0)))||any(greaterThan(center,viewport)))style.x=0.0;
    gl_Position=vec4(p.x,-p.y,0,1);gl_PointSize=4.0;
}
