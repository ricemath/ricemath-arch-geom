# Given a function, when it is called from R, then it returns the named result of the C
# library. Given input the library rejects, then R gets an error condition and goes on.

test_that("the version text is not empty", {
  expect_true(nzchar(archgeom_version()))
})

test_that("scalar functions give known results", {
  expect_equal(pitch_angle(0, 1), 0)
  expect_equal(pitch_from_angle(0), 0)
  expect_equal(slope_factor(0), 1)
  expect_equal(rafter_length(12, 0.5), 12 * sqrt(1.25))
  expect_equal(frustum_volume(100, 100, 3), 300)
  expect_equal(grid_volume(c(1, 1, 1, 1), columns = 2, dx = 1, dy = 1, datum = 0), 1)
})

test_that("structured results have names", {
  r <- hip_valley(1, 0.5, 0.5)
  expect_named(r, c("plan_length", "length", "pitch", "plan_angle", "dihedral"))
  s <- stair_layout(2800, 190, 250)
  expect_true(is.integer(s$risers))
  expect_true(is.logical(ramp_check(1, 12, 1 / 12, 1)$all_ok))
  square <- rbind(c(0, 0), c(2, 0), c(2, 2), c(0, 2))
  p <- polygon_props(square)
  expect_equal(p$area, 4)
  expect_equal(p$cx, 1)
  hole <- rbind(c(0.5, 0.5), c(1.5, 0.5), c(1.5, 1.5), c(0.5, 1.5))
  expect_equal(polygon_with_holes_props(square, list(hole))$area, 3)
  expect_equal(polygon_volume_under_plane(square, 1, 0, 0), 4)
})

test_that("single precision calls agree with double to float accuracy", {
  expect_equal(rafter_length(12, 0.5, single = TRUE), rafter_length(12, 0.5),
               tolerance = 1e-6)
})

test_that("rejected input gives an archgeom_error and the session goes on", {
  err <- tryCatch(pitch_angle(NA_real_, 1), error = function(e) e)
  expect_s3_class(err, "archgeom_error")
  expect_true(err$status %% 256L %in% c(1L, 2L))
  expect_true(nzchar(conditionMessage(err)))
  expect_error(pitch_angle(Inf, 1), class = "archgeom_error")
  expect_error(polygon_props(rbind(c(0, 0), c(1, 0))), class = "archgeom_error")
  expect_error(grid_volume(c(1, 2, 3), columns = 2, dx = 1, dy = 1, datum = 0),
               class = "archgeom_error")
  expect_error(pitch_angle("a", 1), "must be numbers")
  expect_error(pitch_angle(1, 1, single = NA), "single")
  expect_equal(pitch_angle(0, 1), 0)
})
