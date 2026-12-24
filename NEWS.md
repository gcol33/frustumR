# frustumR 0.1.0

Initial release.

## Features

* Core geometry primitives: meshes, point clouds, polylines
* Solid and scalar-mapped materials
* Perspective and orthographic cameras
* Directional lighting with presets
* Marching cubes isosurface extraction
* GPU-accelerated rendering via wgpu
* PNG output

## Input checking

* Every numeric argument accepts integer and double vectors, so `volume_new(1:8, ...)` and `mesh_with_scalars(mesh, 1:3)` work; other types give an error that names the argument
* `mesh_new()`, `pointcloud_new()` and `polyline_new()` require `positions` to hold whole (x, y, z) triples
* `material_scalar_mapped()` rejects a colormap name other than "viridis", "plasma", "magma", "inferno" and "cividis"
