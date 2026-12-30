% SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
function [csv_path, result] = n4ds_export_csv(dataset_id, source_id, output_dir, varargin)
  % N4DS_EXPORT_CSV Export a supported public table, portable IO spec and provenance.
  %   [CSV_PATH, RESULT] = N4DS_EXPORT_CSV(ID, SOURCE, OUTPUT_DIR, PATH)
  %   takes the same arguments as n4ds_get. Keep the three output files together.
  result = n4ds_get(dataset_id, source_id, output_dir, varargin{:});
  csv_path = result.csv;
end
