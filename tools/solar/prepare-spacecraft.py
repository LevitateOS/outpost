#!/usr/bin/env python3
"""Offline NASA glTF -> bounded indexed meshes and material atlas.
Requires numpy, Pillow and DracoPy in an isolated tooling environment only.
Usage: prepare-spacecraft.py SOURCE.glb OUTPUT_PREFIX
Runtime needs no glTF decoder, downloads, Python or additional dependencies.
"""
import io, json, math, struct, sys
from pathlib import Path
import numpy as np
from PIL import Image


def save(prefix, vertices, triangles, materials, images):
    vertices = np.asarray(vertices, dtype=np.float32)
    triangles = np.asarray(triangles, dtype=np.uint32)
    assert np.isfinite(vertices).all(), "non-finite model"
    center = (vertices[:, :3].min(axis=0) + vertices[:, :3].max(axis=0)) / 2
    vertices[:, :3] -= center
    radius = np.linalg.norm(vertices[:, :3], axis=1).max()
    vertices[:, :3] /= radius
    columns = math.ceil(math.sqrt(len(materials)))
    rows = math.ceil(len(materials) / columns)
    tile = 512
    atlas = Image.new('RGB', (columns * tile, rows * tile))
    # Vertices are unique per primitive/material, so UV atlas mapping is safe.
    for i, (factor, metal, rough) in enumerate(materials):
        im = images[i].convert('RGB').resize((tile-4, tile-4), Image.Resampling.LANCZOS)
        rgb = np.asarray(im, dtype=np.float32) * np.array(factor[:3])
        im = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8))
        padded = np.pad(np.asarray(im), ((2, 2), (2, 2), (0, 0)), mode='edge')
        atlas.paste(Image.fromarray(padded), ((i % columns)*tile, (i//columns)*tile))
    prefix = Path(prefix)
    atlas.save(str(prefix)+'.png', optimize=True)
    with open(str(prefix)+'.mesh', 'wb') as f:
        f.write(b'OPMESH01')
        f.write(struct.pack('<III', len(vertices), len(triangles), len(materials)))
        f.write(vertices.astype('<f4').tobytes())
        f.write(triangles.astype('<u4').tobytes())
        for _, metal, rough in materials:
            f.write(struct.pack('<ff', metal, rough))
    print(prefix, 'vertices',len(vertices),'triangles',len(triangles),'source radius',radius)


def convert(source, prefix):
    blob = Path(source).read_bytes()
    n = struct.unpack_from('<I', blob, 12)[0]
    doc = json.loads(blob[20:20+n])
    binary = blob[28+n:]
    def view(i):
        v=doc['bufferViews'][i]; start=v.get('byteOffset',0)
        return binary[start:start+v['byteLength']]
    def access(i):
        a=doc['accessors'][i]; v=doc['bufferViews'][a['bufferView']]
        dtype={5126:'<f4',5125:'<u4',5123:'<u2',5121:'u1'}[a['componentType']]
        width={'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4}[a['type']]
        size=np.dtype(dtype).itemsize
        return np.ndarray((a['count'],width),dtype=dtype,buffer=view(a['bufferView']),offset=a.get('byteOffset',0),strides=(v.get('byteStride',size*width),size)).copy()
    mats=[]; images=[]
    for material in doc['materials']:
        p=material.get('pbrMetallicRoughness',{})
        mats.append((p.get('baseColorFactor',[1,1,1,1]),p.get('metallicFactor',1),p.get('roughnessFactor',1)))
        if 'baseColorTexture' in p:
            image=doc['images'][doc['textures'][p['baseColorTexture']['index']]['source']]
            images.append(Image.open(io.BytesIO(view(image['bufferView']))))
        else: images.append(Image.new('RGB',(2,2),'white'))
    verts=[]; faces=[]; count=0
    def node(index,parent):
        nonlocal count
        nd=doc['nodes'][index]
        if 'matrix' in nd: local=np.array(nd['matrix']).reshape(4,4).T
        else:
            x,y,z,w=nd.get('rotation',[0,0,0,1]); local=np.eye(4)
            local[:3,:3]=np.array([[1-2*y*y-2*z*z,2*x*y-2*z*w,2*x*z+2*y*w],[2*x*y+2*z*w,1-2*x*x-2*z*z,2*y*z-2*x*w],[2*x*z-2*y*w,2*y*z+2*x*w,1-2*x*x-2*y*y]])@np.diag(nd.get('scale',[1,1,1]))
            local[:3,3]=nd.get('translation',[0,0,0])
        transform=parent@local
        if 'mesh' in nd:
            for p in doc['meshes'][nd['mesh']]['primitives']:
                if p.get('mode',4)!=4: continue
                draco=p.get('extensions',{}).get('KHR_draco_mesh_compression')
                if draco:
                    import DracoPy
                    mesh=DracoPy.decode(view(draco['bufferView']))
                    attrs={a['unique_id']:a['data'] for a in mesh.attributes}; ids=draco['attributes']
                    pos=attrs[ids['POSITION']]; norm=attrs[ids['NORMAL']]; uv=attrs[ids['TEXCOORD_0']] if 'TEXCOORD_0' in ids else np.zeros((len(pos),2)); idx=mesh.faces
                else:
                    pos=access(p['attributes']['POSITION']); norm=access(p['attributes']['NORMAL']); uv=access(p['attributes']['TEXCOORD_0']) if 'TEXCOORD_0' in p['attributes'] else np.zeros((len(pos),2)); idx=access(p['indices']).reshape(-1,3)
                pos=np.einsum("ij,kj->ki",transform[:3,:3],pos)+transform[:3,3]
                norm=np.einsum("ki,ij->kj",norm,np.linalg.inv(transform[:3,:3]));norm/=np.maximum(np.linalg.norm(norm,axis=1)[:,None],1e-12)
                # Keep glTF UVs: the atlas sampler applies repeat/clamp per tile.
                verts.append(np.hstack((pos,norm,uv)))
                mat=p.get('material',0)
                faces.append(np.column_stack((idx.astype(np.uint32)+count,np.full(len(idx),mat))))
                count+=len(pos)
        for child in nd.get('children',[]):node(child,transform)
    for root in doc['scenes'][doc.get('scene',0)]['nodes']:node(root,np.eye(4))
    save(prefix,np.concatenate(verts),np.concatenate(faces),mats,images)

if __name__=='__main__':convert(sys.argv[1],sys.argv[2])
