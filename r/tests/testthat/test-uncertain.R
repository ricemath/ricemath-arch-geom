# Given uncertain S3 objects, when the existing function names run, then results carry the
# nominal and the uncertainty of the C library. One test_that block for each scenario of
# tests/features/archgeom_r.feature. The class below is an offline test double: a linear
# quantity with derivatives for base quantities; no uncertainty package is used.

base_var <- function(nominal, std_dev, id) {
  structure(list(nominal = nominal, std_dev = std_dev, id = id, d = stats::setNames(1, id),
                 sds = stats::setNames(std_dev, id), cov = NULL), class = "uncertain")
}

# correlation between base quantities, by id pair; the default is zero
rho_table <- new.env()
set_rho <- function(a, b, rho) {
  assign(paste(sort(c(a, b)), collapse = "|"), rho, envir = rho_table)
}
rho_of <- function(a, b) {
  if (a == b) return(1)
  get0(paste(sort(c(a, b)), collapse = "|"), envir = rho_table, ifnotfound = 0)
}
cov_of <- function(dx, dy, sds) {
  total <- 0
  for (i in names(dx)) for (j in names(dy)) {
    total <- total + dx[[i]] * dy[[j]] * rho_of(i, j) * sds[[i]] * sds[[j]]
  }
  total
}

derive <- function(nominal, d, sds) {
  sd <- sqrt(max(cov_of(d, d, sds), 0))
  structure(list(nominal = nominal, std_dev = sd, id = NULL, d = d, sds = sds), class = "uncertain")
}

Ops.uncertain <- function(e1, e2) {
  u <- function(x) if (inherits(x, "uncertain")) unclass(x) else list(nominal = x, d = numeric(0), sds = numeric(0))
  a <- u(e1)
  b <- u(e2)
  sds <- c(a$sds, b$sds)
  sds <- sds[!duplicated(names(sds))]
  merge <- function(x, y, sign) {
    ids <- union(names(x), names(y))
    out <- stats::setNames(numeric(length(ids)), ids)
    out[names(x)] <- x
    out[names(y)] <- out[names(y)] + sign * y
    out
  }
  switch(.Generic,
    "+" = derive(a$nominal + b$nominal, merge(a$d, b$d, 1), sds),
    "-" = derive(a$nominal - b$nominal, merge(a$d, b$d, -1), sds),
    "*" = {
      if (length(a$d) == 0L) {
        derive(a$nominal * b$nominal, b$d * a$nominal, sds)
      } else {
        derive(a$nominal * b$nominal, a$d * b$nominal, sds)
      }
    },
    stop("operator not supported"))
}

registerS3method("Ops", "uncertain", Ops.uncertain)

# a quantity that reports its covariance with another one, as an optional field
with_cov <- function(x) {
  x$covariance <- function(other) {
    o <- unclass(other)
    cov_of(x$d, o$d, c(x$sds, o$sds))
  }
  x
}

reference <- function() {
  path <- file.path(Sys.getenv("ARCHGEOM_REPO", "../../.."), "tests", "data", "uncertain_reference.tsv")
  rows <- strsplit(readLines(path), "\t")
  rows[vapply(rows, length, 1L) == 6L]
}
nums <- function(x) as.numeric(strsplit(x, ",")[[1]])
sd_of <- function(x) if (inherits(x, "uncertain")) x$std_dev else 0
nom_of <- function(x) if (inherits(x, "uncertain")) x$nominal else x

test_that("R plain compatibility", {
  expect_equal(names(formals(pitch_angle)), c("rise", "run", "single"))
  expect_equal(names(formals(finite_overhang_shade))[9], "single")
  expect_identical(pitch_angle(1, 2), atan2(1, 2))
  expect_true(is.numeric(pitch_angle(3.5, 0.75)))
  expect_s3_class(tryCatch(pitch_angle(1, -2), error = identity), "archgeom_error")
  expect_error(pitch_angle("a", 2), "inputs must be numbers")
  description <- readLines(file.path(Sys.getenv("ARCHGEOM_REPO", "../../.."), "r", "DESCRIPTION"))
  expect_false(any(grepl("^Imports", description)))
})

test_that("R measured inputs", {
  for (row in reference()) {
    fn <- get(row[[1]])
    x <- nums(row[[2]])
    s <- nums(row[[3]])
    for (pos in seq_along(x)) {
      args <- as.list(x)
      args[[pos]] <- base_var(x[[pos]], s[[pos]], paste0("v", pos))
      r <- do.call(fn, args)
      expect_identical(nom_of(r), do.call(fn, as.list(x)))
      g <- nums(row[[6]])[[pos]]
      expect_equal(sd_of(r), abs(g) * s[[pos]], tolerance = 1e-9)
    }
    all_measured <- lapply(seq_along(x), function(i) base_var(x[[i]], s[[i]], paste0("v", i)))
    r <- do.call(fn, all_measured)
    expect_equal(nom_of(r), as.numeric(row[[4]]), tolerance = 1e-12)
    expect_equal(sd_of(r), as.numeric(row[[5]]), tolerance = 1e-9)
    exact <- lapply(x, function(v) base_var(v, 0, "e"))
    expect_equal(sd_of(do.call(fn, exact)), 0)
  }
  h <- hip_valley(1, base_var(0.5, 0.01, "a"), 0.5)
  expect_named(h, c("plan_length", "length", "pitch", "plan_angle", "dihedral"))
  expect_true(inherits(h$length, "uncertain"))
  st <- stair_layout(base_var(2800, 5, "t"), 190, 250)
  expect_true(is.integer(st$risers))
})

test_that("R preserves correlations", {
  a <- base_var(1, 0.01, "a")
  expect_equal(sd_of(pitch_angle(a, 2) - pitch_angle(a, 2)), 0)
  b <- base_var(0.5, 0.02, "b")
  diff <- rafter_length(12, b) - rafter_length(12, b) * 0.5
  expect_equal(diff$std_dev, abs(0.5 * 12 * 0.5 / sqrt(1.25)) * 0.02, tolerance = 1e-9)
  set_rho("x", "y", 0.5)
  x <- with_cov(base_var(1, 0.01, "x"))
  y <- base_var(2, 0.02, "y")
  r <- pitch_angle(x, y)
  gx <- 0.4
  gy <- -0.2
  expected <- sqrt((gx * 0.01)^2 + (gy * 0.02)^2 + 2 * gx * gy * 0.5 * 0.01 * 0.02)
  expect_equal(sd_of(r), expected, tolerance = 1e-9)
  both <- pitch_angle(a, a)
  expect_equal(both$nominal, atan2(1, 1))
})

test_that("R rejects invalid inputs", {
  for (bad in list(-1, Inf, NaN)) {
    expect_error(pitch_angle(base_var(1, bad, "a"), 2), "std_dev of rise")
  }
  expect_s3_class(tryCatch(pitch_angle(base_var(1, 0.1, "a"), -2), error = identity), "archgeom_error")
  e <- tryCatch(pitch_angle(base_var(1, 0.1, "a"), NaN), error = identity)
  expect_match(conditionMessage(e), "run")
  e <- tryCatch(grid_volume(list(base_var(1, 0.1, "a")), 1, 1, 1, 0), error = identity)
  expect_s3_class(e, "archgeom_type_error")
  expect_match(conditionMessage(e), "array")
  e <- tryCatch(stair_layout(base_var(2849, 1, "t"), 190, 250), error = identity)
  expect_s3_class(e, "archgeom_error")
})

test_that("R warns at input limits", {
  w <- NULL
  r <- withCallingHandlers(pitch_angle(base_var(0.01, 0.01, "a"), 2),
                           warning = function(cond) {
                             w <<- cond
                             invokeRestart("muffleWarning")
                           })
  expect_s3_class(w, "near_limit")
  expect_match(conditionMessage(w), "rise")
  expect_equal(r$nominal, atan2(0.01, 2))
})

test_that("R propagates corners", {
  expect_warning(
    r <- overhang_shade(base_var(0.18, 0.005, "p"), 0.1, 2, 0.5),
    class = "near_limit"
  )
  expect_true(r$std_dev > 0)
  expect_equal(r$nominal, 0)
  expect_equal(sd_of(overhang_shade(base_var(0.18, 0, "p"), 0.1, 2, 0.5)), 0)
})

test_that("R reports jumps", {
  r <- shadow_angles(base_var(0.5, 0.01, "alt"), base_var(3.14, 0.01, "az"), 0)
  expect_true(is.na(r$horizontal))
  expect_true(nzchar(attr(r, "unavailable")[["horizontal"]]))
  expect_true(inherits(r$vertical, "uncertain"))
  expect_false(r$facing)
})

test_that("R contract and guardrails", {
  started <- Sys.time()
  invisible(pitch_angle(base_var(1, 0.01, "a"), 2))
  expect_true(as.numeric(Sys.time() - started, units = "secs") < 60)
  ns <- asNamespace("archgeom")
  expect_true(all(c("pitch_angle", "stair_landings") %in% names(.getNamespaceInfo(ns, "exports"))))
})
