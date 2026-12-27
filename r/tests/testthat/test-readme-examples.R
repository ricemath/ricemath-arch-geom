# Given the R page r/README.md, when its examples (the ```r blocks followed by their output
# block) run in order in one new environment, then every example runs without an error.
# A missing page fails the test.

page <- normalizePath(test_path("../../README.md"), mustWork = FALSE)

readme_examples <- function(lines) {
  examples <- list()
  i <- 1L
  n <- length(lines)
  while (i <= n) {
    if (lines[i] == "```r") {
      j <- i + 1L
      while (j <= n && lines[j] != "```") j <- j + 1L
      code <- if (j > i + 1L) lines[(i + 1L):(j - 1L)] else character()
      k <- j + 1L
      while (k <= n && !nzchar(lines[k])) k <- k + 1L
      if (k <= n && lines[k] == "```text") examples[[length(examples) + 1L]] <- code
      i <- j + 1L
    } else {
      i <- i + 1L
    }
  }
  examples
}

test_that("the R page is present and has examples", {
  expect_true(file.exists(page), info = "r/README.md is missing")
  expect_gt(length(readme_examples(readLines(page, warn = FALSE))), 0L)
})

test_that("the examples of the R page run in order in one new environment", {
  examples <- readme_examples(readLines(page, warn = FALSE))
  env <- new.env(parent = globalenv())
  for (k in seq_along(examples)) {
    failure <- tryCatch({
      for (expr in parse(text = examples[[k]])) eval(expr, env)
      NULL
    }, error = function(e) conditionMessage(e))
    expect_null(failure, info = paste("example", k, "of r/README.md"))
  }
})
