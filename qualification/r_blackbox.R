args <- commandArgs(trailingOnly = TRUE)
stopifnot(length(args) == 2, grepl("^[0-9]{1,12}$", args[[1]]))
stopifnot(utils::packageVersion("chessResults") == package_version("2026.08.27"))
t <- proc.time()[["elapsed"]]
data <- suppressWarnings(chessResults::chess_results(args[[1]], user_agent = "PlyResults independent qualification (read-only)"))
elapsed <- proc.time()[["elapsed"]] - t
stopifnot(is.data.frame(data$tournament_starting_rank), is.data.frame(data$closing_rank), is.list(data$rounds))
# Private process-local output; never upload or log rows.
jsonlite::write_json(list(elapsed_seconds=elapsed, package_version=as.character(utils::packageVersion("chessResults")),
  starting=data$tournament_starting_rank, closing=data$closing_rank, rounds=data$rounds,
  dependency_versions=as.list(vapply(c("dplyr","janitor","stringr","tibble","tidyr","readr","rvest","jsonlite"),function(x)as.character(utils::packageVersion(x)),character(1)))),
  args[[2]], dataframe="rows", na="null", auto_unbox=TRUE)
