# Calls into the C library through one entry point. Each exported function checks its
# inputs, calls the library and gives the result names. A rejected input raises an R
# condition of class "archgeom_error"; it never stops the R session.

.fail <- function(res, name) {
  kind <- .Call(ag_kind_name, as.integer(res$status %% 256L))
  text <- if (nzchar(res$field)) paste0(" (", res$field, ": ", res$reason, ")") else ""
  structure(
    class = c("archgeom_error", "error", "condition"),
    list(message = paste0(name, ": ", kind, text), call = NULL,
         status = res$status, kind = kind, field = res$field, reason = res$reason)
  )
}

.run <- function(id, args, single, name) {
  if (!is.numeric(args)) stop(name, ": inputs must be numbers", call. = FALSE)
  if (!is.logical(single) || length(single) != 1L || is.na(single)) {
    stop(name, ": single must be TRUE or FALSE", call. = FALSE)
  }
  res <- .Call(ag_call, as.integer(id), as.double(args), single)
  if (res$status != 0L) stop(.fail(res, name))
  res$values
}

.scalar <- function(id, name, single, ...) {
  unname(.run(id, c(...), single, name))
}

.named <- function(id, name, single, args, labels) {
  stats::setNames(as.list(.run(id, args, single, name)), labels)
}

.flags <- function(x) lapply(x, function(v) v != 0)

.xy <- function(v, name) {
  if (is.matrix(v)) {
    if (ncol(v) != 2L) stop(name, ": vertices must have two columns", call. = FALSE)
    return(as.vector(t(v)))
  }
  if (!is.numeric(v) || length(v) %% 2L != 0L) {
    stop(name, ": vertices must be a two-column matrix or x,y pairs", call. = FALSE)
  }
  as.vector(v)
}

.hip_labels <- c("plan_length", "length", "pitch", "plan_angle", "dihedral")
.arc_labels <- c("radius", "angle", "chord", "rise", "arc_length", "area")
.poly_labels <- c("area", "signed_area", "perimeter", "cx", "cy")

#' Version text of the C library.
#' @export
archgeom_version <- function() .Call(ag_version)

#' @export
pitch_angle <- function(rise, run, single = FALSE) .scalar(0L, "pitch_angle", single, rise, run)

#' @export
pitch_from_angle <- function(angle, single = FALSE) {
  .scalar(1L, "pitch_from_angle", single, angle)
}

#' @export
slope_factor <- function(pitch, single = FALSE) .scalar(2L, "slope_factor", single, pitch)

#' @export
rafter_length <- function(run, pitch, single = FALSE) {
  .scalar(3L, "rafter_length", single, run, pitch)
}

#' @export
hip_valley <- function(rise, pitch_a, pitch_b, single = FALSE) {
  .named(4L, "hip_valley", single, c(rise, pitch_a, pitch_b), .hip_labels)
}

#' @export
hip_valley_at_corner <- function(rise, pitch_a, pitch_b, corner, single = FALSE) {
  .named(27L, "hip_valley_at_corner", single, c(rise, pitch_a, pitch_b, corner), .hip_labels)
}

#' @export
roof_surface_area <- function(plan_area, pitch, single = FALSE) {
  .scalar(5L, "roof_surface_area", single, plan_area, pitch)
}

#' @export
gable_end_area <- function(span, pitch, single = FALSE) {
  .scalar(6L, "gable_end_area", single, span, pitch)
}

#' @export
prismoidal_volume <- function(a1, am, a2, length, single = FALSE) {
  .scalar(7L, "prismoidal_volume", single, a1, am, a2, length)
}

#' @export
average_end_area_volume <- function(a1, a2, length, single = FALSE) {
  .scalar(8L, "average_end_area_volume", single, a1, a2, length)
}

#' @export
frustum_volume <- function(a1, a2, height, single = FALSE) {
  .scalar(9L, "frustum_volume", single, a1, a2, height)
}

#' @export
cone_frustum_volume <- function(r1, r2, height, single = FALSE) {
  .scalar(10L, "cone_frustum_volume", single, r1, r2, height)
}

#' @export
spherical_cap_volume <- function(radius, height, single = FALSE) {
  .scalar(11L, "spherical_cap_volume", single, radius, height)
}

#' @export
arc_from_chord_rise <- function(chord, rise, single = FALSE) {
  .named(12L, "arc_from_chord_rise", single, c(chord, rise), .arc_labels)
}

#' @export
arc_from_radius_angle <- function(radius, angle, single = FALSE) {
  .named(13L, "arc_from_radius_angle", single, c(radius, angle), .arc_labels)
}

#' @export
stair_layout <- function(total_rise, max_riser, tread, single = FALSE) {
  r <- .named(14L, "stair_layout", single, c(total_rise, max_riser, tread),
              c("risers", "riser", "treads", "total_run", "angle", "nosing_line", "step_sum"))
  r$risers <- as.integer(r$risers)
  r$treads <- as.integer(r$treads)
  r
}

#' @export
stair_check <- function(riser, tread, riser_min, riser_max, tread_min, tread_max,
                        step_sum_min, step_sum_max, single = FALSE) {
  .flags(.named(15L, "stair_check", single,
                c(riser, tread, riser_min, riser_max, tread_min, tread_max, step_sum_min,
                  step_sum_max),
                c("riser_ok", "tread_ok", "step_sum_ok", "all_ok")))
}

#' @export
ramp_layout <- function(total_rise, max_slope, max_run_rise, landing, single = FALSE) {
  r <- .named(16L, "ramp_layout", single, c(total_rise, max_slope, max_run_rise, landing),
              c("runs", "run_rise", "run_length", "slope_length", "total_length", "angle"))
  r$runs <- as.integer(r$runs)
  r
}

#' @export
ramp_check <- function(rise, run, max_slope, max_run_rise, single = FALSE) {
  .flags(.named(17L, "ramp_check", single, c(rise, run, max_slope, max_run_rise),
                c("slope_ok", "rise_ok", "all_ok")))
}

#' @export
polygon_props <- function(vertices, single = FALSE) {
  .named(18L, "polygon_props", single, .xy(vertices, "polygon_props"), .poly_labels)
}

#' @export
polygon_volume_under_plane <- function(vertices, z0, gx, gy, single = FALSE) {
  .scalar(19L, "polygon_volume_under_plane", single, z0, gx, gy,
          .xy(vertices, "polygon_volume_under_plane"))
}

#' @export
polygon_with_holes_props <- function(outer, holes = list(), single = FALSE) {
  rings <- c(list(outer), holes)
  flat <- unlist(lapply(rings, function(m) {
    xy <- .xy(m, "polygon_with_holes_props")
    c(length(xy) / 2, xy)
  }))
  .named(24L, "polygon_with_holes_props", single, flat, .poly_labels)
}

#' @export
shadow_angles <- function(altitude, azimuth, wall_azimuth, single = FALSE) {
  r <- .named(20L, "shadow_angles", single, c(altitude, azimuth, wall_azimuth),
              c("horizontal", "vertical", "facing"))
  r$facing <- r$facing != 0
  r
}

#' @export
overhang_shade <- function(projection, gap, height, vertical_angle, single = FALSE) {
  .scalar(21L, "overhang_shade", single, projection, gap, height, vertical_angle)
}

#' @export
overhang_projection <- function(gap, height, vertical_angle, fraction, single = FALSE) {
  .scalar(22L, "overhang_projection", single, gap, height, vertical_angle, fraction)
}

#' @export
fin_shade <- function(projection, gap, width, horizontal_angle, single = FALSE) {
  .scalar(23L, "fin_shade", single, projection, gap, width, horizontal_angle)
}

#' @export
curved_ramp_slopes <- function(rise, turn, centre_radius, width, single = FALSE) {
  .named(25L, "curved_ramp_slopes", single, c(rise, turn, centre_radius, width),
         c("inner", "centre", "outer", "centre_length"))
}

#' @export
resultant_slope <- function(running, cross, single = FALSE) {
  .scalar(26L, "resultant_slope", single, running, cross)
}

#' @export
finite_overhang_shade <- function(projection, gap, left, right, width, height,
                                  vertical_angle, horizontal_angle, single = FALSE) {
  .scalar(28L, "finite_overhang_shade", single, projection, gap, left, right, width, height,
          vertical_angle, horizontal_angle)
}

#' @export
spiral_stair_layout <- function(total_rise, max_riser, turn, walkline_radius, single = FALSE) {
  r <- .named(29L, "spiral_stair_layout", single,
              c(total_rise, max_riser, turn, walkline_radius),
              c("risers", "riser", "treads", "tread_angle", "walkline_tread",
                "walkline_angle", "rise_per_turn"))
  r$risers <- as.integer(r$risers)
  r$treads <- as.integer(r$treads)
  r
}

#' @export
grid_volume <- function(heights, columns, dx, dy, datum, single = FALSE) {
  .scalar(30L, "grid_volume", single, columns, dx, dy, datum, heights)
}

#' @export
truncated_prism_volume <- function(vertices, heights, single = FALSE) {
  .scalar(31L, "truncated_prism_volume", single, .xy(vertices, "truncated_prism_volume"),
          heights)
}

# One numbered call without the error step; the tests use it to replay the fixture records.
.replay_call <- function(id, args, single) {
  .Call(ag_call, as.integer(id), as.double(args), single)
}

#' @export
winder_tread <- function(angle, inner_distance, stair_width, walkline_distance, single = FALSE) {
  .named(32L, "winder_tread", single, c(angle, inner_distance, stair_width, walkline_distance), c("narrow_width", "walkline_width", "wide_width", "area"))
}

#' @export
flight_clear_height <- function(total_rise, total_run, opening_start, opening_height, single = FALSE) {
  .named(33L, "flight_clear_height", single, c(total_rise, total_run, opening_start, opening_height), c("vertical", "normal"))
}

#' @export
winder_clear_height <- function(turn, winder_rise, opening_angle, opening_height, single = FALSE) {
  .scalar(34L, "winder_clear_height", single, turn, winder_rise, opening_angle, opening_height)
}

#' @export
headroom_opening_start <- function(total_rise, total_run, opening_height, min_clear, single = FALSE) {
  .scalar(35L, "headroom_opening_start", single, total_rise, total_run, opening_height, min_clear)
}

#' @export
stair_landings <- function(total_rise, max_riser, max_flight_rise, tread_depth, landing_depth, single = FALSE) {
  .named(36L, "stair_landings", single, c(total_rise, max_riser, max_flight_rise, tread_depth, landing_depth), c("risers", "flights", "landings", "risers_longest", "risers_shortest", "riser", "landing_height", "total_run"))
}

#' @export
rafter_cuts <- function(pitch_a, pitch_b, single = FALSE) {
  .named(37L, "rafter_cuts", single, c(pitch_a, pitch_b), c("backing_a", "backing_b", "side_cut_a", "side_cut_b"))
}

#' @export
hip_roof_framing <- function(length, width, pitch, spacing, single = FALSE) {
  values <- .run(38L, c(length, width, pitch, spacing), single, "hip_roof_framing")
  groups <- matrix(values, ncol = 3, byrow = TRUE)
  lapply(seq_len(nrow(groups)), function(i) {
    stats::setNames(as.list(groups[i, ]), c("kind", "count", "length"))
  })
}
#' @export
overhang_fins_shade <- function(projection, gap, left, right, fin_projection, width, height,
                                vertical_angle, horizontal_angle, single = FALSE) {
  .scalar(39L, "overhang_fins_shade", single, projection, gap, left, right, fin_projection,
          width, height, vertical_angle, horizontal_angle)
}
#' @export
window_grid_shade <- function(projection, gap, left, right, fin_projection, window_width,
                              window_height, spacing_x, spacing_y, columns, rows,
                              vertical_angle, horizontal_angle, single = FALSE) {
  values <- .run(40L, c(projection, gap, left, right, fin_projection, window_width,
                        window_height, spacing_x, spacing_y, columns, rows,
                        vertical_angle, horizontal_angle), single, "window_grid_shade")
  list(cells = head(values, -1), total = tail(values, 1))
}

.ring_matrix <- function(flat) {
  matrix(flat, ncol = 2L, byrow = TRUE, dimnames = list(NULL, c("x", "y")))
}

.line_point <- function(p, name) {
  if (!is.numeric(p) || length(p) != 2L) stop(name, ": a line point must be c(x, y)", call. = FALSE)
  as.double(p)
}

#' @export
polygon_clip_half_plane <- function(vertices, line_start, line_end, single = FALSE) {
  name <- "polygon_clip_half_plane"
  v <- .xy(vertices, name)
  .ring_matrix(.run(41L, c(.line_point(line_start, name), .line_point(line_end, name), v),
                    single, name))
}

#' @export
polygon_clip_convex <- function(vertices, clip, single = FALSE) {
  name <- "polygon_clip_convex"
  v <- .xy(vertices, name)
  .ring_matrix(.run(42L, c(length(v), v, .xy(clip, name)), single, name))
}

#' @export
polygon_offset <- function(vertices, distance, miter_limit, single = FALSE) {
  name <- "polygon_offset"
  .ring_matrix(.run(43L, c(distance, miter_limit, .xy(vertices, name)), single, name))
}

#' Triangles as a matrix with three columns of 0-based vertex row indices.
#' @export
polygon_triangulate <- function(vertices, single = FALSE) {
  name <- "polygon_triangulate"
  t <- matrix(as.integer(.run(44L, .xy(vertices, name), single, name)), ncol = 3L, byrow = TRUE)
  colnames(t) <- c("a", "b", "c")
  t
}

#' Rectangular gable (kind 0) or hip (kind 1) roof areas and lengths.
#' @export
roof_areas <- function(kind, length, width, pitch, overhang, single = FALSE) {
  .named(45L, "roof_areas", single, c(kind, length, width, pitch, overhang),
         c("plan_area", "roof_area", "eave_length", "ridge_length", "rake_length",
           "hip_length", "gable_wall_area", "rise", "rafter_length"))
}

#' Stair layout, caller limit checks and opening position in one call.
#' @export
stair_design <- function(total_rise, max_riser, tread, riser_min, riser_max,
                         tread_min, tread_max, step_sum_min, step_sum_max,
                         opening_height, min_clear, single = FALSE) {
  r <- .named(46L, "stair_design", single,
              c(total_rise, max_riser, tread, riser_min, riser_max, tread_min, tread_max,
                step_sum_min, step_sum_max, opening_height, min_clear),
              c("risers", "riser", "treads", "total_run", "angle", "nosing_line",
                "step_sum", "riser_ok", "tread_ok", "step_sum_ok", "all_ok",
                "opening_start", "has_opening_start"))
  for (name in c("riser_ok", "tread_ok", "step_sum_ok", "all_ok", "has_opening_start")) {
    r[[name]] <- r[[name]] != 0
  }
  r
}
