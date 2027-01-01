# Given generated whole-task rows, public wrappers preserve values and failure fields.
test_that("whole task functions replay generated cases", {
  data <- read.delim("../../../tests/data/whole_task.tsv", comment.char = "#",
                     colClasses = "character", check.names = FALSE)
  expect_gt(nrow(data), 0)
  expect_setequal(unique(data[["function"]]), c("roof_areas", "stair_design"))
  for (single in c(FALSE, TRUE)) {
  for (i in seq_len(nrow(data))) {
    row <- data[i, ]
    args <- as.list(as.numeric(strsplit(row$args, ",", fixed = TRUE)[[1]]))
    got <- tryCatch(do.call(get(row[["function"]], mode = "function"), c(args, list(single = single))), error = identity)
    if (row$error != "-") {
      expect_s3_class(got, "archgeom_error")
      parts <- strsplit(row$error, ":", fixed = TRUE)[[1]]
      if (length(parts) == 2L) expect_identical(got$field, parts[2])
    } else {
      expect_false(inherits(got, "error"))
      fields <- if (row[["function"]] == "roof_areas") {
        c("plan_area", "roof_area", "eave_length", "ridge_length", "rake_length",
          "hip_length", "gable_wall_area", "rise", "rafter_length")
      } else {
        c("risers", "riser", "treads", "total_run", "angle", "nosing_line", "step_sum",
          "all_ok", "opening_start")
      }
      actual <- as.double(got[[fields[as.integer(row$index) + 1L]]])
      expect_lte(abs(actual - as.double(row$o)),
                 as.double(row$k) * (if (single) 2^-23 else .Machine$double.eps) * as.double(row$scale))
      if (row[["function"]] == "stair_design") {
        one_args <- args
        one_args[[1]] <- one_args[[2]]
        one <- do.call(stair_design, c(one_args, list(single = single)))
        expect_false(one$has_opening_start)
        expect_true(is.nan(one$opening_start))
        expect_identical(got$has_opening_start, got$treads > 0)
        expect_identical(got$all_ok, got$riser_ok && got$tread_ok && got$step_sum_ok)
      }
    }
  }
  }
})
