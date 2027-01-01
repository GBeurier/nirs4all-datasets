% SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
function smoke_table()
  % Check the Rust public table profile through MEX with a synthetic local file.
  id = 'canopy_treatment_2009_2016_to_cedar_ecosis';
  butter = n4ds_info('padua_butter_nir');
  pear = n4ds_info('rocha_ceot_2019');
  assert(~isfield(butter, 'partitions') && ~isfield(butter.default, 'partition'));
  assert(strcmp(pear.partitions(1).id, 'original'));
  catalog = n4ds_table_catalog(upper(id), true);
  assert(strcmp(catalog.schema, 'nirs4all.datasets.public-origin-catalog.v1'));
  assert(numel(catalog.datasets) == 1 && strcmp(catalog.datasets.id, id));
  source = catalog.datasets.sources;
  assert(strcmp(source.status, 'supported') && strcmp(source.id, 'X'));
  assert(strcmp(source.resources.name, 'e244_multispec_raw_data.csv'));

  unsupported = 'chembl_ir_raman_multiblock';
  listing = n4ds_table_catalog(unsupported);
  match = listing.datasets.sources(1);
  assert(strcmp(match.status, 'unsupported') && ~isempty(match.reason));
  supported = n4ds_table_catalog(unsupported, true);
  assert(isempty(supported.datasets));

  root = tempname();
  assert(mkdir(root));
  cleanup = onCleanup(@() rmdir(root, 's')); %#ok<NASGU>
  original = fullfile(root, source.resources.name);
  handle = fopen(original, 'wt');
  assert(handle ~= -1);
  fprintf(handle, '%s\n', ...
    'Experiment,Treatment, 485 (nm) wavelength ,560 (nm) wavelength ,660 (nm) wavelength,830 (nm) wavelength,1650 (nm) wavelength ,PLOT,Note', ...
    'e244,Control,-0.0,0.2,,0.4,0.5,1,first', ...
    'e244,Insecticide,0.6,0.7,0.8,0.9,1.0,2,second');
  fclose(handle);
  raw = n4ds_originals(id, root);
  assert(raw.ok && ~raw.verified && strcmp(raw.resources.path, original));

  dest = fullfile(root, 'export one');
  [csv_path, result] = n4ds_export_csv(id, '', dest, original);
  assert(strcmp(result.csv, csv_path) && strcmp(result.dataset_id, id));
  assert(exist(result.lock, 'file') == 2 && strcmp(result.selection.source, 'X'));
  assert(strcmp(result.selection.view, 'measurements') && ~isfield(result.selection, 'partition'));
  spec = jsondecode(fileread(result.io_spec));
  assert(strcmp(fullfile(dest, spec.sources.input), csv_path));
  assert(strcmp(spec.sources.id, 'X'));
  assert(strcmp(spec.sample_index.key, 'sample_id'));
  assert(strcmp(spec.sample_index.observation_id, 'observation_id'));
  assert(strcmp(spec.params.header_unit, 'nm'));
  csv = fileread(csv_path);
  header = '485,560,660,830,1650,Treatment,observation_id,sample_id';
  assert(strncmp(csv, header, length(header)));
  assert(~isempty(strfind(csv, '0.2,,0.4')), 'missing cell was lost'); %#ok<STREMP>
  assert(~isempty(strfind(csv, [id '_000002'])), 'missing observation identity'); %#ok<STREMP>
  provenance = jsondecode(fileread(result.provenance));
  assert(strcmp(provenance.acquisition, 'local') && provenance.n_observations == 2);
  assert(strcmp(provenance.downloads.integrity, 'observed-unpinned'));
  assert(length(provenance.downloads.sha256) == 64 && ~provenance.canonical_identity_claimed);

  options = struct('output_dir', fullfile(root, 'second'), 'path', root, ...
    'source_id', '#1', 'version', '#1', 'view', '#1', ...
    'retrieval', struct('timeout_secs', 30));
  second = n4ds_get(id, options);
  assert(strcmp(fileread(second.csv), csv) && isequal(second.selection, result.selection));
  replay = n4ds_get(id, struct('output_dir', fullfile(root, 'replay'), ...
    'path', original, 'locked', result.lock));
  assert(strcmp(fileread(replay.lock), fileread(result.lock)) && strcmp(fileread(replay.csv), csv));

  signals = n4ds_get(id, struct('output_dir', fullfile(root, 'signals'), ...
    'path', original, 'view', 'signals'));
  signal_spec = jsondecode(fileread(signals.io_spec));
  groups = signal_spec.sources.columns;
  assert(strcmp(signals.selection.view, 'signals') && ~any(strcmp({groups.role}, 'targets')));
  ignored = groups(strcmp({groups.role}, 'ignore'));
  assert(any(arrayfun(@(g) any(strcmp(g.select, 'Treatment')), ignored)));
  assert(any(arrayfun(@(g) any(strcmp(g.select, 'raw_Treatment')), ignored)));
  expect_rejection(@() n4ds_get(id, 'X', dest, original));
  assert(strcmp(fileread(csv_path), csv), 'existing export must remain intact');
  bad = fullfile(root, 'bad');
  expect_rejection(@() n4ds_get(id, 'unknown', bad, original));
  expect_rejection(@() n4ds_get(id, struct('output_dir', bad, 'path', original, ...
    'source_id', '#1', 'locked', result.lock)));
  expect_rejection(@() n4ds_get(id, 'X', bad, csv_path));
  expect_rejection(@() n4ds_get(unsupported, 'X1', bad, root));
  assert(~exist(bad, 'dir'), 'failed export left a directory');
end

function expect_rejection(action)
  try
    action();
  catch err
    assert(strcmp(err.identifier, 'n4ds:error'), err.message);
    return;
  end
  error('n4ds:smoke', 'native operation unexpectedly succeeded');
end
