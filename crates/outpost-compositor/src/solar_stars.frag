#version 300 es
precision highp float;
flat in vec2 center;
flat in vec2 style;
out vec4 result;
void main() {
    float coverage=0.0;
    for(int y=0;y<8;y++)for(int x=0;x<8;x++) {
        vec2 p=floor(gl_FragCoord.xy)+(vec2(x,y)+0.5)/8.0-center;
        if(dot(p,p)<=style.y*style.y)coverage+=1.0/64.0;
    }
    float alpha=coverage*style.x;
    result=vec4(vec3(1.0,0.94,0.91)*alpha,alpha);
}
