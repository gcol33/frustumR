# Basic tests for frustumR
# Note: These tests only check API structure since GPU rendering
# may not be available in all test environments

test_that("camera_perspective creates camera", {
  cam <- camera_perspective(c(5, 3, 5), c(0, 0, 0), 45)
  expect_true(inherits(cam, "externalptr"))
})

test_that("camera_orthographic creates camera", {
  cam <- camera_orthographic(c(0, 0, 10), c(0, 0, 0), 5)
  expect_true(inherits(cam, "externalptr"))
})

test_that("mesh_new creates mesh", {
  mesh <- mesh_new(
    positions = c(0, 0, 0, 1, 0, 0, 0.5, 1, 0),
    indices = c(0, 1, 2)
  )
  expect_true(inherits(mesh, "externalptr"))
})

test_that("mesh_vertex_count returns correct count", {
  mesh <- mesh_new(
    positions = c(0, 0, 0, 1, 0, 0, 0.5, 1, 0),
    indices = c(0, 1, 2)
  )
  expect_equal(mesh_vertex_count(mesh), 3)
})

test_that("mesh_triangle_count returns correct count", {
  mesh <- mesh_new(
    positions = c(0, 0, 0, 1, 0, 0, 0.5, 1, 0),
    indices = c(0, 1, 2)
  )
  expect_equal(mesh_triangle_count(mesh), 1)
})

test_that("mesh_with_material returns new mesh", {
  mesh <- mesh_new(
    positions = c(0, 0, 0, 1, 0, 0, 0.5, 1, 0),
    indices = c(0, 1, 2)
  )
  mesh2 <- mesh_with_material(mesh, "red")
  expect_true(inherits(mesh2, "externalptr"))
})

test_that("pointcloud_new creates point cloud", {
  pc <- pointcloud_new(c(0, 0, 0, 1, 1, 1), 5.0)
  expect_true(inherits(pc, "externalptr"))
})

test_that("polyline_new creates polyline", {
  line <- polyline_new(c(0, 0, 0, 1, 1, 1, 2, 0, 0), 2.0)
  expect_true(inherits(line, "externalptr"))
})

test_that("light_new creates light", {
  light <- light_new(c(1, 1, 1), 1.0)
  expect_true(inherits(light, "externalptr"))
})

test_that("light presets create lights", {
  expect_true(inherits(light_three_quarter(), "externalptr"))
  expect_true(inherits(light_scientific_flat(), "externalptr"))
  expect_true(inherits(light_studio_soft(), "externalptr"))
  expect_true(inherits(light_rim_highlight(), "externalptr"))
  expect_true(inherits(light_depth_emphasis(), "externalptr"))
  expect_true(inherits(light_side_light(), "externalptr"))
})

test_that("material_solid creates material", {
  mat <- material_solid("red", c(1, 0, 0))
  expect_true(inherits(mat, "externalptr"))
})

test_that("material_solid_alpha creates material", {
  mat <- material_solid_alpha("trans_red", c(1, 0, 0, 0.5))
  expect_true(inherits(mat, "externalptr"))
})

test_that("material_scalar_mapped creates material", {
  mat <- material_scalar_mapped("temp", "viridis", c(0, 1))
  expect_true(inherits(mat, "externalptr"))
})

test_that("scene_new creates scene", {
  cam <- camera_perspective(c(5, 3, 5), c(0, 0, 0), 45)
  scene <- scene_new(cam, c(-1, -1, -1), c(1, 1, 1))
  expect_true(inherits(scene, "externalptr"))
})

test_that("scene_add_mesh returns new scene", {
  cam <- camera_perspective(c(5, 3, 5), c(0, 0, 0), 45)
  scene <- scene_new(cam, c(-1, -1, -1), c(1, 1, 1))
  mesh <- mesh_new(c(0, 0, 0, 1, 0, 0, 0.5, 1, 0), c(0, 1, 2))
  scene2 <- scene_add_mesh(scene, mesh)
  expect_true(inherits(scene2, "externalptr"))
})

test_that("volume_new creates volume", {
  # 2x2x2 volume
  values <- c(0, 1, 1, 0, 1, 0, 0, 1)
  vol <- volume_new(values, c(2, 2, 2), c(1, 1, 1), c(0, 0, 0))
  expect_true(inherits(vol, "externalptr"))
})

test_that("volume_value_range returns correct range", {
  values <- c(0, 1, 2, 3, 4, 5, 6, 7)
  vol <- volume_new(values, c(2, 2, 2), c(1, 1, 1), c(0, 0, 0))
  range <- volume_value_range(vol)
  expect_equal(range[1], 0)
  expect_equal(range[2], 7)
})

test_that("sphere_volume creates volume", {
  vol <- sphere_volume(size = 10, radius = 0.5)
  expect_true(inherits(vol, "externalptr"))
})

test_that("fixed-length arguments that are too short give a named error", {
  expect_error(camera_perspective(c(1, 2), c(0, 0, 0), 45), "`position` must have 3 elements")
  expect_error(camera_orthographic(c(0, 0, 10), c(0, 0), 5), "`target` must have 3 elements")
  expect_error(light_new(c(1, 1), 1), "`direction` must have 3 elements")
  expect_error(material_solid("m", c(1, 0)), "`color` must have 3 elements")
  expect_error(material_solid_alpha("m", c(1, 0, 0)), "`color` must have 4 elements")
  expect_error(material_scalar_mapped("m", "viridis", 0), "`range` must have 2 elements")
  cam <- camera_perspective(c(5, 3, 5), c(0, 0, 0), 45)
  expect_error(scene_new(cam, c(-1, -1), c(1, 1, 1)), "`bounds_min` must have 3 elements")
  expect_error(scene_new(cam, c(-1, -1, -1), numeric(0)), "`bounds_max` must have 3 elements")
})

test_that("mesh_new rejects indices that do not address a vertex", {
  positions <- c(0, 0, 0, 1, 0, 0, 0.5, 1, 0)
  expect_error(mesh_new(positions, c(-1, 1, 2)), "0-based indices")
  expect_error(mesh_new(positions, c(0, 1, 3)), "0-based indices")
  expect_error(mesh_new(positions, c(NA_integer_, 1L, 2L)), "NA")
  expect_error(mesh_new(positions, c(0, 1)), "three vertex indices per triangle")
  expect_equal(mesh_triangle_count(mesh_new(positions, c(0L, 1L, 2L, 2L, 1L, 0L))), 2)
  expect_equal(mesh_triangle_count(mesh_new(numeric(0), integer(0))), 0)
})

test_that("mesh_with_normals requires one normal per vertex", {
  mesh <- mesh_new(c(0, 0, 0, 1, 0, 0, 0.5, 1, 0), c(0, 1, 2))
  expect_error(mesh_with_normals(mesh, c(0, 0, 1)), "`normals` must have one")
  expect_true(inherits(mesh_with_normals(mesh, rep(c(0, 0, 1), 3)), "externalptr"))
})

test_that("volume_new validates dimensions against values", {
  expect_error(volume_new(numeric(8), c(-2, -2, 2), c(1, 1, 1), c(0, 0, 0)), "non-negative")
  expect_error(volume_new(numeric(8), c(NA_integer_, 2L, 2L), c(1, 1, 1), c(0, 0, 0)), "non-negative")
  expect_error(volume_new(numeric(8), c(2, 4), c(1, 1, 1), c(0, 0, 0)), "`dimensions` must have 3 elements")
  expect_error(volume_new(numeric(7), c(2, 2, 2), c(1, 1, 1), c(0, 0, 0)), "`values` must have nx \\* ny \\* nz")
  expect_error(volume_new(numeric(8), c(2, 2, 2), c(1, 1), c(0, 0, 0)), "`spacing` must have 3 elements")
  expect_error(volume_new(numeric(8), c(2, 2, 2), c(1, 1, 1), 0), "`origin` must have 3 elements")
})

test_that("volume_gradient_magnitude needs two voxels per axis", {
  flat <- volume_new(numeric(4), c(2, 2, 1), c(1, 1, 1), c(0, 0, 0))
  expect_error(volume_gradient_magnitude(flat), "at least 2 voxels along each axis")
  line <- volume_new(numeric(3), c(1, 3, 1), c(1, 1, 1), c(0, 0, 0))
  expect_error(volume_gradient_magnitude(line), "got dimensions 1 x 3 x 1")
  expect_equal(volume_value_range(volume_laplacian(flat)), c(0, 0))
  expect_equal(mesh_triangle_count(marching_cubes(flat, 0)), 0)
  vol <- volume_new(c(0, 1, 0, 1, 0, 1, 0, 1), c(2, 2, 2), c(1, 1, 1), c(0, 0, 0))
  expect_equal(volume_value_range(volume_gradient_magnitude(vol)), c(1, 1))
})

test_that("sphere_volume rejects grids without an extent", {
  expect_error(sphere_volume(size = 1), "`size` must be")
  expect_error(sphere_volume(size = 0), "`size` must be")
  expect_error(sphere_volume(size = 2.5), "`size` must be")
  expect_equal(volume_value_range(sphere_volume(size = 3, radius = 0.5)),
               c(-0.5, sqrt(3) - 0.5), tolerance = 1e-6)
})

test_that("render_to_png validates its arguments before touching the GPU", {
  cam <- camera_perspective(c(2, 1.5, 2), c(0, 0, 0), 45)
  scene <- scene_new(cam, c(-1, -1, -1), c(1, 1, 1))
  expect_error(render_to_png(scene, 0, 64, c(0, 0, 0, 1)), "`width` and `height` must be positive")
  expect_error(render_to_png(scene, 64, -5, c(0, 0, 0, 1)), "`width` and `height` must be positive")
  expect_error(render_to_png(scene, 64, 64, c(0, 0, 0)), "`background` must have 4 elements")
})

test_that("a render yields PNG data, or a named error when no GPU adapter exists", {
  cam <- camera_perspective(c(2, 1.5, 2), c(0, 0, 0), 45)
  scene <- scene_new(cam, c(-1, -1, -1), c(1, 1, 1))
  png_data <- tryCatch(render_to_png(scene, 32, 32, c(0, 0, 0, 1)), error = identity)
  if (inherits(png_data, "error")) {
    expect_match(conditionMessage(png_data), "^Rendering failed: Failed to create GPU")
    skip("no GPU adapter available")
  }
  expect_type(png_data, "raw")
  expect_identical(png_data[1:4], as.raw(c(0x89, 0x50, 0x4e, 0x47)))
})

test_that("numeric arguments accept integer vectors", {
  expect_true(inherits(camera_perspective(c(5L, 3L, 5L), c(0L, 0L, 0L), 45L), "externalptr"))
  cam <- camera_orthographic(c(0L, 0L, 10L), c(0L, 0L, 0L), 5L)
  expect_true(inherits(cam, "externalptr"))
  expect_true(inherits(light_new(c(1L, 1L, 1L), 1L), "externalptr"))
  expect_true(inherits(material_solid("m", c(1L, 0L, 0L)), "externalptr"))
  expect_true(inherits(material_solid_alpha("m", c(1L, 0L, 0L, 1L)), "externalptr"))
  expect_true(inherits(material_scalar_mapped("m", "viridis", 0:1), "externalptr"))
  expect_true(inherits(scene_new(cam, c(-1L, -1L, -1L), c(1L, 1L, 1L)), "externalptr"))

  mesh <- mesh_new(c(0L, 0L, 0L, 1L, 0L, 0L, 0L, 1L, 0L), 0:2)
  expect_equal(mesh_vertex_count(mesh), 3)
  expect_true(inherits(mesh_with_normals(mesh, rep(c(0L, 0L, 1L), 3)), "externalptr"))
  expect_true(inherits(mesh_with_scalars(mesh, 1:3), "externalptr"))

  pc <- pointcloud_new(c(0L, 0L, 0L, 1L, 1L, 1L), 5L)
  expect_true(inherits(pointcloud_with_scalars(pc, 1:2), "externalptr"))
  expect_true(inherits(polyline_new(c(0L, 0L, 0L, 1L, 1L, 1L), 2L), "externalptr"))

  vol <- volume_new(0:7, c(2L, 2L, 2L), c(1L, 1L, 1L), c(0L, 0L, 0L))
  expect_equal(volume_value_range(vol), c(0, 7))
  meshes <- marching_cubes_multi(vol, 3:4)
  expect_length(meshes, 2)
  expect_gt(mesh_triangle_count(meshes[[1]]), 0)
})

test_that("an integer NA is read as a missing value", {
  vol <- volume_new(c(NA, 1:7), c(2, 2, 2), c(1, 1, 1), c(0, 0, 0))
  expect_equal(volume_value_range(vol),
               volume_value_range(volume_new(c(NA_real_, 1:7), c(2, 2, 2), c(1, 1, 1), c(0, 0, 0))))
})

test_that("non-numeric vectors give a named error", {
  expect_error(pointcloud_new(c(TRUE, FALSE, TRUE), 5), "`positions` must be a numeric vector")
  expect_error(polyline_new(c("0", "0", "0"), 2), "`positions` must be a numeric vector")
  expect_error(camera_perspective(factor(1:3), c(0, 0, 0), 45), "`position` must be a numeric vector")
  expect_error(mesh_new(c(0, 0, 0, 1, 0, 0, 0.5, 1, 0), factor(1:3)), "`indices` must be a numeric vector")
  expect_error(volume_new(letters[1:8], c(2, 2, 2), c(1, 1, 1), c(0, 0, 0)), "`values` must be a numeric vector")
  expect_error(volume_new(numeric(8), c(2, 2, 2), NULL, c(0, 0, 0)), "`spacing` must be a numeric vector")
  expect_error(marching_cubes_multi(sphere_volume(3), "0"), "`iso_values` must be a numeric vector")
})

test_that("positions must hold whole (x, y, z) triples", {
  expect_error(pointcloud_new(c(0, 0, 0, 1), 5), "`positions` must hold \\(x, y, z\\) triples, got 4 values")
  expect_error(polyline_new(c(0, 0, 0, 1, 1), 2), "`positions` must hold \\(x, y, z\\) triples, got 5 values")
  expect_error(mesh_new(c(0, 0, 0, 1, 0, 0, 0.5, 1, 0, 9), c(0, 1, 2)),
               "`positions` must hold \\(x, y, z\\) triples, got 10 values")
  expect_true(inherits(pointcloud_new(numeric(0), 5), "externalptr"))
})

test_that("material_scalar_mapped rejects an unknown colormap", {
  expect_error(material_scalar_mapped("m", "viridiss", c(0, 1)),
               "`colormap` must be one of \"viridis\", \"plasma\", \"magma\", \"inferno\", \"cividis\", got \"viridiss\"")
  for (name in c("viridis", "plasma", "magma", "inferno", "cividis", "Viridis")) {
    expect_true(inherits(material_scalar_mapped("m", name, c(0, 1)), "externalptr"))
  }
})
