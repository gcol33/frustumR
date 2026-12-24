//! R bindings for Frustum GPU rendering framework.
//!
//! Provides an R API for creating scientific 3D visualizations.

use extendr_api::prelude::*;

use frustum_core::{
    Camera as RustCamera,
    Colormap as RustColormap,
    Light as RustLight,
    Material as RustMaterial,
    Mesh as RustMesh,
    PointCloud as RustPointCloud,
    Polyline as RustPolyline,
    ScalarMappedMaterial as RustScalarMappedMaterial,
    SolidMaterial as RustSolidMaterial,
    Volume as RustVolume,
    marching_cubes as rust_marching_cubes,
    marching_cubes_multi as rust_marching_cubes_multi,
};
use frustum_core::scene::{Bounds as RustBounds, Scene as RustScene};
use frustum_render::{render_to_png as rust_render_to_png, RenderConfig as RustRenderConfig};

/// The two storage modes of an R numeric vector.
enum Numeric<'a> {
    Integers(&'a [i32]),
    Doubles(&'a [f64]),
}

/// View an R integer or double vector; factors, logicals and other types are rejected.
fn numeric<'a>(x: &'a Robj, arg: &str) -> extendr_api::Result<Numeric<'a>> {
    if !x.is_factor() {
        if let Some(v) = x.as_integer_slice() {
            return Ok(Numeric::Integers(v));
        }
        if let Some(v) = x.as_real_slice() {
            return Ok(Numeric::Doubles(v));
        }
    }
    Err(Error::Other(format!("`{arg}` must be a numeric vector")))
}

/// Read an R integer or double vector whose elements are whole numbers.
fn whole_numbers(x: &Robj, arg: &str) -> extendr_api::Result<Vec<i32>> {
    match numeric(x, arg)? {
        Numeric::Integers(v) => Ok(v.to_vec()),
        Numeric::Doubles(v) => v
            .iter()
            .map(|&d| {
                if d.fract() == 0.0 && d >= i32::MIN as f64 && d <= i32::MAX as f64 {
                    Ok(d as i32)
                } else {
                    Err(Error::Other(format!("`{arg}` must contain whole numbers, got {d}")))
                }
            })
            .collect(),
    }
}

/// Read an R integer or double vector as `f32`; an integer `NA` becomes NaN, as a double `NA` does.
fn floats(x: &Robj, arg: &str) -> extendr_api::Result<Vec<f32>> {
    Ok(match numeric(x, arg)? {
        Numeric::Integers(v) => v
            .iter()
            .map(|&i| if i == i32::MIN { f32::NAN } else { i as f32 })
            .collect(),
        Numeric::Doubles(v) => v.iter().map(|&d| d as f32).collect(),
    })
}

/// Read the first `N` elements of an R numeric vector as `f32`.
fn leading<const N: usize>(x: &Robj, arg: &str) -> extendr_api::Result<[f32; N]> {
    let x = floats(x, arg)?;
    if x.len() < N {
        return Err(Error::Other(format!(
            "`{arg}` must have {N} elements, got {}",
            x.len()
        )));
    }
    Ok(std::array::from_fn(|i| x[i]))
}

/// Read a flat R numeric vector of (x, y, z) coordinates as `f32`.
fn triples(x: &Robj, arg: &str) -> extendr_api::Result<Vec<f32>> {
    let x = floats(x, arg)?;
    if x.len() % 3 != 0 {
        return Err(Error::Other(format!(
            "`{arg}` must hold (x, y, z) triples, got {} values",
            x.len()
        )));
    }
    Ok(x)
}

// =============================================================================
// Camera
// =============================================================================

/// Create a perspective camera.
///
/// @param position Camera position as c(x, y, z)
/// @param target Look-at target as c(x, y, z)
/// @param fov_degrees Field of view in degrees
/// @return External pointer to Camera object
/// @export
#[extendr]
fn camera_perspective(position: Robj, target: Robj, fov_degrees: f64) -> extendr_api::Result<ExternalPtr<RustCamera>> {
    let pos: [f32; 3] = leading(&position, "position")?;
    let tgt: [f32; 3] = leading(&target, "target")?;
    Ok(ExternalPtr::new(RustCamera::perspective(pos, tgt, fov_degrees as f32)))
}

/// Create an orthographic camera.
///
/// @param position Camera position as c(x, y, z)
/// @param target Look-at target as c(x, y, z)
/// @param scale Orthographic scale factor
/// @return External pointer to Camera object
/// @export
#[extendr]
fn camera_orthographic(position: Robj, target: Robj, scale: f64) -> extendr_api::Result<ExternalPtr<RustCamera>> {
    let pos: [f32; 3] = leading(&position, "position")?;
    let tgt: [f32; 3] = leading(&target, "target")?;
    Ok(ExternalPtr::new(RustCamera::orthographic(pos, tgt, scale as f32)))
}

// =============================================================================
// Light
// =============================================================================

/// Create a directional light.
///
/// @param direction Light direction as c(x, y, z)
/// @param intensity Light intensity (0-1)
/// @return External pointer to Light object
/// @export
#[extendr]
fn light_new(direction: Robj, intensity: f64) -> extendr_api::Result<ExternalPtr<RustLight>> {
    let dir: [f32; 3] = leading(&direction, "direction")?;
    Ok(ExternalPtr::new(RustLight::new(dir, intensity as f32)))
}

/// Scientific flat lighting preset.
/// @return External pointer to Light object
/// @export
#[extendr]
fn light_scientific_flat() -> ExternalPtr<RustLight> {
    ExternalPtr::new(RustLight::scientific_flat())
}

/// Studio soft lighting preset.
/// @return External pointer to Light object
/// @export
#[extendr]
fn light_studio_soft() -> ExternalPtr<RustLight> {
    ExternalPtr::new(RustLight::studio_soft())
}

/// Rim highlight lighting preset.
/// @return External pointer to Light object
/// @export
#[extendr]
fn light_rim_highlight() -> ExternalPtr<RustLight> {
    ExternalPtr::new(RustLight::rim_highlight())
}

/// Depth emphasis lighting preset.
/// @return External pointer to Light object
/// @export
#[extendr]
fn light_depth_emphasis() -> ExternalPtr<RustLight> {
    ExternalPtr::new(RustLight::depth_emphasis())
}

/// Side light lighting preset.
/// @return External pointer to Light object
/// @export
#[extendr]
fn light_side_light() -> ExternalPtr<RustLight> {
    ExternalPtr::new(RustLight::side_light())
}

/// Three-quarter lighting preset (classic).
/// @return External pointer to Light object
/// @export
#[extendr]
fn light_three_quarter() -> ExternalPtr<RustLight> {
    ExternalPtr::new(RustLight::three_quarter())
}

// =============================================================================
// Materials
// =============================================================================

/// The colormaps a scalar-mapped material can name.
const COLORMAPS: [RustColormap; 5] = [
    RustColormap::Viridis,
    RustColormap::Plasma,
    RustColormap::Magma,
    RustColormap::Inferno,
    RustColormap::Cividis,
];

/// Create a solid color material.
///
/// @param id Material identifier string
/// @param color RGB color as c(r, g, b), each between 0 and 1
/// @return External pointer to Material object
/// @export
#[extendr]
fn material_solid(id: &str, color: Robj) -> extendr_api::Result<ExternalPtr<RustMaterial>> {
    let rgb: [f32; 3] = leading(&color, "color")?;
    Ok(ExternalPtr::new(RustMaterial::Solid(RustSolidMaterial::new(id, rgb))))
}

/// Create a solid color material with alpha.
///
/// @param id Material identifier string
/// @param color RGBA color as c(r, g, b, a), each between 0 and 1
/// @return External pointer to Material object
/// @export
#[extendr]
fn material_solid_alpha(id: &str, color: Robj) -> extendr_api::Result<ExternalPtr<RustMaterial>> {
    let rgba: [f32; 4] = leading(&color, "color")?;
    Ok(ExternalPtr::new(RustMaterial::Solid(RustSolidMaterial::with_alpha(id, rgba))))
}

/// Create a scalar-mapped colormap material.
///
/// @param id Material identifier string
/// @param colormap Colormap name ("viridis", "plasma", "magma", "inferno", "cividis")
/// @param range Scalar range as c(min, max)
/// @return External pointer to Material object
/// @export
#[extendr]
fn material_scalar_mapped(id: &str, colormap: &str, range: Robj) -> extendr_api::Result<ExternalPtr<RustMaterial>> {
    let r: [f32; 2] = leading(&range, "range")?;
    if RustColormap::from_name(colormap).is_none() {
        let known = COLORMAPS.map(|c| format!("\"{}\"", c.name())).join(", ");
        return Err(Error::Other(format!(
            "`colormap` must be one of {known}, got \"{colormap}\""
        )));
    }
    Ok(ExternalPtr::new(RustMaterial::ScalarMapped(RustScalarMappedMaterial::new(id, colormap, r))))
}

// =============================================================================
// Geometry
// =============================================================================

/// Create a mesh from positions and indices.
///
/// @param positions Flat vector of vertex positions (x0,y0,z0, x1,y1,z1, ...)
/// @param indices Flat vector of triangle indices (i0,i1,i2, ...)
/// @return External pointer to Mesh object
/// @export
#[extendr]
fn mesh_new(positions: Robj, indices: Robj) -> extendr_api::Result<ExternalPtr<RustMesh>> {
    let pos = triples(&positions, "positions")?;
    let indices = whole_numbers(&indices, "indices")?;
    if indices.len() % 3 != 0 {
        return Err(Error::Other(format!(
            "`indices` must hold three vertex indices per triangle, got {} values",
            indices.len()
        )));
    }
    let vertex_count = pos.len() / 3;
    let idx: Vec<u32> = indices
        .into_iter()
        .map(|i| {
            if i >= 0 && (i as usize) < vertex_count {
                Ok(i as u32)
            } else if i == i32::MIN {
                Err(Error::Other("`indices` must not contain NA".to_string()))
            } else {
                Err(Error::Other(format!(
                    "`indices` must be 0-based indices into the {vertex_count} vertices of `positions`, got {i}"
                )))
            }
        })
        .collect::<extendr_api::Result<_>>()?;
    Ok(ExternalPtr::new(RustMesh::new(pos, idx)))
}

/// Set material ID on a mesh.
///
/// @param mesh External pointer to Mesh
/// @param material_id Material identifier string
/// @return External pointer to new Mesh with material
/// @export
#[extendr]
fn mesh_with_material(mesh: ExternalPtr<RustMesh>, material_id: &str) -> ExternalPtr<RustMesh> {
    let m = mesh.as_ref().clone().with_material(material_id);
    ExternalPtr::new(m)
}

/// Set normals on a mesh.
///
/// @param mesh External pointer to Mesh
/// @param normals Flat vector of vertex normals
/// @return External pointer to new Mesh with normals
/// @export
#[extendr]
fn mesh_with_normals(mesh: ExternalPtr<RustMesh>, normals: Robj) -> extendr_api::Result<ExternalPtr<RustMesh>> {
    let n = floats(&normals, "normals")?;
    let expected = mesh.as_ref().positions.len();
    if n.len() != expected {
        return Err(Error::Other(format!(
            "`normals` must have one (x, y, z) triple per vertex ({expected} values), got {}",
            n.len()
        )));
    }
    let m = mesh.as_ref().clone().with_normals(n);
    Ok(ExternalPtr::new(m))
}

/// Set scalars on a mesh (for colormap materials).
///
/// @param mesh External pointer to Mesh
/// @param scalars Vector of per-vertex scalar values
/// @return External pointer to new Mesh with scalars
/// @export
#[extendr]
fn mesh_with_scalars(mesh: ExternalPtr<RustMesh>, scalars: Robj) -> extendr_api::Result<ExternalPtr<RustMesh>> {
    let s = floats(&scalars, "scalars")?;
    let m = mesh.as_ref().clone().with_scalars(s);
    Ok(ExternalPtr::new(m))
}

/// Get triangle count from mesh.
/// @param mesh External pointer to Mesh
/// @return Number of triangles
/// @export
#[extendr]
fn mesh_triangle_count(mesh: ExternalPtr<RustMesh>) -> i32 {
    (mesh.as_ref().indices.len() / 3) as i32
}

/// Get vertex count from mesh.
/// @param mesh External pointer to Mesh
/// @return Number of vertices
/// @export
#[extendr]
fn mesh_vertex_count(mesh: ExternalPtr<RustMesh>) -> i32 {
    (mesh.as_ref().positions.len() / 3) as i32
}

/// Create a point cloud.
///
/// @param positions Flat vector of point positions (x0,y0,z0, x1,y1,z1, ...)
/// @param size Point size
/// @return External pointer to PointCloud object
/// @export
#[extendr]
fn pointcloud_new(positions: Robj, size: f64) -> extendr_api::Result<ExternalPtr<RustPointCloud>> {
    let pos = triples(&positions, "positions")?;
    Ok(ExternalPtr::new(RustPointCloud::new(pos, size as f32)))
}

/// Set material ID on a point cloud.
///
/// @param pc External pointer to PointCloud
/// @param material_id Material identifier string
/// @return External pointer to new PointCloud with material
/// @export
#[extendr]
fn pointcloud_with_material(pc: ExternalPtr<RustPointCloud>, material_id: &str) -> ExternalPtr<RustPointCloud> {
    let p = pc.as_ref().clone().with_material(material_id);
    ExternalPtr::new(p)
}

/// Set scalars on a point cloud.
///
/// @param pc External pointer to PointCloud
/// @param scalars Vector of per-point scalar values
/// @return External pointer to new PointCloud with scalars
/// @export
#[extendr]
fn pointcloud_with_scalars(pc: ExternalPtr<RustPointCloud>, scalars: Robj) -> extendr_api::Result<ExternalPtr<RustPointCloud>> {
    let s = floats(&scalars, "scalars")?;
    let p = pc.as_ref().clone().with_scalars(s);
    Ok(ExternalPtr::new(p))
}

/// Create a polyline.
///
/// @param positions Flat vector of vertex positions
/// @param width Line width
/// @return External pointer to Polyline object
/// @export
#[extendr]
fn polyline_new(positions: Robj, width: f64) -> extendr_api::Result<ExternalPtr<RustPolyline>> {
    let pos = triples(&positions, "positions")?;
    Ok(ExternalPtr::new(RustPolyline::new(pos, width as f32)))
}

/// Set material ID on a polyline.
///
/// @param line External pointer to Polyline
/// @param material_id Material identifier string
/// @return External pointer to new Polyline with material
/// @export
#[extendr]
fn polyline_with_material(line: ExternalPtr<RustPolyline>, material_id: &str) -> ExternalPtr<RustPolyline> {
    let l = line.as_ref().clone().with_material(material_id);
    ExternalPtr::new(l)
}

// =============================================================================
// Volume & Marching Cubes
// =============================================================================

/// Create a 3D volume from scalar values.
///
/// @param values Flat vector of scalar values (row-major order: x varies fastest)
/// @param dimensions Volume dimensions as c(nx, ny, nz)
/// @param spacing Voxel spacing as c(dx, dy, dz)
/// @param origin Volume origin as c(ox, oy, oz)
/// @return External pointer to Volume object
/// @export
#[extendr]
fn volume_new(values: Robj, dimensions: Robj, spacing: Robj, origin: Robj) -> extendr_api::Result<ExternalPtr<RustVolume>> {
    let vals = floats(&values, "values")?;
    let dimensions = whole_numbers(&dimensions, "dimensions")?;
    if dimensions.len() < 3 {
        return Err(Error::Other(format!(
            "`dimensions` must have 3 elements, got {}",
            dimensions.len()
        )));
    }
    let mut dims = [0usize; 3];
    for (dim, &d) in dims.iter_mut().zip(&dimensions) {
        if d < 0 {
            return Err(Error::Other(
                "`dimensions` must be non-negative and must not contain NA".to_string(),
            ));
        }
        *dim = d as usize;
    }
    let expected = dims[0]
        .checked_mul(dims[1])
        .and_then(|n| n.checked_mul(dims[2]));
    if expected != Some(vals.len()) {
        return Err(Error::Other(format!(
            "`values` must have nx * ny * nz = {} * {} * {} elements, got {}",
            dims[0],
            dims[1],
            dims[2],
            vals.len()
        )));
    }
    let sp: [f32; 3] = leading(&spacing, "spacing")?;
    let orig: [f32; 3] = leading(&origin, "origin")?;
    Ok(ExternalPtr::new(RustVolume::new(vals, dims, sp, orig)))
}

/// Get value range of a volume.
///
/// @param volume External pointer to Volume
/// @return c(min, max) value range
/// @export
#[extendr]
fn volume_value_range(volume: ExternalPtr<RustVolume>) -> Vec<f64> {
    let (min, max) = volume.as_ref().value_range();
    vec![min as f64, max as f64]
}

/// Compute gradient magnitude of a volume.
///
/// @param volume External pointer to Volume
/// @return External pointer to new Volume with gradient magnitude
/// @export
#[extendr]
fn volume_gradient_magnitude(volume: ExternalPtr<RustVolume>) -> extendr_api::Result<ExternalPtr<RustVolume>> {
    let volume = volume.as_ref();
    // The one-sided differences at the boundary read a neighbouring voxel on every axis.
    if !volume.values.is_empty() && volume.dimensions.iter().any(|&n| n < 2) {
        let [nx, ny, nz] = volume.dimensions;
        return Err(Error::Other(format!(
            "the gradient needs at least 2 voxels along each axis, got dimensions {nx} x {ny} x {nz}"
        )));
    }
    Ok(ExternalPtr::new(volume.gradient_magnitude()))
}

/// Compute Laplacian of a volume.
///
/// @param volume External pointer to Volume
/// @return External pointer to new Volume with Laplacian
/// @export
#[extendr]
fn volume_laplacian(volume: ExternalPtr<RustVolume>) -> ExternalPtr<RustVolume> {
    ExternalPtr::new(volume.as_ref().laplacian())
}

/// Extract isosurface using marching cubes.
///
/// @param volume External pointer to Volume
/// @param iso_value Isovalue for surface extraction
/// @return External pointer to Mesh
/// @export
#[extendr]
fn marching_cubes(volume: ExternalPtr<RustVolume>, iso_value: f64) -> ExternalPtr<RustMesh> {
    ExternalPtr::new(rust_marching_cubes(volume.as_ref(), iso_value as f32))
}

/// Extract multiple isosurfaces.
///
/// @param volume External pointer to Volume
/// @param iso_values Vector of isovalues
/// @return List of Mesh external pointers
/// @export
#[extendr]
fn marching_cubes_multi(volume: ExternalPtr<RustVolume>, iso_values: Robj) -> extendr_api::Result<List> {
    let isos = floats(&iso_values, "iso_values")?;
    let surfaces = rust_marching_cubes_multi(volume.as_ref(), &isos);

    let meshes: Vec<ExternalPtr<RustMesh>> = surfaces
        .into_iter()
        .map(|s| ExternalPtr::new(s.mesh))
        .collect();

    Ok(List::from_values(meshes))
}

// =============================================================================
// Scene
// =============================================================================

/// Internal scene storage
#[derive(Clone)]
struct SceneData {
    camera: RustCamera,
    bounds_min: [f32; 3],
    bounds_max: [f32; 3],
    meshes: Vec<RustMesh>,
    point_clouds: Vec<RustPointCloud>,
    polylines: Vec<RustPolyline>,
    materials: Vec<RustMaterial>,
    light: Option<RustLight>,
}

impl SceneData {
    fn to_rust_scene(&self) -> RustScene {
        let mut scene = RustScene::new(
            self.camera.clone(),
            RustBounds {
                min: self.bounds_min,
                max: self.bounds_max,
            },
        );

        for material in &self.materials {
            scene.materials.push(material.clone());
        }

        for mesh in &self.meshes {
            scene = scene.add_mesh(mesh.clone());
        }

        for pc in &self.point_clouds {
            scene = scene.add_point_cloud(pc.clone());
        }

        for line in &self.polylines {
            scene = scene.add_polyline(line.clone());
        }

        if let Some(light) = &self.light {
            scene.light = Some(light.clone());
        }

        scene
    }
}

/// Create a new scene.
///
/// @param camera External pointer to Camera
/// @param bounds_min Scene minimum bounds as c(x, y, z)
/// @param bounds_max Scene maximum bounds as c(x, y, z)
/// @return External pointer to Scene object
/// @export
#[extendr]
fn scene_new(camera: ExternalPtr<RustCamera>, bounds_min: Robj, bounds_max: Robj) -> extendr_api::Result<ExternalPtr<SceneData>> {
    let bmin: [f32; 3] = leading(&bounds_min, "bounds_min")?;
    let bmax: [f32; 3] = leading(&bounds_max, "bounds_max")?;

    Ok(ExternalPtr::new(SceneData {
        camera: camera.as_ref().clone(),
        bounds_min: bmin,
        bounds_max: bmax,
        meshes: Vec::new(),
        point_clouds: Vec::new(),
        polylines: Vec::new(),
        materials: Vec::new(),
        light: None,
    }))
}

/// Add a mesh to the scene (returns new scene).
///
/// @param scene External pointer to Scene
/// @param mesh External pointer to Mesh
/// @return External pointer to new Scene
/// @export
#[extendr]
fn scene_add_mesh(scene: ExternalPtr<SceneData>, mesh: ExternalPtr<RustMesh>) -> ExternalPtr<SceneData> {
    let mut new_scene = scene.as_ref().clone();
    new_scene.meshes.push(mesh.as_ref().clone());
    ExternalPtr::new(new_scene)
}

/// Add a point cloud to the scene (returns new scene).
///
/// @param scene External pointer to Scene
/// @param points External pointer to PointCloud
/// @return External pointer to new Scene
/// @export
#[extendr]
fn scene_add_points(scene: ExternalPtr<SceneData>, points: ExternalPtr<RustPointCloud>) -> ExternalPtr<SceneData> {
    let mut new_scene = scene.as_ref().clone();
    new_scene.point_clouds.push(points.as_ref().clone());
    ExternalPtr::new(new_scene)
}

/// Add a polyline to the scene (returns new scene).
///
/// @param scene External pointer to Scene
/// @param polyline External pointer to Polyline
/// @return External pointer to new Scene
/// @export
#[extendr]
fn scene_add_polyline(scene: ExternalPtr<SceneData>, polyline: ExternalPtr<RustPolyline>) -> ExternalPtr<SceneData> {
    let mut new_scene = scene.as_ref().clone();
    new_scene.polylines.push(polyline.as_ref().clone());
    ExternalPtr::new(new_scene)
}

/// Add a material to the scene (returns new scene).
///
/// @param scene External pointer to Scene
/// @param material External pointer to Material
/// @return External pointer to new Scene
/// @export
#[extendr]
fn scene_add_material(scene: ExternalPtr<SceneData>, material: ExternalPtr<RustMaterial>) -> ExternalPtr<SceneData> {
    let mut new_scene = scene.as_ref().clone();
    new_scene.materials.push(material.as_ref().clone());
    ExternalPtr::new(new_scene)
}

/// Set the scene light (returns new scene).
///
/// @param scene External pointer to Scene
/// @param light External pointer to Light
/// @return External pointer to new Scene
/// @export
#[extendr]
fn scene_set_light(scene: ExternalPtr<SceneData>, light: ExternalPtr<RustLight>) -> ExternalPtr<SceneData> {
    let mut new_scene = scene.as_ref().clone();
    new_scene.light = Some(light.as_ref().clone());
    ExternalPtr::new(new_scene)
}

// =============================================================================
// Rendering
// =============================================================================

/// Render scene to PNG bytes.
///
/// @param scene External pointer to Scene
/// @param width Image width in pixels
/// @param height Image height in pixels
/// @param background Background color as c(r, g, b, a)
/// @return Raw vector of PNG data
/// @export
#[extendr]
fn render_to_png(scene: ExternalPtr<SceneData>, width: i32, height: i32, background: Robj) -> extendr_api::Result<Raw> {
    if width < 1 || height < 1 {
        return Err(Error::Other(
            "`width` and `height` must be positive numbers of pixels".to_string(),
        ));
    }
    let config = RustRenderConfig {
        width: width as u32,
        height: height as u32,
        background: leading(&background, "background")?,
    };

    let rust_scene = scene.as_ref().to_rust_scene();

    let png_data = rust_render_to_png(&rust_scene, &config)
        .map_err(|e| Error::Other(format!("Rendering failed: {e}")))?;
    Ok(Raw::from_bytes(&png_data))
}

/// Save PNG data to file.
///
/// @param png_data Raw vector of PNG data
/// @param filename Output filename
/// @return `TRUE` on success; an error if the file cannot be written
/// @export
#[extendr]
fn save_png(png_data: Raw, filename: &str) -> extendr_api::Result<bool> {
    std::fs::write(filename, png_data.as_slice())
        .map_err(|e| extendr_api::Error::Other(format!("Failed to write PNG file: {}", e)))?;
    Ok(true)
}

// Macro to generate exports
extendr_module! {
    mod frustumR;

    // Camera
    fn camera_perspective;
    fn camera_orthographic;

    // Light
    fn light_new;
    fn light_scientific_flat;
    fn light_studio_soft;
    fn light_rim_highlight;
    fn light_depth_emphasis;
    fn light_side_light;
    fn light_three_quarter;

    // Materials
    fn material_solid;
    fn material_solid_alpha;
    fn material_scalar_mapped;

    // Mesh
    fn mesh_new;
    fn mesh_with_material;
    fn mesh_with_normals;
    fn mesh_with_scalars;
    fn mesh_triangle_count;
    fn mesh_vertex_count;

    // PointCloud
    fn pointcloud_new;
    fn pointcloud_with_material;
    fn pointcloud_with_scalars;

    // Polyline
    fn polyline_new;
    fn polyline_with_material;

    // Volume
    fn volume_new;
    fn volume_value_range;
    fn volume_gradient_magnitude;
    fn volume_laplacian;

    // Marching Cubes
    fn marching_cubes;
    fn marching_cubes_multi;

    // Scene
    fn scene_new;
    fn scene_add_mesh;
    fn scene_add_points;
    fn scene_add_polyline;
    fn scene_add_material;
    fn scene_set_light;

    // Rendering
    fn render_to_png;
    fn save_png;
}
