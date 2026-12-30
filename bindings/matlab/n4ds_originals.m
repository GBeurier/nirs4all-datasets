% SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
function result = n4ds_originals(dataset_id, path, retrieval)
  % N4DS_ORIGINALS Inspect named local originals or request them from the origin.
  % Check result.ok before using files and result.verified for pinned integrity.
  if nargin < 2, path = ''; end
  if nargin < 3, retrieval = struct(); end
  if ~isstruct(retrieval) || ~isscalar(retrieval)
    error('n4ds:arg', 'retrieval must be a scalar struct');
  end
  options = struct('retrieval', retrieval);
  path = n4ds_text(path, 'path');
  if ~isempty(path), options.path = path; end
  result = jsondecode(n4ds('originals', n4ds_text(dataset_id, 'dataset_id'), jsonencode(options)));
end
