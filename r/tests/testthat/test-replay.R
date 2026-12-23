# Given the result records of the repository fixtures, when each record is called through
# the R package, then every value agrees in all 64 bits and every error agrees in code and
# field.

results_path <- Sys.getenv("RICEMATH_ARCH_GEOM_RESULTS", unset = "")

from_bits <- function(hex) {
  bytes <- as.raw(strtoi(substring(hex, seq(1, 15, 2), seq(2, 16, 2)), 16L))
  readBin(rev(bytes), "double", n = 1L, endian = "little")
}

to_bits <- function(x) {
  paste(rev(as.character(writeBin(x, raw(), endian = "little"))), collapse = "")
}

replay_line <- function(line) {
  col <- strsplit(line, "\t", fixed = TRUE)[[1]]
  single <- col[2] == "f32"
  id <- as.integer(col[3])
  args <- if (col[5] == "-") numeric() else vapply(strsplit(col[5], ",")[[1]], from_bits, 0)
  got <- archgeom:::.replay_call(id, unname(args), single)
  want_status <- as.integer(col[7])
  # The C numbering counts the length parameters that the numbered record omits.
  if ((id == 24L && col[8] == "holes") || (id == 30L && want_status >= 512L)) {
    want_status <- want_status + 256L
  }
  if (want_status >= 256L && id %in% c(39L, 40L)) {
    positions <- if (id == 39L) c(0,0,0,0,1,2,3,4,5) else c(0,0,0,0,1,2,2,2,2,2,2,3,4)
    want_status <- as.integer(want_status %% 256L + 256L * (positions[want_status %/% 256L] + 1L))
  }
  if (col[6] == "-") {
    return(identical(got$status, want_status) && identical(got$field, if (col[8] == "-") "" else col[8]))
  }
  want <- strsplit(col[6], ",")[[1]]
  got$status == 0L && want_status == 0L &&
    identical(vapply(got$values[seq_along(want)], to_bits, ""), want)
}

test_that("every fixture record replays with the same bits, status and field", {
  skip_if(results_path == "", "RICEMATH_ARCH_GEOM_RESULTS is not set")
  lines <- readLines(results_path)
  end <- lines[length(lines)]
  records <- lines[startsWith(lines, "R\t")]
  expect_identical(end, paste("END", length(records)))
  expect_gt(length(records), 1000L)
  ok <- vapply(records, replay_line, TRUE)
  expect_true(all(ok), info = paste(head(records[!ok], 5), collapse = "\n"))
  ids <- unique(vapply(strsplit(records, "\t", fixed = TRUE), `[`, "", 3))
  expect_length(ids, 41L)
  expect_setequal(unique(vapply(strsplit(records, "\t", fixed = TRUE), `[`, "", 2)),
                  c("f32", "f64"))
})

test_that("a changed expected value is detected by the replay", {
  skip_if(results_path == "", "RICEMATH_ARCH_GEOM_RESULTS is not set")
  lines <- readLines(results_path)
  line <- lines[startsWith(lines, "R\tf64\t2\t")][1]
  col <- strsplit(line, "\t", fixed = TRUE)[[1]]
  col[6] <- to_bits(from_bits(col[6]) + 1)
  expect_true(replay_line(line))
  expect_false(replay_line(paste(col, collapse = "\t")))
})

# Given the nine additions, public wrappers must preserve the native result and error.
test_that("new public functions preserve native bits and complete failure positions", {
  skip_if(results_path == "", "RICEMATH_ARCH_GEOM_RESULTS is not set")
  names <- c("winder_tread", "flight_clear_height", "winder_clear_height",
             "headroom_opening_start", "stair_landings", "rafter_cuts",
             "hip_roof_framing", "overhang_fins_shade", "window_grid_shade")
  records <- readLines(results_path)
  records <- records[startsWith(records, "R\t")]
  for (line in records) {
    col <- strsplit(line, "\t", fixed = TRUE)[[1]]
    id <- as.integer(col[3])
    if (id < 32L) next
    args <- vapply(strsplit(col[5], ",")[[1]], from_bits, 0)
    single <- col[2] == "f32"
    want <- .replay_call(id, unname(args), single)
    got <- tryCatch(do.call(get(names[id - 31L], mode = "function"),
                            c(unname(as.list(args)), list(single = single))),
                    archgeom_error = function(e) e)
    if (want$status != 0L) {
      expect_s3_class(got, "archgeom_error")
      expect_identical(got$status, want$status)
      expect_identical(got$field, want$field)
    } else {
      expect_identical(vapply(as.double(unlist(got)), to_bits, ""),
                       vapply(want$values, to_bits, ""))
    }
  }
})
