% SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
function choices = n4ds_info(dataset_id)
  % N4DS_INFO Show installed choices and defaults. Unavailable fields are omitted.
  choices = jsondecode(n4ds('info', n4ds_text(dataset_id, 'dataset_id')));
end
