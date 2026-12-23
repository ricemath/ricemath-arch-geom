# Given the reference files of tests/data/polygon_tools, when each case is run through the
# R functions, then the value at its index is within the bound of the Rust test.
# Given an invalid ring, then an archgeom_error is raised.

data_dir <- file.path("..", "..", "..", "tests", "data", "polygon_tools")

parse_ring <- function(text) {
  v <- as.numeric(strsplit(text, ",", fixed = TRUE)[[1]])
  matrix(v, ncol = 2L, byrow = TRUE)
}

case_values <- function(fn, args, single) {
  parts <- strsplit(args, ";", fixed = TRUE)[[1]]
  ring <- parse_ring(parts[1])
  if (fn == "polygon_triangulate") {
    t <- polygon_triangulate(ring, single = single) + 1L
    total <- 0
    for (i in seq_len(nrow(t))) {
      total <- total + polygon_props(ring[t[i, ], , drop = FALSE], single = single)$area
    }
    return(c(nrow(t), total))
  }
  r <- if (fn == "polygon_clip_half_plane") {
    q <- parse_ring(parts[2])
    polygon_clip_half_plane(ring, q[1, ], q[2, ], single = single)
  } else if (fn == "polygon_clip_convex") {
    polygon_clip_convex(ring, parse_ring(parts[2]), single = single)
  } else {
    p <- as.numeric(strsplit(parts[2], ",", fixed = TRUE)[[1]])
    polygon_offset(ring, p[1], p[2], single = single)
  }
  c(nrow(r), as.vector(t(r)))
}

check_file <- function(fn, single) {
  path <- file.path(data_dir, paste0(fn, ".tsv"))
  skip_if_not(file.exists(path), "repository reference files not present")
  lines <- readLines(path)
  lines <- lines[!startsWith(lines, "#")][-1]
  eps <- if (single) 2^-23 else 2^-52
  cache <- list()
  for (line in lines) {
    f <- strsplit(line, "\t", fixed = TRUE)[[1]]
    key <- paste(f[3], f[4])
    if (is.null(cache[[key]])) cache[[key]] <- case_values(fn, f[4], single)
    got <- cache[[key]][as.integer(f[5]) + 1L]
    oracle <- as.numeric(f[7])
    bound <- as.numeric(f[9]) * eps * as.numeric(f[8])
    expect_lte(abs(got - oracle), bound, label = line)
  }
  expect_gt(length(lines), 0L)
}

for (fn in c("polygon_clip_half_plane", "polygon_clip_convex", "polygon_offset",
             "polygon_triangulate")) {
  local({
    name <- fn
    test_that(paste(name, "matches the reference file in double precision"), {
      check_file(name, FALSE)
    })
    test_that(paste(name, "matches the reference file in single precision"), {
      check_file(name, TRUE)
    })
  })
}

test_that("an invalid ring gives an archgeom_error for each function", {
  line <- function(f) tryCatch(f(), error = function(e) e)
  bad <- rbind(c(0, 0), c(2, 2), c(0, 2), c(2, 0))
  sq <- rbind(c(0, 0), c(4, 0), c(4, 4), c(0, 4))
  expect_s3_class(line(function() polygon_triangulate(bad)), "archgeom_error")
  expect_s3_class(line(function() polygon_offset(sq, 1, 0.5)), "archgeom_error")
  expect_s3_class(line(function() polygon_clip_half_plane(bad, c(0, 0), c(1, 0))),
                  "archgeom_error")
  expect_s3_class(line(function() polygon_clip_convex(sq, bad)), "archgeom_error")
})
