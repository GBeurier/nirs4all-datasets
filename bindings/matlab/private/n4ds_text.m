% SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
function out = n4ds_text(value, name)
  % Normalize one text argument before calling the char-based MEX API.
  if isa(value, 'string') && isscalar(value)
    value = char(value);
  end
  if ~ischar(value) || (~isempty(value) && ~isrow(value)) || any(value(:) == 0)
    error('n4ds:arg', '%s must be a character vector or a scalar string', name);
  end
  out = value;
end
