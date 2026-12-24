# Uncertain scalar inputs under the existing function names.
#
# An uncertain value is an S3 object of class "uncertain": a list with a numeric `nominal` and
# `std_dev`, and optionally `covariance`, a function of another uncertain value that returns
# the covariance of the two, and `id`, a label that marks the same measured quantity. Each
# in-scope function keeps its plain body; the uncertain path runs only when an argument is an
# uncertain object. The C library gives the nominal result, the gradient and the notes; the
# result is rebuilt as nominal + sum(gradient * (input - input nominal)) with the operators of
# the caller's class, so the caller's class keeps the correlation of the results. No package
# is imported.

.u_order <- c("pitch_angle", "pitch_from_angle", "slope_factor", "rafter_length", "hip_valley",
              "hip_valley_at_corner", "roof_surface_area", "gable_end_area",
              "prismoidal_volume", "average_end_area_volume", "frustum_volume",
              "cone_frustum_volume", "spherical_cap_volume", "arc_from_chord_rise",
              "arc_from_radius_angle", "stair_layout", "spiral_stair_layout", "ramp_layout",
              "curved_ramp_slopes", "resultant_slope", "shadow_angles", "overhang_shade",
              "overhang_projection", "fin_shade", "finite_overhang_shade",
              "overhang_fins_shade", "rafter_cuts", "winder_tread", "flight_clear_height",
              "winder_clear_height", "headroom_opening_start", "stair_landings")

# Names of the outputs of each C export, in its order.
.u_outputs <- list(
  pitch_angle = "angle", pitch_from_angle = "pitch", slope_factor = "slope_factor",
  rafter_length = "length", hip_valley = .hip_labels, hip_valley_at_corner = .hip_labels,
  roof_surface_area = "area", gable_end_area = "area", prismoidal_volume = "volume",
  average_end_area_volume = "volume", frustum_volume = "volume",
  cone_frustum_volume = "volume", spherical_cap_volume = "volume",
  arc_from_chord_rise = .arc_labels, arc_from_radius_angle = .arc_labels,
  stair_layout = c("risers", "riser", "treads", "total_run", "angle", "nosing_line",
                   "step_sum"),
  spiral_stair_layout = c("risers", "riser", "treads", "tread_angle", "walkline_tread",
                          "walkline_angle", "rise_per_turn"),
  ramp_layout = c("runs", "run_rise", "run_length", "slope_length", "total_length", "angle"),
  curved_ramp_slopes = c("inner", "centre", "outer", "centre_length"),
  resultant_slope = "slope", shadow_angles = c("horizontal", "vertical", "facing"),
  overhang_shade = "fraction", overhang_projection = "projection", fin_shade = "fraction",
  finite_overhang_shade = "fraction", overhang_fins_shade = "fraction",
  rafter_cuts = c("backing_a", "backing_b", "side_cut_a", "side_cut_b"),
  winder_tread = c("narrow_width", "walkline_width", "wide_width", "area"),
  flight_clear_height = c("vertical", "normal"), winder_clear_height = "clear_height",
  headroom_opening_start = "opening_start",
  stair_landings = c("risers", "flights", "riser", "landing_height", "total_run")
)
.u_counts <- c("risers", "treads", "runs", "flights")
.u_flags <- "facing"

# Functions that take arrays: an uncertain element is a type error.
.u_batch <- c("polygon_props", "polygon_volume_under_plane", "polygon_with_holes_props",
              "grid_volume", "truncated_prism_volume", "polygon_clip_half_plane",
              "polygon_clip_convex", "polygon_offset", "polygon_triangulate",
              "hip_roof_framing", "window_grid_shade")

.is_uncertain <- function(x) inherits(x, "uncertain")

.u_field <- function(x, field) unclass(x)[[field]]

.any_uncertain <- function(args) {
  for (x in args) {
    if (is.numeric(x) && is.null(attr(x, "class"))) next
    if (.is_uncertain(x)) return(TRUE)
    if (is.list(x) && !is.object(x) && any(vapply(x, .any_uncertain_one, logical(1)))) {
      return(TRUE)
    }
  }
  FALSE
}

.any_uncertain_one <- function(x) .is_uncertain(x) || (is.list(x) && .any_uncertain(x))

.u_stop <- function(class, ...) {
  stop(structure(class = c(class, "error", "condition"),
                 list(message = paste0(...), call = NULL)))
}

.u_same <- function(a, b) {
  ia <- .u_field(a, "id")
  ib <- .u_field(b, "id")
  if (!is.null(ia) && !is.null(ib)) return(identical(ia, ib))
  identical(a, b)
}

# nominal, std_dev, measured flag of one argument
.u_read <- function(name, label, x) {
  if (!.is_uncertain(x)) {
    if (!is.numeric(x) || length(x) != 1L || is.object(x)) {
      stop(name, ": inputs must be numbers", call. = FALSE)
    }
    return(list(nominal = as.double(x), sd = 0, measured = FALSE))
  }
  nominal <- .u_field(x, "nominal")
  sd <- .u_field(x, "std_dev")
  if (!is.numeric(sd) || length(sd) != 1L || is.na(sd) || !is.finite(sd) || sd < 0) {
    stop(name, ": std_dev of ", label, " must be finite and >= 0", call. = FALSE)
  }
  if (!is.numeric(nominal) || length(nominal) != 1L) {
    stop(name, ": inputs must be numbers", call. = FALSE)
  }
  list(nominal = as.double(nominal), sd = as.double(sd), measured = TRUE)
}

.u_correlation <- function(vals, reads) {
  n <- length(vals)
  m <- diag(n)
  used <- FALSE
  for (i in seq_len(n - 1L)) {
    for (j in (i + 1L):n) {
      if (!reads[[i]]$measured || !reads[[j]]$measured) next
      si <- reads[[i]]$sd
      sj <- reads[[j]]$sd
      if (si == 0 || sj == 0) next
      rho <- 0
      if (.u_same(vals[[i]], vals[[j]])) {
        rho <- 1
      } else {
        cov <- .u_field(vals[[i]], "covariance")
        if (is.function(cov)) rho <- as.double(cov(vals[[j]])) / (si * sj)
      }
      if (rho != 0) {
        m[i, j] <- rho
        m[j, i] <- rho
        used <- TRUE
      }
    }
  }
  if (used) as.double(t(m)) else NULL
}

.u_note_text <- function(note) .Call(ag_note_text, as.integer(note))

.u_raise <- function(name, status, field, reason, labels) {
  position <- status %/% 256L
  if (!nzchar(field) && position > 0L && position <= length(labels)) {
    field <- labels[[position]]
  }
  res <- list(status = as.integer(status), field = field, reason = reason)
  err <- .fail(res, name)
  extra <- c("6" = "bad_std_dev", "7" = "bad_correlation", "8" = "unavailable")[as.character(status %% 256L)]
  if (!is.na(extra) && identical(err$kind, "unknown")) {
    err$kind <- unname(extra)
    err$message <- sub(": unknown", paste0(": ", err$kind), err$message, fixed = TRUE)
  }
  stop(err)
}

.u_warn <- function(name, notes, labels) {
  seen <- integer(0)
  for (note in notes) {
    if (note %% 256L != 1L || note %in% seen) next
    seen <- c(seen, note)
    position <- note %/% 256L
    input <- if (position >= 1L && position <= length(labels)) labels[[position]] else NA_character_
    text <- if (is.na(input)) {
      paste0(name, ": an input is within two standard deviations of a formula seam")
    } else {
      paste0(name, ": input ", input, " is within two standard deviations of a limit")
    }
    warning(structure(class = c("near_limit", "warning", "condition"),
                      list(message = text, call = NULL, input = input)))
  }
}

.u_run <- function(name, vals, single) {
  if (name %in% .u_batch) {
    .u_stop("archgeom_type_error", name,
            ": uncertain values are not accepted as array elements; pass plain numbers")
  }
  if (!is.logical(single) || length(single) != 1L || is.na(single)) {
    stop(name, ": single must be TRUE or FALSE", call. = FALSE)
  }
  labels <- names(vals)
  reads <- Map(function(label, x) .u_read(name, label, x), labels, vals)
  n <- length(vals)
  fields <- .u_outputs[[name]]
  m <- length(fields)
  corr <- .u_correlation(vals, reads)
  res <- .Call(ag_propagate, match(name, .u_order) - 1L,
               vapply(reads, function(r) r$nominal, numeric(1)),
               vapply(reads, function(r) r$sd, numeric(1)), corr, m, single)
  if (res[[1L]] != 0L) .u_raise(name, res[[1L]], res[[2L]], res[[3L]], labels)
  notes <- res[[6L]]
  .u_warn(name, notes, labels)
  available <- notes %% 256L != 2L
  if (!any(available) || (m == 1L && !available[[1L]])) {
    .u_raise(name, 8L, fields[[1L]], .u_note_text(notes[[1L]]), labels)
  }
  out <- vector("list", m)
  why <- character(0)
  for (k in seq_len(m)) {
    if (!available[[k]]) {
      out[[k]] <- NA_real_
      why[[fields[[k]]]] <- .u_note_text(notes[[k]])
    } else if (fields[[k]] %in% .u_counts) {
      out[[k]] <- as.integer(res[[4L]][[k]])
    } else if (fields[[k]] %in% .u_flags) {
      out[[k]] <- res[[4L]][[k]] != 0
    } else {
      v <- res[[4L]][[k]]
      for (i in seq_len(n)) {
        if (reads[[i]]$measured) {
          v <- v + res[[7L]][[(k - 1L) * n + i]] * (vals[[i]] - reads[[i]]$nominal)
        }
      }
      out[[k]] <- v
    }
  }
  if (m == 1L) return(out[[1L]])
  names(out) <- fields
  attr(out, "unavailable") <- why
  out
}

# Put the uncertain check in front of the plain body of an exported function.
.u_install <- function(name, env) {
  plain <- get(name, envir = env)
  args <- setdiff(names(formals(plain)), "single")
  named <- as.call(c(list(as.name("list")), stats::setNames(lapply(args, as.name), args)))
  guard <- bquote(if (.any_uncertain(.(named))) {
    return(.u_run(.(name), .(named), single))
  })
  old <- body(plain)
  rest <- if (is.call(old) && identical(old[[1L]], as.name("{"))) as.list(old)[-1L] else list(old)
  body(plain) <- as.call(c(as.name("{"), guard, rest))
  assign(name, plain, envir = env)
}

local({
  ns <- topenv()
  for (nm in c(names(.u_outputs), .u_batch)) .u_install(nm, ns)
})
