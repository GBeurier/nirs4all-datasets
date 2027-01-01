// SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
import assert from "node:assert/strict";
import test from "node:test";
import { correlationCount, loadComparisonDetails } from "./compare.mjs";

test("comparison retries failed details and reuses successful requests", async () => {
    const details = {};
    const calls = [];
    const read = async (id) => {
        calls.push(id);
        if (calls.length === 1) throw new Error("offline");
        return { source: { spectral: { xy: id === "A" ? [{ target: "x" }] : [] } } };
    };
    const load = () => loadComparisonDetails(["A", "B"], details, read, (id, value) => (details[id] = value));
    assert.equal(correlationCount(details.A?.source), null);
    await load();
    assert.equal(details.A.error, true);
    assert.equal(correlationCount(details.A.source), null);
    assert.equal(correlationCount(details.B.source), 0);
    await load();
    assert.deepEqual(calls, ["A", "B", "A"]);
    assert.equal(correlationCount(details.A.source), 1);
});

test("excluded and unreported profiles are unavailable", () => {
    assert.equal(correlationCount({ spectral: {} }), null);
    assert.equal(correlationCount({ spectral: { xy: [], xy_status: "historical_profiles_excluded" } }), null);
});
