% SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
% Offline smoke test for the MATLAB/Octave binding.
% Assumes the `n4ds` mex is on the path (run from bindings/matlab after build.m).
template = ['{`schema`:`1.0`,`n_datasets`:1,`datasets`:{`demo`:{' ...
  '`tier`:`public`,' ...
  '`dataverse`:{`instance`:`https://dv.example`,`doi`:`10.70112/ABC`,`dataset_version`:`1.0`},' ...
  '`files`:[{`name`:`X.parquet`,`relpath`:`canonical/sources/X.parquet`,`directory_label`:`canonical/sources`,`sha256`:`d79d9fd44ad034758fbdc3b2fa305894e98f111aae32efeb2c70a3b97cd0a456`,`size`:10,`file_id`:42}],' ...
  '`origins`:[],' ...
  '`retrieval`:{`schema_version`:`1.0`,`status`:`raw_reproducible`,`routes`:[{`id`:`raw`,`method`:`raw_retrieve`,`provider`:`url`,`locator`:`https://example.test/raw.csv`,`resources`:[{`id`:`raw`,`selector`:{`kind`:`direct_url`,`value`:`https://example.test/raw.csv`}}]}]},' ...
  '`descriptor`:{`id`:`demo`,`retrieval`:{`schema_version`:`1.0`,`status`:`raw_reproducible`,`routes`:[]}}}}}'];
index = strrep(template, '`', '"');

% resolve -> a contract that mentions the tier + file id.
contract = nirs4all_datasets.resolve(index, 'demo');
assert(~isempty(strfind(contract, '"tier"')), 'contract missing tier');          %#ok<STREMP>
assert(~isempty(strfind(contract, '"file_id":42')), 'contract missing file_id'); %#ok<STREMP>
assert(~isempty(strfind(contract, '"retrieval"')), 'contract missing retrieval'); %#ok<STREMP>

% Octave asks before recursive removal by default, which blocks the cleanups below
% and in smoke_table. Disable the prompt for this smoke and restore it afterwards.
if exist('OCTAVE_VERSION', 'builtin')
  confirm_removal = confirm_recursive_rmdir(false);
  restore_confirm = onCleanup(@() confirm_recursive_rmdir(confirm_removal));
end

% Verify an existing cache directory using the documented wrappers.
cached = tempname();
sources = fullfile(cached, 'canonical', 'sources');
assert(mkdir(sources));
cache_cleanup = onCleanup(@() rmdir(cached, 's'));
report = jsondecode(nirs4all_datasets.verify_cached(contract, cached));
assert(~report.ok && strcmp(report.files(1).status, 'missing'));
file = fopen(fullfile(sources, 'X.parquet'), 'wb');
assert(file >= 0);
assert(fwrite(file, 'good-bytes', 'char') == 10);
assert(fclose(file) == 0);
report = jsondecode(nirs4all_datasets.verify_cached(contract, cached));
assert(report.ok && strcmp(report.files(1).status, 'ok'));
clear cache_cleanup;

% an unknown id is rejected.
rejected = false;
try
  n4ds('resolve', index, 'nope');
catch
  rejected = true;
end
assert(rejected, 'unknown id was not rejected');

% retrieve_raw rejects non-automatic routes without network.
manual_request = strrep('{`dataset_id`:`demo`,`route`:{`id`:`manual`,`method`:`manual`,`provider`:`manual`,`access`:`manual`,`locator`:`https://example.org`}}', '`', '"');
rejected = false;
try
  n4ds('retrieve_raw', manual_request, ['{"cache_dir":"' tempdir() '"}']);
catch
  rejected = true;
end
assert(rejected, 'manual route was not rejected');

% prepare_raw shares the same route validation and rejects manual routes.
rejected = false;
try
  n4ds('prepare_raw', manual_request, ['{"cache_dir":"' tempdir() '"}']);
catch
  rejected = true;
end
assert(rejected, 'manual route was not rejected by prepare_raw');

assert(~isempty(n4ds('abi_version')), 'empty abi_version');
smoke_table();
clear restore_confirm;

disp('matlab/octave binding smoke OK');
