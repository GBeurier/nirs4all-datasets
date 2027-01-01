/* SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
 * MATLAB/Octave MEX glue for the nirs4all-datasets C ABI.
 *
 *   n4ds('resolve',       index_json, dataset_id)   -> char  (download contract)
 *   n4ds('fetch',         resolved_json[, opts_json]) -> char (fetch status)
 *   n4ds('retrieve_raw',  request_json[, opts_json]) -> char (raw retrieval status)
 *   n4ds('prepare_raw',   request_json[, opts_json]) -> char (raw preparation status)
 *   n4ds('info', dataset_id)                      -> char (installed choices)
 *   n4ds('table_catalog')                           -> char (public origin metadata)
 *   n4ds('get_table',     dataset_id, opts_json)    -> char (selected CSV, IO spec, provenance and lock)
 *   n4ds('verify_cached', resolved_json, dir)        -> char (verify report)
 *   n4ds('abi_version')                              -> char
 *
 * Mirrors the verified R glue (bindings/r/nirs4alldatasets/src/n4ds.c) against the
 * same frozen header: a per-call context carries the error buffer; a non-OK status
 * becomes a MATLAB/Octave error; owned result strings are copied out and freed with
 * n4ds_string_free. Build with bindings/matlab/build.m (needs the prebuilt
 * libnirs4all_datasets_capi). */
#include "mex.h"
#include "nirs4all_datasets.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static char *opt_arg(int nrhs, const mxArray *prhs[], int idx) {
    if (idx >= nrhs || mxIsEmpty(prhs[idx]) || !mxIsChar(prhs[idx]))
        return NULL;
    return mxArrayToString(prhs[idx]);
}

static void raise_ctx(struct n4ds_context_t *ctx) {
    const char *msg = n4ds_context_last_error(ctx);
    char buf[1024];
    snprintf(buf, sizeof(buf), "%s", msg ? msg : "unknown error");
    n4ds_context_destroy(ctx);
    mexErrMsgIdAndTxt("n4ds:error", "%s", buf);
}

static mxArray *owned_to_mx(char *owned) {
    mxArray *out = mxCreateString(owned ? owned : "");
    n4ds_string_free(owned);
    return out;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    if (nlhs > 1)
        mexErrMsgIdAndTxt("n4ds:nargout", "at most one output argument is returned");
    if (nrhs < 1 || !mxIsChar(prhs[0]))
        mexErrMsgIdAndTxt("n4ds:arg", "first argument must be a command string");
    enum n4ds_status_t abi =
        n4ds_check_abi_compatibility(N4DS_ABI_VERSION_MAJOR, N4DS_ABI_VERSION_MINOR);
    if (abi != N4DS_OK)
        mexErrMsgIdAndTxt("n4ds:abi", "incompatible library ABI for header %u.%u (status %d)",
                          (unsigned)N4DS_ABI_VERSION_MAJOR, (unsigned)N4DS_ABI_VERSION_MINOR, (int)abi);
    char *cmd = mxArrayToString(prhs[0]);

    struct n4ds_context_t *ctx = NULL;
    if (n4ds_context_create(&ctx) != N4DS_OK)
        mexErrMsgIdAndTxt("n4ds:ctx", "failed to create context");

    if (strcmp(cmd, "abi_version") == 0) {
        mxFree(cmd);
        n4ds_context_destroy(ctx);
        plhs[0] = owned_to_mx(n4ds_abi_version());
        return;
    }

    char *a1 = opt_arg(nrhs, prhs, 1);
    char *a2 = opt_arg(nrhs, prhs, 2);
    char *out = NULL;
    enum n4ds_status_t st;
    if (strcmp(cmd, "table_catalog") == 0) {
        if (nrhs != 1) {
            n4ds_context_destroy(ctx);
            mexErrMsgIdAndTxt("n4ds:arg", "table_catalog takes no arguments");
        }
        st = n4ds_table_catalog(ctx, "", "", &out);
    } else if (strcmp(cmd, "info") == 0) {
        if (nrhs != 2 || a1 == NULL) {
            n4ds_context_destroy(ctx);
            mexErrMsgIdAndTxt("n4ds:arg", "info requires a dataset ID");
        }
        st = n4ds_table_catalog(ctx, a1, "", &out);
    } else if (strcmp(cmd, "get_table") == 0 || strcmp(cmd, "originals") == 0) {
        if (nrhs != 3 || a1 == NULL || a2 == NULL) {
            n4ds_context_destroy(ctx);
            mexErrMsgIdAndTxt("n4ds:arg", "Expected (dataset_id, opts_json)");
        }
        st = (strcmp(cmd, "originals") == 0 ? n4ds_originals : n4ds_get_table)(ctx, a1, a2, &out);
    } else if (strcmp(cmd, "resolve") == 0) {
        if (a1 == NULL || a2 == NULL) {
            n4ds_context_destroy(ctx);
            mexErrMsgIdAndTxt("n4ds:arg", "resolve requires (index_json, dataset_id)");
        }
        st = n4ds_resolve(ctx, a1, a2, &out);
    } else if (strcmp(cmd, "fetch") == 0) {
        if (a1 == NULL) {
            n4ds_context_destroy(ctx);
            mexErrMsgIdAndTxt("n4ds:arg", "fetch requires resolved_json");
        }
        st = n4ds_fetch(ctx, a1, a2 ? a2 : "", &out);
    } else if (strcmp(cmd, "retrieve_raw") == 0) {
        if (a1 == NULL) {
            n4ds_context_destroy(ctx);
            mexErrMsgIdAndTxt("n4ds:arg", "retrieve_raw requires request_json");
        }
        st = n4ds_retrieve_raw(ctx, a1, a2 ? a2 : "", &out);
    } else if (strcmp(cmd, "prepare_raw") == 0) {
        if (a1 == NULL) {
            n4ds_context_destroy(ctx);
            mexErrMsgIdAndTxt("n4ds:arg", "prepare_raw requires request_json");
        }
        st = n4ds_prepare_raw(ctx, a1, a2 ? a2 : "", &out);
    } else if (strcmp(cmd, "verify_cached") == 0) {
        if (a1 == NULL || a2 == NULL) {
            n4ds_context_destroy(ctx);
            mexErrMsgIdAndTxt("n4ds:arg", "verify_cached requires (resolved_json, dir)");
        }
        st = n4ds_verify_cached(ctx, a1, a2, &out);
    } else {
        n4ds_context_destroy(ctx);
        mexErrMsgIdAndTxt("n4ds:cmd", "unknown command '%s'", cmd);
        return;
    }
    mxFree(cmd);
    if (a1) mxFree(a1);
    if (a2) mxFree(a2);
    if (st != N4DS_OK)
        raise_ctx(ctx);
    n4ds_context_destroy(ctx);
    plhs[0] = owned_to_mx(out);
}
