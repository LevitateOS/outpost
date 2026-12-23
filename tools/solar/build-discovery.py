#!/usr/bin/env python3
"""Original modeled tribute to Discovery One, not an extracted film/game asset.
Geometry: spherical command module, long truss/tank spine, antenna and engines.
Uses the same offline mesh format and runtime lighting as the NASA spacecraft.
"""
import importlib.util, math
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw
spec=importlib.util.spec_from_file_location('prepare',Path(__file__).with_name('prepare-spacecraft.py'))
prepare=importlib.util.module_from_spec(spec);spec.loader.exec_module(prepare)
vertices=[];faces=[]

def grid(fn,nu,nv,mat):
    base=len(vertices)
    for j in range(nv+1):
        for i in range(nu+1):
            p,n=fn(i/nu,j/nv);vertices.append([*p,*n,i/nu,j/nv])
    for j in range(nv):
        for i in range(nu):
            a=base+j*(nu+1)+i;b=a+nu+1
            faces.extend([[a,b,a+1,mat],[a+1,b,b+1,mat]])

def sphere(center,r,mat):
    center=np.array(center)
    def fn(u,v):
        a=u*2*math.pi;b=v*math.pi;n=np.array([math.cos(b),math.sin(b)*math.cos(a),math.sin(b)*math.sin(a)])
        return center+n*r,n
    grid(fn,48,24,mat)

def cylinder(a,b,r,mat,r2=None):
    a=np.array(a,dtype=float);b=np.array(b,dtype=float);axis=(b-a)/np.linalg.norm(b-a)
    right=np.cross(axis,[0,1,0] if abs(axis[1])<.9 else [1,0,0]);right/=np.linalg.norm(right);up=np.cross(axis,right)
    r2=r if r2 is None else r2
    def fn(u,v):
        angle=u*2*math.pi;n=right*math.cos(angle)+up*math.sin(angle)
        return a+(b-a)*v+n*(r*(1-v)+r2*v),n
    grid(fn,24,2,mat)
    for center,rad,normal in [(a,r,-axis),(b,r2,axis)]:
        start=len(vertices);vertices.append([*center,*normal,.5,.5])
        for i in range(25):
            angle=i/24*2*math.pi;n=right*math.cos(angle)+up*math.sin(angle)
            vertices.append([*(center+n*rad),*normal,.5+math.cos(angle)*.5,.5+math.sin(angle)*.5])
        for i in range(24):faces.append([start,start+i+1,start+i+2,mat])

def box(center,size,mat):
    center=np.array(center);size=np.array(size)
    for axis in range(3):
        for sign in [-1,1]:
            n=np.zeros(3);n[axis]=sign;axes=[i for i in range(3) if i!=axis]
            def fn(u,v):
                p=center.copy()+n*size*.5;p[axes[0]]+=(u-.5)*size[axes[0]];p[axes[1]]+=(v-.5)*size[axes[1]];return p,n
            grid(fn,1,1,mat)

# Long engineering spine, eleven equipment clusters with external plumbing.
cylinder([-51,0,0],[40,0,0],.42,2)
for i in range(11):
    x=-42+i*6.4
    for angle in [0,math.pi/2,math.pi,3*math.pi/2]:
        y=math.cos(angle)*1.25;z=math.sin(angle)*1.25
        box([x,y,z],[4.7,1.45,1.45],0)
        for dx in [-1.9,1.9]:box([x+dx,y,z],[.18,1.53,1.53],1)
    for y,z in [(1.9,1.9),(-1.9,1.9),(-1.9,-1.9),(1.9,-1.9)]:
        cylinder([x-2.6,y,z],[x+2.6,y,z],.07,2)
        cylinder([x-2.6,y,z],[x+2.6,-y,z],.045,2)
# Command sphere, neck, equatorial plating, windows and pod-bay doors.
cylinder([30,0,0],[43,0,0],1.2,0)
sphere([46,0,0],6.1,0)
for y in [-3.1,0,3.1]:
    cylinder([50,y,-2.2],[51.4,y,-2.2],1.23,1)
    cylinder([51.4,y,-2.2],[51.48,y,-2.2],1.05,0)
for z in [-1.6,-.8,0,.8,1.6]:box([51.45,2.25,z],[.25,.46,.62],3)
for a in range(16):
    theta=a/16*math.tau; sphere([46,math.cos(theta)*6.1,math.sin(theta)*6.1],.10,1)
# Aft propulsion block and three recessed engine bells.
box([-52,0,0],[8,5.8,5.8],0)
for y,z in [(0,0),(-1.8,1.6),(1.8,1.6)]:
    cylinder([-56,y,z],[-60,y,z],.7,2,1.3)
    cylinder([-60,y,z],[-60.02,y,z],1.15,3)
for y in [-3.0,3.0]:box([-51,y,0],[5,.18,5],1)
# Communications mast and parabolic dishes.
cylinder([12,0,0],[12,6,0],.15,2)
for x,r in [(12,2.8),(8,1.3),(16,1.3)]:
    cylinder([12,4,0],[x,6,0],.1,2)
    def dish(u,v):
        a=u*math.tau;rr=v*r;p=np.array([x+rr*math.cos(a),6+rr*rr/(r*3),rr*math.sin(a)])
        n=np.array([-2*rr*math.cos(a)/(r*3),1,-2*rr*math.sin(a)/(r*3)]);return p,n/np.linalg.norm(n)
    grid(dish,32,8,0)
    cylinder([x,6,0],[x,8,0],.06,2)
# Subtle manufactured panel maps, no painted-in directional shadows.
images=[]
for color in [(195,194,185),(116,119,120),(83,85,84),(12,16,19)]:
    im=Image.new('RGB',(512,512),color);d=ImageDraw.Draw(im)
    for y in range(0,512,64):
        for x in range(0,512,128):
            shade=tuple(max(0,c-18) for c in color);d.rectangle((x+1,y+1,x+126,y+62),outline=shade,width=2)
            if color[0]>100:
                for dx in [7,120]:d.ellipse((x+dx,y+7,x+dx+2,y+9),fill=(70,70,68))
    images.append(im)
materials=[([1,1,1,1],.25,.55),([1,1,1,1],.6,.4),([1,1,1,1],.8,.32),([1,1,1,1],.35,.18)]
prepare.save('design/solar/spacecraft/discovery',vertices,faces,materials,images)
