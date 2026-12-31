% SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
function result = n4ds_get(dataset_id, varargin)
  % N4DS_GET Prepare a catalog selection with the native Rust owner.
  %   RESULT = N4DS_GET(ID, OPTIONS) requires OPTIONS.output_dir, a new
  %   directory. Use source_id, version, view and partition to select by name,
  %   ID or number such as '#1'. An omitted source selects the first source.
  %   Use locked for a dataset.lock.json path in place of selectors.
  %   PATH may name an original file or its parent directory. Omit it to
  %   retrieve from the origin. RETRIEVAL configures the native cache and limits.
  %   N4DS_GET(ID, SOURCE, OUTPUT_DIR, PATH, RETRIEVAL) also works.
  %   RESULT has dataset_id, csv, io_spec, provenance, lock and selection fields.
  if nargin == 2 && isstruct(varargin{1})
    options = varargin{1};
  elseif nargin >= 3 && nargin <= 5
    options = struct('source_id', varargin{1}, 'output_dir', varargin{2});
    if nargin >= 4, options.path = varargin{3}; end
    if nargin >= 5, options.retrieval = varargin{4}; end
  else
    error('n4ds:arg', 'n4ds_get requires dataset_id and an options struct or source and output directory');
  end
  dataset_id = n4ds_text(dataset_id, 'dataset_id');
  optional = {'source_id', 'version', 'view', 'partition', 'locked', 'path'};
  if ~isscalar(options) || ~all(ismember(fieldnames(options), [optional, {'output_dir', 'retrieval'}])) ...
      || ~isfield(options, 'output_dir')
    error('n4ds:arg', 'options must be a scalar struct with output_dir and supported option fields');
  end
  options.output_dir = n4ds_text(options.output_dir, 'output_dir');
  if isempty(dataset_id) || isempty(options.output_dir)
    error('n4ds:arg', 'dataset_id and output_dir must be nonempty');
  end
  for index = 1:numel(optional)
    name = optional{index};
    if isfield(options, name)
      value = options.(name);
      if isequal(value, []), value = ''; end
      value = n4ds_text(value, name);
      if isempty(value)
        options = rmfield(options, name);
      else
        options.(name) = value;
      end
    end
  end
  if isfield(options, 'retrieval')
    retrieval = options.retrieval;
    allowed = {'cache_dir', 'timeout_secs', 'max_total_bytes'};
    if ~isstruct(retrieval) || ~isscalar(retrieval) || ~all(ismember(fieldnames(retrieval), allowed))
      error('n4ds:arg', 'retrieval must be a scalar struct with cache_dir, timeout_secs or max_total_bytes');
    end
  end
  result = jsondecode(n4ds('get_table', dataset_id, jsonencode(options)));
end
