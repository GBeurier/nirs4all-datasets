// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
export function correlationCount(source) {
    const spectral = source?.spectral;
    if (!Array.isArray(spectral?.xy)) return null;
    if (!spectral.xy.length && spectral.xy_status === "historical_profiles_excluded") return null;
    return spectral.xy.length;
}

export async function loadComparisonDetails(ids, details, read, update) {
    const pending = ids.filter((id) => !details[id] || details[id].error);
    await Promise.all(
        pending.map(async (id) => {
            let result;
            try {
                result = await read(id);
            } catch {
                result = { error: true };
            }
            update(id, result);
        }),
    );
}
