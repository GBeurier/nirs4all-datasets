# SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
# Offline smoke test for the R binding. Run after installing
# the package (see bindings/r/build_and_test.sh).
library(nirs4alldatasets)

butter <- n4ds_info("padua_butter_nir")
pear <- n4ds_info("rocha_ceot_2019")
stopifnot(!"partitions" %in% names(butter), !"partition" %in% names(butter$default),
          pear$partitions[[1]]$id == "original")

index <- paste0(
  '{"schema":"1.0","n_datasets":1,"datasets":{"demo":{',
  '"tier":"public",',
  '"dataverse":{"instance":"https://dv.example","doi":"10.70112/ABC","dataset_version":"1.0"},',
  '"files":[{"name":"X.parquet","relpath":"canonical/sources/X.parquet","directory_label":"canonical/sources","sha256":"aa","size":9,"file_id":42}],',
  '"origins":[{"kind":"zenodo","mode":"canonical","locator":"10.5281/zenodo.5","access":"open"}],',
  '"retrieval":{"schema_version":"1.0","status":"raw_reproducible","routes":[{"id":"raw","method":"raw_retrieve","provider":"url","locator":"https://example.test/raw.csv","resources":[{"id":"raw","selector":{"kind":"direct_url","value":"https://example.test/raw.csv"}}]}]},',
  '"descriptor":{"id":"demo","sources":[{"source_id":"X","modality":"NIR"}],"variables":[{"name":"target","role":"target","type":"numeric"}],"ids":{"sample_id":"sample_id"},"retrieval":{"schema_version":"1.0","status":"raw_reproducible","routes":[]}}}}}'
)

# resolve -> a contract that mentions the tier + file id; trailing newline-free JSON.
contract <- n4ds_resolve(index, "demo")
stopifnot(is.character(contract), grepl('"tier"', contract, fixed = TRUE), grepl('"file_id":42', contract, fixed = TRUE))
stopifnot(grepl('"retrieval"', contract, fixed = TRUE), grepl('"raw_reproducible"', contract, fixed = TRUE))
stopifnot(grepl('"descriptor"', contract, fixed = TRUE), grepl('"source_id":"X"', contract, fixed = TRUE), grepl('"role":"target"', contract, fixed = TRUE))

# an unknown id is an error.
err <- tryCatch({ n4ds_resolve(index, "nope"); FALSE }, error = function(e) TRUE)
stopifnot(err)

# verify_cached on an empty dir reports the file missing.
report <- n4ds_verify_cached(contract, tempdir())
stopifnot(grepl('"missing"', report, fixed = TRUE))

# retrieve_raw rejects non-automatic routes without network.
manual_request <- '{"dataset_id":"demo","route":{"id":"manual","method":"manual","provider":"manual","access":"manual","locator":"https://example.org"}}'
err <- tryCatch({ n4ds_retrieve_raw(manual_request, paste0('{"cache_dir":"', tempdir(), '"}')); FALSE }, error = function(e) TRUE)
stopifnot(err)

# prepare_raw shares the same route validation and rejects manual routes.
err <- tryCatch({ n4ds_prepare_raw(manual_request, paste0('{"cache_dir":"', tempdir(), '"}')); FALSE }, error = function(e) TRUE)
stopifnot(err)

# ABI version looks like semver.
stopifnot(grepl("^[0-9]+\\.[0-9]+\\.[0-9]+", n4ds_abi_version()))

# A cache hit exercises the fetch and successful verification C ABI paths without
# requiring an ambient R IO package.
cache_dir <- normalizePath(tempfile("n4ds-r-cache-"), winslash = "/", mustWork = FALSE)
dataset_dir <- file.path(cache_dir, "demo")
x_rel <- "canonical/sources/X.csv"
y_rel <- "canonical/variables.csv"
x_body <- "sample_id,w1,w2\ns1,1,2\ns2,3,4\n"
y_body <- "sample_id,target\ns1,10\ns2,20\n"
x_path <- file.path(dataset_dir, x_rel)
y_path <- file.path(dataset_dir, y_rel)
dir.create(dirname(x_path), recursive = TRUE, showWarnings = FALSE)
dir.create(dirname(y_path), recursive = TRUE, showWarnings = FALSE)
writeBin(charToRaw(x_body), x_path)
writeBin(charToRaw(y_body), y_path)

cache_index <- paste0(
  '{"schema":"1.0","n_datasets":1,"datasets":{"demo":{',
  '"tier":"public",',
  '"dataverse":{"instance":"https://dv.example","doi":null,"dataset_version":null},',
  '"files":[',
  '{"name":"X.csv","relpath":"', x_rel, '","directory_label":"canonical/sources","sha256":"8cb4ae7faf3d5b91287a9b24a6a8cc5f05e0056aaf81a682341f5b1962514b8d","size":', nchar(x_body, type = "bytes"), '},',
  '{"name":"variables.csv","relpath":"', y_rel, '","directory_label":"canonical","sha256":"29206e3a4c4aef9d106214dede0aed2a0f3485fd948ba02c353ff3d23e82a193","size":', nchar(y_body, type = "bytes"), '}],',
  '"origins":[],',
  '"retrieval":{"schema_version":"1.0","status":"canonical_verified","routes":[]},',
  '"descriptor":{"id":"demo","sources":[{"source_id":"X"}],"variables":[{"name":"target","role":"target"}]}}}}'
)
cache_contract <- n4ds_resolve(cache_index, "demo")
fetch_opts <- paste0('{"cache_dir":', encodeString(cache_dir, quote = '"'), '}')
fetch_status <- n4ds_fetch(cache_contract, fetch_opts)
stopifnot(grepl('"status":"cached"', gsub("[[:space:]]+", "", fetch_status), fixed = TRUE))
verify_status <- n4ds_verify_cached(cache_contract, dataset_dir)
stopifnot(grepl('"ok":true', gsub("[[:space:]]+", "", verify_status), fixed = TRUE))
unlink(cache_dir, recursive = TRUE)

# Synthetic public-table originals exercise the same portable recipes as WASM.
table_smoke <- function() {
  id <- "canopy_treatment_2009_2016_to_cedar_ecosis"
  catalog <- n4ds_catalog()
  entries <- catalog$datasets
  ids <- vapply(entries, `[[`, character(1), "id")
  source <- entries[[match(id, ids)]]$sources[[1L]]
  stopifnot(
    catalog$schema == "nirs4all.datasets.public-origin-catalog.v1",
    all(vapply(entries, `[[`, character(1), "tier") == "public"),
    source$id == "X", source$status == "supported",
    source$resources[[1L]]$name == "e244_multispec_raw_data.csv"
  )
  unsupported <- Filter(function(entry) {
    length(entry$sources) && entry$sources[[1L]]$status == "unsupported"
  }, entries)[[1L]]
  stopifnot(nzchar(unsupported$sources[[1L]]$reason))

  root <- tempfile("n4ds tables ")
  dir.create(root)
  on.exit(unlink(root, recursive = TRUE), add = TRUE)
  original <- file.path(root, source$resources[[1L]]$name)
  csv <- paste0(
    "Experiment,Treatment, 485 (nm) wavelength ,560 (nm) wavelength ,",
    "660 (nm) wavelength,830 (nm) wavelength,1650 (nm) wavelength ,PLOT,Note\n",
    "e244,Control,-0.0,0.2,,0.4,0.5,1,first\n",
    "e244,Insecticide,0.6,0.7,0.8,0.9,1.0,2,second\n"
  )
  writeBin(charToRaw(csv), original)
  raw <- n4ds_originals(id, path = root)
  stopifnot(raw$ok, !raw$verified, identical(
    normalizePath(raw$resources[[1L]]$path, winslash = "/", mustWork = TRUE),
    normalizePath(original, winslash = "/", mustWork = TRUE)
  ))
  out <- file.path(root, "prepared")
  ds <- n4ds_get(id, path = root, output_dir = out, timeout_secs = 30, max_total_bytes = 1024^3)
  x <- ds$data
  proof <- ds$proof
  download <- proof$downloads[[1L]]
  stopifnot(
    ds$dataset_id == id, nrow(x) == 2, is.data.frame(x),
    file.exists(ds$lock), ds$selection$source == "X",
    ds$selection$view == "measurements", is.null(ds$selection$partition),
    identical(names(x)[1:5], c("485", "560", "660", "830", "1650")),
    is.na(x[1L, "660"]), x[2L, "660"] == 0.8,
    identical(proof$target_types$Treatment, "categorical"),
    identical(x$Treatment, c("1", "3")), identical(x$raw_Treatment, c("Control", "Insecticide")),
    identical(x$observation_id, paste0(id, c("_000001", "_000002"))),
    identical(x$sample_id, x$observation_id), identical(x$PLOT, c("1", "2")),
    identical(ds$spec$sources[[1L]]$input, basename(ds$csv)),
    proof$acquisition == "local", !proof$canonical_identity_claimed,
    identical(proof$ids$sample_id_available, FALSE), proof$alignment_level == "observation",
    download$integrity == "observed-unpinned", is.null(download$expected_sha256),
    download$sha256 == "9b6c99e7462cd7c1df4c9ea0e860670cdbe806faddf46e10a46e58eb612a35d3",
    grepl("^[0-9a-f]{64}$", proof$csv_sha256)
  )
  # Direct file input and folder input produce the same prepared bytes.
  export <- n4ds_export_csv(id, file.path(root, "portable"), path = original,
                            source_id = "#1", version = "#1", view = "#1")
  stopifnot(
    file.exists(export$csv), file.exists(export$io_spec), file.exists(export$provenance),
    file.exists(export$lock), identical(export$selection, ds$selection),
    is.null(export[["data"]]), identical(readLines(export$csv), readLines(ds$csv)),
    identical(jsonlite::fromJSON(export$provenance, simplifyVector = FALSE), proof)
  )
  moved <- file.path(root, "relocated")
  stopifnot(file.rename(dirname(export$csv), moved))
  spec <- jsonlite::fromJSON(file.path(moved, "io.json"), simplifyVector = FALSE)
  stopifnot(identical(spec, ds$spec), file.exists(file.path(moved, spec$sources[[1L]]$input)))
  moved_lock <- file.path(moved, "dataset.lock.json")
  replay <- n4ds_get(id, path = original, output_dir = file.path(root, "replay"),
                     locked = moved_lock)
  stopifnot(identical(replay$selection, ds$selection), identical(replay$data, x),
            identical(readBin(replay$lock, "raw", file.size(replay$lock)),
                      readBin(moved_lock, "raw", file.size(moved_lock))))

  signals <- n4ds_get(id, path = root, output_dir = file.path(root, "signals"), view = "signals")
  columns <- signals$spec$sources[[1L]]$columns
  stopifnot(signals$selection$view == "signals", !("Treatment" %in% names(signals$data)),
            identical(signals$data$raw_Treatment, x$raw_Treatment),
            any(vapply(columns, function(group) {
              group$role == "ignore" && "Treatment" %in% group$select
            }, logical(1))))

  # A repeated numeric-looking sample key and categorical codes stay character.
  boreal <- "ecosis_canopy_spectra_of_boreal_tree_species_from_alberta_pott_reflectance_nirs"
  cols <- 350:1130
  writeLines(c(
    paste(c("ID", "Genus", "Species", "Individual", cols), collapse = ","),
    paste(c(101, 2, 4, 1, rep(0.1, length(cols))), collapse = ","),
    paste(c(101, 2, 4, 2, rep(0.2, length(cols))), collapse = ",")
  ), file.path(root, "RooftopDCReflectance.csv"))
  b <- n4ds_get(boreal, path = root, output_dir = file.path(root, "boreal"))$data
  stopifnot(identical(b$sample_id, c("101", "101")), !anyDuplicated(b$observation_id),
            identical(b$Genus, c("2", "2")), identical(b$Individual, c("1", "2")))

  rejected <- function(expr) inherits(try(expr, silent = TRUE), "try-error")
  failed <- file.path(root, "failed")
  stopifnot(
    rejected(n4ds_get(id, path = root, output_dir = out)),
    rejected(n4ds_get(NA_character_, path = root, output_dir = failed)),
    rejected(n4ds_get(c(id, id), path = root, output_dir = failed)),
    rejected(n4ds_get(id, path = NA_character_, output_dir = failed)),
    rejected(n4ds_get(id, source_id = "missing", path = root, output_dir = failed)),
    rejected(n4ds_get(id, source_id = "#1", path = root, output_dir = failed, locked = ds$lock)),
    rejected(n4ds_get(id, path = root, output_dir = failed, max_total_bytes = 0.5)),
    rejected(n4ds_get(id, path = ds$csv, output_dir = failed)),
    rejected(n4ds_get(unsupported$id, unsupported$sources[[1L]]$id, root, failed))
  )
  writeBin(charToRaw(sub("Control", "Unknown", csv)), original)
  stopifnot(rejected(n4ds_get(id, path = original, output_dir = failed)), !file.exists(failed))
}

table_smoke()
cat("R binding smoke OK\n")
