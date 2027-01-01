\alias{roof_areas}
\alias{stair_design}
\alias{hip_roof_framing}
\alias{overhang_fins_shade}
\alias{window_grid_shade}
\alias{winder_tread}
\alias{flight_clear_height}
\alias{winder_clear_height}
\alias{headroom_opening_start}
\alias{stair_landings}
\alias{rafter_cuts}
\alias{hip_roof_framing}
\alias{overhang_fins_shade}
\alias{window_grid_shade}
\name{archgeom}
\alias{archgeom}
\alias{archgeom_version}
\alias{pitch_angle}
\alias{pitch_from_angle}
\alias{slope_factor}
\alias{rafter_length}
\alias{hip_valley}
\alias{hip_valley_at_corner}
\alias{roof_surface_area}
\alias{gable_end_area}
\alias{prismoidal_volume}
\alias{average_end_area_volume}
\alias{frustum_volume}
\alias{cone_frustum_volume}
\alias{spherical_cap_volume}
\alias{arc_from_chord_rise}
\alias{arc_from_radius_angle}
\alias{stair_layout}
\alias{stair_check}
\alias{ramp_layout}
\alias{ramp_check}
\alias{polygon_props}
\alias{polygon_volume_under_plane}
\alias{polygon_with_holes_props}
\alias{shadow_angles}
\alias{overhang_shade}
\alias{overhang_projection}
\alias{fin_shade}
\alias{curved_ramp_slopes}
\alias{resultant_slope}
\alias{finite_overhang_shade}
\alias{spiral_stair_layout}
\alias{grid_volume}
\alias{truncated_prism_volume}
\title{Geometry calculations for buildings}
\description{
Lengths, areas, volumes, stairs, ramps, roofs and window shade. Use one length unit for
all inputs; areas use its square and volumes its cube. Angles are in radians. Pitch is
rise divided by run. Every function takes the argument \code{single}; with \code{TRUE}
the library computes in single precision.
}
\usage{
archgeom_version()
pitch_angle(rise, run, single = FALSE)
pitch_from_angle(angle, single = FALSE)
slope_factor(pitch, single = FALSE)
rafter_length(run, pitch, single = FALSE)
hip_valley(rise, pitch_a, pitch_b, single = FALSE)
hip_valley_at_corner(rise, pitch_a, pitch_b, corner, single = FALSE)
roof_surface_area(plan_area, pitch, single = FALSE)
gable_end_area(span, pitch, single = FALSE)
prismoidal_volume(a1, am, a2, length, single = FALSE)
average_end_area_volume(a1, a2, length, single = FALSE)
frustum_volume(a1, a2, height, single = FALSE)
cone_frustum_volume(r1, r2, height, single = FALSE)
spherical_cap_volume(radius, height, single = FALSE)
arc_from_chord_rise(chord, rise, single = FALSE)
arc_from_radius_angle(radius, angle, single = FALSE)
stair_layout(total_rise, max_riser, tread, single = FALSE)
stair_check(riser, tread, riser_min, riser_max, tread_min, tread_max,
            step_sum_min, step_sum_max, single = FALSE)
ramp_layout(total_rise, max_slope, max_run_rise, landing, single = FALSE)
ramp_check(rise, run, max_slope, max_run_rise, single = FALSE)
polygon_props(vertices, single = FALSE)
polygon_volume_under_plane(vertices, z0, gx, gy, single = FALSE)
polygon_with_holes_props(outer, holes = list(), single = FALSE)
shadow_angles(altitude, azimuth, wall_azimuth, single = FALSE)
overhang_shade(projection, gap, height, vertical_angle, single = FALSE)
overhang_projection(gap, height, vertical_angle, fraction, single = FALSE)
fin_shade(projection, gap, width, horizontal_angle, single = FALSE)
curved_ramp_slopes(rise, turn, centre_radius, width, single = FALSE)
resultant_slope(running, cross, single = FALSE)
finite_overhang_shade(projection, gap, left, right, width, height,
                      vertical_angle, horizontal_angle, single = FALSE)
spiral_stair_layout(total_rise, max_riser, turn, walkline_radius, single = FALSE)
grid_volume(heights, columns, dx, dy, datum, single = FALSE)
truncated_prism_volume(vertices, heights, single = FALSE)
}
\arguments{
  \item{rise, run, angle, pitch, span, height, length, radius, chord, width, gap, projection, plan_area, a1, am, a2, r1, r2, pitch_a, pitch_b, corner, total_rise, max_riser, tread, riser, riser_min, riser_max, tread_min, tread_max, step_sum_min, step_sum_max, max_slope, max_run_rise, landing, z0, gx, gy, altitude, azimuth, wall_azimuth, vertical_angle, horizontal_angle, fraction, turn, centre_radius, running, cross, left, right, walkline_radius, columns, dx, dy, datum}{Numbers.
  Lengths share one unit, angles are in radians, pitch is rise divided by run.}
  \item{vertices, outer}{A two-column matrix of x and y, or a vector of x,y pairs.}
  \item{holes}{A list of matrices, one for each hole.}
  \item{heights}{A numeric vector.}
  \item{single}{\code{TRUE} to compute in single precision. The default is \code{FALSE}.}
}
\value{
A number, or a named list of numbers. When the library rejects the input, the function
raises an error of class \code{archgeom_error} with fields \code{status}, \code{kind},
\code{field} and \code{reason}. Catch it with \code{tryCatch}.
}
\examples{
rafter_length(run = 12, pitch = 0.5)
tryCatch(pitch_angle(NA_real_, 1), archgeom_error = function(e) conditionMessage(e))
}
