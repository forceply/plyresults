args <- commandArgs(trailingOnly = TRUE)
stopifnot(length(args) == 2, grepl("^[0-9]{1,12}$", args[[1]]))
stopifnot(utils::packageVersion("chessResults") == package_version("2026.08.27"))
t <- proc.time()[["elapsed"]]
data <- suppressWarnings(chessResults::chess_results(args[[1]], user_agent = "PlyResults independent qualification (read-only)"))
elapsed <- proc.time()[["elapsed"]] - t
stopifnot(is.data.frame(data$tournament_starting_rank), is.data.frame(data$closing_rank), is.list(data$rounds))
# Private process-local output; never upload or log rows.
installed <- utils::installed.packages()
closure <- tools::package_dependencies("chessResults", db=installed, which=c("Depends","Imports","LinkingTo"), recursive=TRUE)[[1]]
closure <- sort(intersect(unique(c(closure,"chessResults","jsonlite")), rownames(installed)))
locked <- unlist(jsonlite::fromJSON("qualification/r-dependency-lock.json"), use.names=TRUE)
stopifnot(setequal(closure,names(locked)))
stopifnot(all(installed[names(locked),"Version"]==locked))

expected <- c(dplyr="1.2.1",janitor="2.2.1",stringr="1.6.0",tibble="3.3.1",tidyr="1.3.2",readr="2.2.0",rvest="1.1.0",jsonlite="2.1.0")
stopifnot(all(vapply(names(expected),function(n)as.character(utils::packageVersion(n)),character(1))==expected))
jsonlite::write_json(list(dependency_closure=as.list(setNames(installed[closure,"Version"],closure)), elapsed_seconds=elapsed, package_version=as.character(utils::packageVersion("chessResults")),
  starting=data$tournament_starting_rank, closing=data$closing_rank, rounds=data$rounds,
  dependency_versions=as.list(vapply(c("dplyr","janitor","stringr","tibble","tidyr","readr","rvest","jsonlite"),function(x)as.character(utils::packageVersion(x)),character(1)))),
  args[[2]], dataframe="rows", na="null", auto_unbox=TRUE)
