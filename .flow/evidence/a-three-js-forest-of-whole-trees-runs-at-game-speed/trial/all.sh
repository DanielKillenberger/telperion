#!/usr/bin/env bash
# Every timing of R1, three runs, WebGL and WebGPU, one short hold of the card each.
cd "$(dirname "$0")" || exit 1
W='["ways",{"model":"spruce","g":3,"s":0,"count":1000}],["ways",{"model":"spruce","g":2,"s":0,"count":1000,"only":["InstancedMesh, whole crowns","BatchedMesh, whole crowns","InstancedMesh, pieces, one mesh a tree","storage buffers, pieces, indirect count from compute"]}]'
P='["proposal",{"camera":"high","group":12,"edge":1,"cell":3,"shadows":true,"frames":300}],["proposal",{"camera":"high","group":12,"edge":1,"cell":3,"shadows":false,"frames":60}],["proposal",{"camera":"ground","group":12,"edge":1,"cell":3,"shadows":true,"frames":300}],["proposal",{"camera":"ground","group":12,"edge":1,"cell":3,"shadows":false,"frames":60}],["proposal",{"camera":"high","group":8,"edge":0.5,"cell":3,"shadows":true,"frames":60}],["proposal",{"camera":"ground","group":8,"edge":0.5,"cell":3,"shadows":true,"frames":60}]'
B='["baseline",{"shadows":false,"counts":[1,2,10]}],["baseline",{"shadows":true,"counts":[1,2,10]}]'
for run in 1 2 3; do for api in ${APIS:-webgl webgpu}; do ./go.sh $api "[$W,$P,$B]"; done; done
