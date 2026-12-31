% SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
function [csv_path, result] = n4ds_export_csv(dataset_id, varargin)
  % N4DS_EXPORT_CSV Export a selected table with its IO spec, provenance and lock.
  %   [CSV_PATH, RESULT] = N4DS_EXPORT_CSV(ID, OPTIONS) takes the same
  %   arguments as n4ds_get. Keep the four output files together.
  result = n4ds_get(dataset_id, varargin{:});
  csv_path = result.csv;
end
