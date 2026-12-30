% SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
function catalog = n4ds_table_catalog(query, supported_only)
  % N4DS_TABLE_CATALOG List public sources from the embedded Rust catalog offline.
  %   CATALOG = N4DS_TABLE_CATALOG(QUERY, SUPPORTED_ONLY) searches the dataset
  %   ID, name and description for a literal substring, ignoring case. By default
  %   all datasets are shown, including reasons for unsupported preparations.
  if nargin < 1, query = ''; end
  if nargin < 2, supported_only = false; end
  query = lower(n4ds_text(query, 'query'));
  if ~islogical(supported_only) || ~isscalar(supported_only)
    error('n4ds:arg', 'supported_only must be a scalar logical');
  end
  catalog = jsondecode(n4ds('table_catalog'));
  if isempty(query) && ~supported_only, return; end
  keep = false(size(catalog.datasets));
  for i = 1:numel(catalog.datasets)
    entry = catalog.datasets(i);
    if supported_only && ~any(strcmp({entry.sources.status}, 'supported'))
      continue;
    end
    text = lower([entry.id ' ' entry.name ' ' entry.description]);
    keep(i) = isempty(query) || ~isempty(strfind(text, query)); %#ok<STREMP>
  end
  catalog.datasets = catalog.datasets(keep);
end
