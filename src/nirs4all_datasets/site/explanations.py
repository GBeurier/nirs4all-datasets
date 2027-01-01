"""English reading aids shared by the catalog, metric tables and guide."""

PANEL_HELP = {
    "Sampling": "How many observations and spectral channels were exported, and how the wavelength axis is spaced.",
    "Signal & quality": "Signal level and roughness summaries. These depend on the signal representation and are not instrument acceptance tests.",
    "Integrity & artefacts": "Missing values, narrow spikes and abrupt jumps to investigate in the original spectra.",
    "Shape & reference": "Variation relative to this dataset's mean spectrum; the mean is not an independently measured calibration reference.",
    "Outliers & repeatability": "Unusual spectra and within-ID dispersion. Repeated IDs do not by themselves establish technical repetitions.",
    "Dimensionality (PCA)": "Principal component analysis (PCA) compresses correlated wavelengths into components. This describes spectral variation, without using prediction targets.",
    "Dataset property explorer": "Start with the profile axes to locate unusual variation, then inspect the measured values and evidence below. Scores are descriptive heuristics.",
    "Spectral sources": "Each block is a separate instrument or spectral source. Read its signal summary before using PCA to explore variation between observations.",
    "Metric interpretation reference": "Definitions, formulas and possible explanations for the reported values. A possible cause requires verification against acquisition records.",
    "Variables": "Declared prediction targets and recorded metadata, with distributions and missing-value counts. Identifiers are not automatically prediction targets.",
    "Curated scientific variables": "Scientific roles derived from the source contract. M denotes experimental metadata; Y denotes informative response variables.",
    "Alignment": "How observations join to physical sample IDs. Multiple exported rows are not necessarily independent samples or technical repetitions.",
    "Splits": "Partitions supplied by the original dataset. They are documented here and are not applied automatically when loading.",
    "Provenance &amp; citation": "Where the original data and publications come from. Follow these links to obtain the source and cite its authors.",
    "Governance &amp; integrity": "Source license, redistribution conditions, content version and identity hashes. Redistribution tier and original-source availability are separate.",
    "Load this dataset": "Use the appropriate route below: an assembled dataset, original raw resources, or the documented access procedure.",
    "Profile axes": "Dimensionless scores from 0 to 1 summarize each property; larger values indicate stronger signals. Unavailable axes are not zero.",
    "Metric catalog": "Look up each measured quantity, its calculation and the heuristic alert mapping before interpreting a high or low value.",
    "Technology-specific extensions": "Find measurement-specific checks and acquisition context that can help interpret a source's spectral patterns.",
    "Bug-hunting / supervised audits": "Review suggested follow-up methods for suspected data issues and whether their results are available in this explorer.",
    "Constant metadata": "Fields with one recorded value provide context for every observation; they have no distribution to compare.",
    "Identity card pending": "Review the catalog metadata below while computed source and variable statistics are unavailable.",
}

METRIC_HELP = {
    "Wavelengths": "Number of spectral channels. A channel can represent wavelength, wavenumber or another feature axis.",
    "Axis range": "Lowest and highest recorded spectral-axis coordinates, in the stated unit.",
    "Mean spacing": "Average difference between adjacent spectral-axis coordinates; compare only within the same unit.",
    "Grid": "Uniform means adjacent axis spacings are approximately equal. An irregular grid may need care when applying derivatives.",
    "Observations": "Exported spectral rows in this source, including repeated measurements when present.",
    "Value range": "Minimum and maximum recorded spectral values, in the original signal representation.",
    "Mean range": "Minimum and maximum of the mean spectrum across spectral channels.",
    "Mean level": "Average signal over observations and channels. The historical key mean_reflectance may also store other signal representations.",
    "Area": "Trapezoidal integral of the mean spectrum over the sorted recorded axis; its unit is signal multiplied by axis unit.",
    "PTP": "Peak-to-peak: maximum minus minimum of the mean spectrum. Low values indicate little variation along the mean spectrum.",
    "Noise RMS": "Historical roughness sigma proxy from robust second differences. Narrow genuine bands can also raise it; this is not repeat-measured instrument noise.",
    "Roughness S/N proxy": "Average absolute signal divided by the roughness proxy. Higher means smoother signal relative to its amplitude, not certified instrument SNR.",
    "Roughness S/N proxy dB": "20 log10 of the roughness signal-to-noise proxy. Units are decibels; compare only compatible signal representations.",
    "Dynamic range": "Maximum minus minimum of the mean spectrum. Its magnitude depends on the signal representation.",
    "Smoothness": "Mean per-spectrum RMS of second differences, in signal units. Smaller values indicate smoother spectra under this protocol.",
    "Saturated": "Fraction at the observed global maximum; a heuristic indicator, not a comparison with known detector limits.",
    "X-outliers": "Spectra beyond the 97.5% chi-square cutoff of a robust Mahalanobis distance (MCD) on at most 20 principal components. "
    "This is not a count of confirmed outliers. Regular Gaussian data would give about 2.5% on several thousand rows, but about 30% on 100 rows or fewer. "
    "Groups and skewed variation also raise it. Do not discard spectra from this count.",
    "NaN ratio": "Missing spectral cells divided by all spectral cells, displayed as a percentage.",
    "Inf count": "Number of positive or negative infinite spectral values; investigate invalid calculations or export.",
    "Zero ratio": "Exactly zero spectral cells divided by all cells. Zero can be a valid measurement and is not automatically missing.",
    "Spike count": "Local narrow peaks flagged by the second-difference heuristic; real sharp spectral bands may also be flagged.",
    "Spike rate": "Fraction of tested second-difference positions flagged as spikes, displayed as a percentage.",
    "Jump count": "Adjacent-channel changes flagged by the first-difference heuristic, potentially including detector joins.",
    "Jump rate": "Fraction of tested adjacent-channel differences flagged as jumps, displayed as a percentage.",
    "Clip fraction": "Fraction of finite cells near the observed global minimum or maximum; inspect detector limits before concluding saturation.",
    "Baseline slope": "Linear slope fitted to the mean spectrum over an axis normalized to 0–1. It describes total baseline change, not change per physical axis unit.",
    "Curvature RMS": "Median per-spectrum RMS of second differences, summarizing curvature and high-frequency variation.",
    "D1 RMS": "Median per-spectrum RMS of adjacent-channel first differences; reflects both real spectral structure and artefacts.",
    "RMS to mean": "Root mean square distance to this dataset's mean spectrum, in signal units.",
    "RMS p95": "95th percentile of distances to the mean spectrum: 95% of observations have a distance at or below this value.",
    "SAM to mean": "Spectral Angle Mapper: angle to the mean spectrum, in radians. Smaller angles indicate more similar shapes.",
    "SAM p95": "95th percentile of spectral angles to the dataset mean, in radians. It is less sensitive to overall amplitude than RMS.",
    "Affine offset p95": "95th percentile of absolute fitted offsets when matching each spectrum to the dataset mean.",
    "Affine gain p95 Δ": "95th percentile of the absolute gain deviation from 1 in the fit to the mean spectrum.",
    "Affine residual p95": "95th percentile of residual RMS after gain and offset correction to the mean spectrum.",
    "Xcorr lag p95": "95th percentile of the absolute cross-correlation shift relative to the mean spectrum, in spectral channels.",
    "PCA Q p95/median": "Q (squared prediction error) is variation left outside the retained PCA subspace. The displayed ratio compares its 95th percentile with its median.",
    "Hotelling T2 p95/median": "Hotelling T² measures distance within the retained PCA subspace, scaled by component variance. Ratio of the 95th percentile to the median.",
    "Mahalanobis H p95/median": "Distance from the PCA-score center after variance scaling. Ratio of the 95th percentile to the median; large values identify relatively extreme spectra.",
    "Repeat groups": "Number of IDs with several observations. Source documentation is needed to decide whether these are technical repeats, positions or time points.",
    "RMS intra-ID": "Within-ID root mean square deviation from the group's mean spectrum, in signal units.",
    "SAM intra-ID": "Within-ID spectral angle to the group's mean spectrum, in radians.",
    "CV intra-ID": "Within-ID coefficient of variation: standard deviation relative to absolute mean; unstable near zero signal.",
    "Effective rank": "Entropy-based summary of the variance distribution across components. Larger values indicate variation spread across more dimensions.",
    "PCs → 95% var": "Number of principal components needed to explain 95% of spectral variance, when reached by the computed projection.",
    "PCs → 99% var": "Number of principal components needed to explain 99% of spectral variance, when reached by the computed projection.",
    "Top-10 cum. var": "Fraction of spectral variance explained by up to the first ten computed principal components, displayed as a percentage.",
    "n / missing": "Recorded observation count and number of missing values for this variable.",
    "Mean ± SD": "Arithmetic mean and standard deviation in the variable's stated unit.",
    "Median": "50th percentile: half the non-missing values lie at or below it.",
    "Range": "Smallest and largest recorded non-missing values.",
    "CV": "Coefficient of variation: standard deviation divided by absolute mean; unstable when the mean is near zero.",
    "Skew / kurtosis": "Distribution asymmetry and excess kurtosis. A Gaussian distribution has skewness 0 and excess kurtosis 0.",
    "Normal?": "Descriptive normality-test result. A non-normal target is not automatically a defective variable.",
    "Classes": "Number of distinct recorded category values.",
    "Entropy (norm.)": "Normalized Shannon entropy, from 0 for one dominant class to 1 for equal class frequencies.",
    "Balance (entropy)": "Normalized Shannon entropy, from 0 for one dominant class to 1 for equal class frequencies.",
    "Top class": "Most frequent recorded category and its observation count.",
    "Imbalance ratio": "Largest class count divided by smallest class count; 1 indicates equal counts.",
    "Minority": "Fraction of observations in the least frequent class.",
}

# Reuse the card glossary, with explicit definitions for differently named rows.
# Keys follow the documented metric catalog, including its legacy proxy keys.
COMPUTED_METRIC_HELP = {
    "integrity.missing_cells": "Count of cells reported unavailable by the native owner under its null or validity mask. This count is distinct from the historical NaN ratio; consult the recorded population and denominator.",
    "integrity.nan_ratio": METRIC_HELP["NaN ratio"],
    "integrity.inf_count": METRIC_HELP["Inf count"],
    "integrity.zero_ratio": METRIC_HELP["Zero ratio"],
    "amplitude.mean_reflectance": METRIC_HELP["Mean level"],
    "amplitude.area_under_curve": METRIC_HELP["Area"],
    "amplitude.peak_to_peak": METRIC_HELP["PTP"],
    "amplitude.variance": "Variance of all finite spectral cells, in squared signal units. It combines variation across observations and channels; a small value can describe a flat signal.",
    "noise.noise_rms": METRIC_HELP["Noise RMS"],
    "noise.snr": METRIC_HELP["Roughness S/N proxy"],
    "noise.bandwise_snr_min": "Minimum channel-wise ratio of absolute mean signal to local second-difference roughness. A smaller ratio identifies a weak or rough spectral region; genuine narrow bands and near-zero signal can also lower it. This is not certified instrument SNR.",
    "artefacts.spike_count": METRIC_HELP["Spike count"],
    "artefacts.spike_rate": METRIC_HELP["Spike rate"],
    "artefacts.jump_count": METRIC_HELP["Jump count"],
    "artefacts.jump_rate": METRIC_HELP["Jump rate"],
    "artefacts.clip_fraction": METRIC_HELP["Clip fraction"],
    "shape.baseline_slope": METRIC_HELP["Baseline slope"],
    "shape.curvature_rms": METRIC_HELP["Curvature RMS"],
    "shape.d1_rms": METRIC_HELP["D1 RMS"],
    "outliers.pca_q_ratio": METRIC_HELP["PCA Q p95/median"],
    "outliers.hotelling_t2_ratio": METRIC_HELP["Hotelling T2 p95/median"],
    "outliers.mahalanobis_h_ratio": METRIC_HELP["Mahalanobis H p95/median"],
    "reference.rms_to_mean_spectrum_p95": METRIC_HELP["RMS p95"],
    "reference.sam_to_mean_spectrum_p95": METRIC_HELP["SAM p95"],
    "repeatability.rms_intra_id": METRIC_HELP["RMS intra-ID"] + " Repeated IDs require documentation before this spread can be called technical repeatability.",
    "repeatability.sam_intra_id": METRIC_HELP["SAM intra-ID"] + " Repeated IDs require documentation before this spread can be called technical repeatability.",
    "repeatability.cv_intra_id": METRIC_HELP["CV intra-ID"] + " Repeated IDs require documentation before this spread can be called technical repeatability.",
    "structure.pca_score_density": "Inverse median distance to nearby observations in retained PCA-score space. Larger raw values mean more closely spaced observations; scale depends on the PCA representation. The alert uses density variation, so raw density alone does not establish an anomaly.",
    "structure.local_outlier_factor_p95": "95th percentile of mean k-nearest-neighbor distance divided by the population median of that distance, in PCA-score space. Values above 1 indicate an upper tail with more isolated observations; valid rare spectra can also be isolated. This distance ratio is not the Local Outlier Factor algorithm.",
    "structure.isolation_forest_score_p95": "95th percentile of the negated Isolation Forest score in retained PCA-score space. Larger raw scores indicate easier isolation under that model; the scale is implementation-dependent. The displayed alert reuses structure complexity rather than directly mapping this raw score.",
}

PROFILE_HELP = {
    "integrity_risk": "Combines missing cells, zero columns and infinite values. Higher values call for checking data completeness.",
    "noise_risk": "Combines roughness and its signal-to-roughness proxy. Real narrow bands may also contribute.",
    "local_artefact_risk": "Combines spike, jump and clipping heuristics. Inspect flagged spectral regions before attributing a cause.",
    "shape_drift": "Summarizes baseline slope and excess edge variation relative to signal scale.",
    "outlier_pressure": "Combines relative PCA residual and score-distance tails. Valid rare spectra can produce a high value.",
    "reference_spread": "Dispersion around this dataset's mean spectrum, using distance, shape and shift summaries.",
    "repeatability_risk": "Dispersion among observations sharing an ID. Interpretation depends on the documented meaning of that ID.",
    "structure_complexity": "Variation in local density in PCA space. May reflect legitimate batches or subpopulations.",
}


# Shared documentation for the full guide and the metric-help dialog.
GUIDE_SECTIONS = {
    "access": (
        "Access and rights are separate",
        """
<p>Start with provenance and governance at the top of a card. Provenance links to the original resources and publications. Governance records the license, redistribution conditions and content identity.</p>
    <p><strong>Open source access</strong> means an open original-source route is recorded. <strong>Public · provider terms</strong> means a dataset is publicly listed. Its provider may require registration or a request and retains rights over copies. The listing grants no redistribution rights. <strong>Private</strong> datasets have no public download.</p>
    <p><strong>Raw reproducible</strong> identifies a retrieval route. <strong>Assembly incomplete</strong> means raw resources can be available while dataset-specific conversion is missing. The loading example uses <code>retrieve(id, prepare=False)</code> for these raw downloads and returns resource metadata. A complete original-source recipe uses <code>get(id)</code>. When a guestbook is required, supply your own answers.</p>
    <p><strong>Authorization required</strong> means the indicated route requires permission or credentials. If your project hosts this dataset, use its platform URL and project token. A Dataverse token works only once the canonical data have a configured hosted DOI. <strong>Manual access</strong> requires the original provider's documented steps. Availability labels describe recorded routes. The provider may have changed them since the last check.</p>
""",
    ),
    "pca": (
        "Why is PCA on a dataset card?",
        """
<p>Spectra have many correlated wavelengths. Principal component analysis (PCA) compresses their variation into a few orthogonal directions, called principal components (PCs). It is an exploratory summary of X, calculated without using the target Y.</p>
    <p><strong>The score plot</strong> places each plotted observation on PC1 and PC2. Nearby dots have similar projections; groups can reveal batches, instruments or natural subpopulations. Axis percentages show explained spectral variance. Large sources are sampled to at most 800 observations. Similar positions in two dimensions do not guarantee similar full spectra; an isolated dot does not prove an acquisition fault.</p>
    <p><strong>The scree plot</strong> reports spectral variance per component, helping you see whether variation is concentrated in a few dimensions. It is not explained target variance or predictive accuracy. The scree projection and score-plot projection may use different row samples; their percentages need not match.</p>
    <p><strong>Q / SPE</strong> measures residual variation outside the retained PCA subspace. <strong>Hotelling T²</strong> measures an observation's scaled distance within that subspace; <strong>Mahalanobis H</strong> summarizes PCA-space distance. The displayed p95/median ratios compare the distribution's upper tail with its center, without an absolute rejection threshold.</p>
    <p>Historical profiles replace missing cells with column medians before PCA, center channels, and use bounded row/component counts. Loadings and distances depend on signal units and preprocessing. Compare compatible sources and inspect the original spectra before acting.</p>
""",
    ),
    "scores": (
        "Scores, evidence and missing values",
        """
<p>Read measured values first. An alert score maps selected metrics to a heuristic 0–1 scale. The display bands are weak below 0.42, medium from 0.42 to below 0.72, and strong from 0.72. They are not universally validated pass/fail thresholds.</p>
    <p>The radar's center is 0 and its outer ring is 1: outward means a stronger anomaly or heterogeneity signal for that axis. Its table gives values rounded to two decimals and explains each axis. Missing axes are left blank; partial profiles have no filled polygon. The mean profile score averages only available axes and is not an overall quality grade.</p>
    <p>Diagnostic bars rank possible explanations from heuristic signatures. A score of 0.78 does not mean a 78% causal probability. Evidence coverage is the proportion of required signals available, not confidence in the cause. A dash or “unavailable” means the quantity could not be computed; zero is an actual recorded value.</p>
    <p>RMS (root mean square distance) and SAM (Spectral Angle Mapper, in radians) use this dataset's mean spectrum as their reference. They do not compare with an independently acquired white or dark reference. Repeated IDs require a documented protocol before within-ID spread can be called technical repeatability.</p>
    <p>X–Y plots show Pearson correlation within this dataset. They identify linear associations; they are not cross-validated predictions and do not establish causal relationships. Targets, metadata, observation counts and physical sample counts have different meanings.</p>
""",
    ),
}
