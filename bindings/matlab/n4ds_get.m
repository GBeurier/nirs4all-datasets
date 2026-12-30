% SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
function result = n4ds_get(dataset_id, source_id, output_dir, path, retrieval)
  % N4DS_GET Prepare a supported public single table with the native Rust owner.
  %   RESULT = N4DS_GET(ID, SOURCE, OUTPUT_DIR) downloads the original.
  %   RESULT = N4DS_GET(ID, SOURCE, OUTPUT_DIR, PATH) reads a local original.
  %   SOURCE defaults to 'X' when empty. OUTPUT_DIR must be new.
  %   PATH may name the original file or its parent directory. Omit it or
  %   supply '' to retrieve from the origin. A fifth struct configures retrieval.
  %   RESULT has dataset_id, csv, io_spec and provenance fields.
  if nargin < 3
    error('n4ds:arg', 'n4ds_get requires dataset_id, source_id and output_dir');
  end
  dataset_id = n4ds_text(dataset_id, 'dataset_id');
  if isequal(source_id, []), source_id = ''; end
  source_id = n4ds_text(source_id, 'source_id');
  if isempty(source_id), source_id = 'X'; end
  output_dir = n4ds_text(output_dir, 'output_dir');
  if isempty(dataset_id) || isempty(output_dir)
    error('n4ds:arg', 'dataset_id and output_dir must be nonempty');
  end
  options = struct('source_id', source_id, 'output_dir', output_dir);
  if nargin >= 4
    path = n4ds_text(path, 'path');
    if ~isempty(path), options.path = path; end
  end
  if nargin >= 5
    allowed = {'cache_dir', 'timeout_secs', 'max_total_bytes'};
    if ~isstruct(retrieval) || ~isscalar(retrieval) || ~all(ismember(fieldnames(retrieval), allowed))
      error('n4ds:arg', 'retrieval must be a scalar struct with cache_dir, timeout_secs or max_total_bytes');
    end
    options.retrieval = retrieval;
  end
  result = jsondecode(n4ds('get_table', dataset_id, jsonencode(options)));
end
