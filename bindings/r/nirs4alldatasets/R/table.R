# SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later

#' Browse and prepare public datasets
#'
#' `n4ds_catalog()` returns embedded public metadata offline. Inspect each
#' source's `status`, `reason` and `resources` before choosing a supported source.
#' `n4ds_export_csv()` invokes the source's Rust recipe and writes
#' the CSV, relative IO specification, provenance and dataset lock together.
#' `n4ds_get()` additionally reads the prepared table, IO specification and
#' provenance into R.
#'
#' @rdname n4ds_get
#' @param dataset_id Public catalog identifier as a character scalar.
#' @param source_id Source name, ID, or one-based choice such as `"#1"`.
#'   NULL selects the first source in the catalog.
#' @param version Dataset version name or one-based choice such as `"#1"`.
#' @param view Dataset view name or one-based choice such as `"#1"`.
#' @param partition Partition name or one-based choice such as `"#1"`.
#' @param locked Path to an exported `dataset.lock.json`. Supply this instead
#'   of source, version, view and partition selectors.
#' @param path Original file with its declared name, or the directory containing
#'   it. A supplied path uses local files only. NULL requests origin retrieval.
#' @param output_dir New directory under an existing parent. For `n4ds_get()`
#'   the default lasts for the R session. Keep the four files together.
#' @param cache_dir Optional path for the native retrieval cache.
#' @param timeout_secs Optional positive whole number of seconds per request.
#' @param max_total_bytes Optional positive whole number limiting downloaded bytes.
#' @return `n4ds_originals()` returns the resource paths, checksums and separate ok and verified flags.
#'   `n4ds_catalog()` returns a list with schema, datasets and provenance.
#'   `n4ds_export_csv()` returns dataset_id, the resolved selection, and paths
#'   csv, io_spec, provenance and lock.
#'   `n4ds_get()` adds the data frame data, parsed IO specification spec and
#'   parsed provenance proof. Identifiers, metadata and categorical targets
#'   remain character vectors. Empty fields become NA. Columns declared ignored
#'   by the selected view are omitted from data. The download hash records
#'   observed origin bytes.
#' @examples
#' catalog <- n4ds_catalog()
#' catalog$datasets[[1]]$sources[[1]]$status
#' @export
n4ds_catalog <- function() {
  result <- .Call("r_n4ds_table_catalog", "", "", PACKAGE = "nirs4alldatasets")
  jsonlite::fromJSON(result, simplifyVector = FALSE)
}

#' @rdname n4ds_get
#' @return `n4ds_info()` returns the installed choices and defaults for one dataset.
#'   A partition list is present only for replayable assignments.
#' @export
n4ds_info <- function(dataset_id) {
  id <- table_string(dataset_id, "dataset_id")
  result <- .Call("r_n4ds_table_catalog", id, "", PACKAGE = "nirs4alldatasets")
  jsonlite::fromJSON(result, simplifyVector = FALSE)
}

table_string <- function(value, name) {
  if (!is.character(value) || length(value) != 1L || is.na(value) || !nzchar(trimws(value))) {
    stop(name, " must be a non-empty character scalar", call. = FALSE)
  }
  enc2utf8(unname(value))
}

table_limit <- function(value, name) {
  if (is.null(value)) return(NULL)
  if (!is.numeric(value) || length(value) != 1L || !is.finite(value) ||
      value < 1 || value >= 2^53 || value != trunc(value)) {
    stop(name, " must be a positive, exactly representable whole number", call. = FALSE)
  }
  unname(value)
}

#' @rdname n4ds_get
#' @export
n4ds_export_csv <- function(dataset_id, output_dir, source_id = NULL, path = NULL,
                            cache_dir = NULL, timeout_secs = NULL, max_total_bytes = NULL,
                            version = NULL, view = NULL, partition = NULL, locked = NULL) {
  dataset_id <- table_string(dataset_id, "dataset_id")
  output_dir <- path.expand(table_string(output_dir, "output_dir"))
  parent <- normalizePath(dirname(output_dir), winslash = "/", mustWork = TRUE)
  opts_json <- table_options(path, cache_dir, timeout_secs, max_total_bytes,
                             source_id = if (!is.null(source_id)) table_string(source_id, "source_id"),
                             output_dir = file.path(parent, basename(output_dir)),
                             version = if (!is.null(version)) table_string(version, "version"),
                             view = if (!is.null(view)) table_string(view, "view"),
                             partition = if (!is.null(partition)) table_string(partition, "partition"),
                             locked = if (!is.null(locked)) path.expand(table_string(locked, "locked")))
  result <- .Call("r_n4ds_get_table", dataset_id, opts_json, PACKAGE = "nirs4alldatasets")
  jsonlite::fromJSON(result, simplifyVector = FALSE)
}

#' @rdname n4ds_get
#' @export
n4ds_get <- function(dataset_id, source_id = NULL, path = NULL, output_dir = tempfile("n4ds-"),
                     cache_dir = NULL, timeout_secs = NULL, max_total_bytes = NULL,
                     version = NULL, view = NULL, partition = NULL, locked = NULL) {
  result <- n4ds_export_csv(dataset_id, output_dir, source_id, path,
                           cache_dir, timeout_secs, max_total_bytes,
                           version = version, view = view, partition = partition, locked = locked)
  result$spec <- jsonlite::fromJSON(result$io_spec, simplifyVector = FALSE)
  result$proof <- jsonlite::fromJSON(result$provenance, simplifyVector = FALSE)
  result$data <- read_prepared_table(result$csv, result$spec, result$proof)
  result
}

# Apply declared roles by name and keep the exported CSV column order.
# Automatic type conversion loses leading zeroes, large identifiers, literal
# "NA" and numeric class labels.
read_prepared_table <- function(csv, spec, proof) {
  groups <- spec$sources[[1L]]$columns
  expected <- unlist(lapply(groups, `[[`, "select"), use.names = FALSE)
  classes <- unlist(lapply(groups, function(group) {
    vapply(group$select, function(column) {
      if (group$role == "ignore") {
        "NULL"
      } else if (group$role == "features" ||
                 (group$role == "targets" && identical(proof$target_types[[column]], "numeric"))) {
        "numeric"
      } else {
        "character"
      }
    }, character(1))
  }), use.names = FALSE)
  header <- names(utils::read.csv(csv, nrows = 0L, check.names = FALSE, encoding = "UTF-8"))
  positions <- match(header, expected)
  if (length(header) != length(expected) || anyDuplicated(header) ||
      anyDuplicated(expected) || anyNA(positions)) {
    stop("Prepared table disagrees with its IO column declarations", call. = FALSE)
  }
  classes <- classes[positions]
  data <- utils::read.csv(csv, colClasses = classes, check.names = FALSE,
                          row.names = NULL, na.strings = "", fill = FALSE,
                          encoding = "UTF-8", stringsAsFactors = FALSE)
  if (!identical(names(data), header[classes != "NULL"]) || nrow(data) != proof$n_observations ||
      !all(c("sample_id", "observation_id") %in% names(data)) ||
      anyNA(data$sample_id) || anyNA(data$observation_id) || anyDuplicated(data$observation_id)) {
    stop("Prepared table disagrees with its IO specification or observation identities", call. = FALSE)
  }
  data
}

table_options <- function(path, cache_dir, timeout_secs, max_total_bytes, ...) {
  options <- list(
    ...,
    path = if (!is.null(path)) path.expand(table_string(path, "path")),
    retrieval = list(
      cache_dir = if (!is.null(cache_dir)) path.expand(table_string(cache_dir, "cache_dir")),
      timeout_secs = table_limit(timeout_secs, "timeout_secs"),
      max_total_bytes = table_limit(max_total_bytes, "max_total_bytes")
    )
  )
  jsonlite::toJSON(options, auto_unbox = TRUE, digits = NA, null = "null")
}

#' @rdname n4ds_get
#' @export
n4ds_originals <- function(dataset_id, path = NULL, cache_dir = NULL,
                           timeout_secs = NULL, max_total_bytes = NULL) {
  id <- table_string(dataset_id, "dataset_id")
  opts <- table_options(path, cache_dir, timeout_secs, max_total_bytes)
  result <- .Call("r_n4ds_originals", id, opts, PACKAGE = "nirs4alldatasets")
  jsonlite::fromJSON(result, simplifyVector = FALSE)
}
