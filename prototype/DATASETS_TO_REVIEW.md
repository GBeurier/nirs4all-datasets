# Dataset review for Denis

## 31 December follow-up

The [edition review](../docs/maintenance/december-2026.md) supersedes the earlier requests below.
The FTIR measurement archive is linked as S0446. The fourteen disputed labels are masked.
The Manitoba plot-level edition has its own entry. The Lyonia hold follows the latest curation
decision, which records a successful reconstruction. Its release requires a review of the
matching edition. The older acquisition incident below is historical.

**S0056 · beverage stains** · The original CSV contains ten rows with
the exact integers 0 through 202 in the first 203 bands and a blank final band.
Check whether these rows contain column indices. With the header counted as
line 1, the affected lines are 1501, 1877, 2253, 94837, 95588, 95964, 96340,
96716, 97092 and 97468. The native reader preserves them for this edition.

**S0452 · dairy carbohydrates** · Check the original workbook extraction for the
74 blocks with three or more observations and no PCA. In the verified standard
tables, each of these blocks repeats a single spectrum across its distinct
observation IDs. Together they account for 458 rows. The block IDs and input
hashes are recorded under `dairy_carbohydrates_ftir` in
[reviewed statistics](../catalog/display/reviewed-statistics.json).
Check whether repeated profiles reflect the original instrument exports or
the conversion before using these observations as replicates.

## Original request

30 December 2026 · [December source register](https://github.com/dcornet/nirs4all-datasets_pdf/tree/abef652681a98b8e68397723d7f7aa1f276aa77b/integration/abc) · [Catalog identifiers](../catalog/studies.json)

Start with the seven empty source blocks, the five restricted records and the six disagreements on access. S identifiers link to the original provider. For each correction, please give the identifier, source version, evidence locator and decision. For a recovered matrix include the block key, dimensions, axis unit and file digest. Keep raw files and credentials off Git. Different sections can refer to the same record.

## 1. Missing or empty measurements

**Removed from the catalog preview** · [Lyonia petal transmission](https://zenodo.org/records/22038338) · `zenodo_lyonia_petal_transmission_uvvisnir_wave3`. Neither reviewed bank contained the pinned CSV. Zenodo returned HTTP 403 during this review. Reinstate only if the [descriptor](../catalog/datasets/zenodo_lyonia_petal_transmission_uvvisnir_wave3.yaml) can be matched to `13August2025_UVTransmissionSpectra_JW.csv` or a verified equivalent. Check 227 measurements by 3,648 wavelengths and the filename key before qualification. Species and tissue type are metadata.

**OSSL** · Check whether the named modality was measured in this subset and whether the source IDs match the extraction. Confirm an absent modality or correct the binding and regenerate the profile. Do not impute an entire source.

| Catalog ID | Empty block | Other signal |
| --- | --- | --- |
| `ossl_afsis1_visnir_soil_all_y` | `X` | None |
| `ossl_afsis2_soil_all_y` | `X_visnir` | Available |
| `ossl_cassl_visnir_soil_all_y` | `X` | None |
| `ossl_garrett_visnir_soil_all_y` | `X` | None |
| `ossl_jovic_soil_all_y` | `X_visnir` | Available |
| `ossl_lucas_soil_all_y` | `X_mir` | Available |
| `ossl_schiedung_visnir_soil_all_y` | `X` | None |

### Dimensions to reconcile, 31 December 2026

The following standardized tables agree with the recorded card dimensions and differ from the
source descriptor. Please check the source edition, filtered records and spectral bounds before
changing a declaration. Counts refer to observations and channels in one source.

| Dataset | Source | Descriptor | Table and card |
| --- | --- | ---: | ---: |
| `chembl_ir_raman_multiblock` | X1 and X2, each | 50,000 × 291 | 50,000 × 512 |
| `dryad_gastropods_reflectance_manual` | X | 197 × 2,482 | 197 × 2,422 |
| `dryad_sea_cucumber_representative_nir_manual` | X | 62 × 3,439 | 61 × 3,439 |
| `dryad_tree_leaf_girdling_visnir_manual` | X | 2,737 × 2,151 | 2,731 × 2,151 |
| `dryad_tree_tissue_nsc_nir_manual` | X | 1,270 × 1,154 | 180 × 1,154 |
| `mendeley_coffee_drying_ftnir_moisture` | X | 76 × 2,001 | 73 × 2,001 |

## 2. Source rights

Please confirm the scope separately for showing aggregated figures, linking to the provider and redistributing the assembled package. A local chart does not establish clearance. The five entries below have the `restricted` flag in the draft terms table. Confirm whether each restriction applies to X, Y, identifiers or derived figures.

| ID | Dataset | Reported license |
| --- | --- | --- |
| [S0047](<https://doi.pangaea.de/10.1594/PANGAEA.892839>) · `portugal_grassland_reflectance` | Cerasoli, S et al. (2018): Hyperspectral reflectance in grassland plots undergoing different… | CC-BY-3.0 |
| [S0057](<https://github.com/mlesnoff/JchemoData.jl>) · `new_dec26_s0057` | Tecator ground meat | LicenseRef-Tecator |
| [S0198](<https://rochmanlab.wordpress.com/spectral-libraries-for-microplastics-research>) · `new_dec26_s0198` | SLoPP plastic particles | Unspecified |
| [S0199](<https://rochmanlab.wordpress.com/spectral-libraries-for-microplastics-research>) · `new_dec26_s0199` | SLoPP-E environmental plastics | Unspecified |
| [S0753](<https://github.com/ZJUT-ERCISS-home/RamanDB>) · `new_dec26_s0753` | GitHub - ZJUT-ERCISS-home/RamanDB · GitHub | LicenseRef-ZJUT-RamanDB |

### Conflicting access or license statements

Compare the provider terms for the exact version with the catalog statement. Record the controlling document and whether an access wall remains necessary.

| ID | Dataset | Draft category |
| --- | --- | --- |
| [S0030](<https://zenodo.org/records/7272041>) · `new_dec26_s0030` | Spectral library of maize leaves under nitrogen deficiency stress | conflict |
| [S0039](<https://docs.soilspectroscopy.org/datasets/MTQ.html>) · `new_dec26_s0039` | OSSL v1.3 — MTQ | conflict |
| [S0492](<https://github.com/QIBChemometrics/FTIR-food-library>) · `new_dec26_s0492` | GitHub - QIBChemometrics/FTIR-food-library: Example FTIR spectra of a variety of foods and… | conflict |
| [S0589](<https://github.com/ml-lab-htw/raman_data/blob/main/croissant_files/marine_pathogens_binary.json>) · `new_dec26_s0589` | Two marine microbial species | partial |
| [S0590](<https://github.com/ml-lab-htw/raman_data/blob/main/croissant_files/marine_pathogens.json>) · `new_dec26_s0590` | Eight marine microbial strains | partial |
| [S0700](<https://zenodo.org/records/21506062>) | A Machine-Learning-Driven Dataset of 140,000 PAH Infrared Spectra | conflict |

### Other draft terms requiring interpretation

These flags come from the [terms table](https://github.com/dcornet/nirs4all-datasets_pdf/blob/abef652681a98b8e68397723d7f7aa1f276aa77b/integration/abc/terms.csv). Each link opens the original source.

- **conflict** (4) · Resolve contradictory source terms. [S0030](<https://zenodo.org/records/7272041>), [S0039](<https://docs.soilspectroscopy.org/datasets/MTQ.html>), [S0492](<https://github.com/QIBChemometrics/FTIR-food-library>), [S0700](<https://zenodo.org/records/21506062>)
- **unresolved** (30) · Identify the applicable terms. [S0010](<https://github.com/mlesnoff/JchemoData.jl>), [S0011](<https://github.com/mlesnoff/JchemoData.jl>), [S0035](<https://github.com/mlesnoff/JchemoData.jl>), [S0068](<https://effemm2.de/spectragryph/down_databases.html>), [S0087](<https://zenodo.org/records/5498197>), [S0096](<https://effemm2.de/spectragryph/down_databases.html>), [S0110](<https://docs.soilspectroscopy.org/datasets/GEMAS.html>), [S0112](<https://docs.soilspectroscopy.org/datasets/KSSL.html>), [S0120](<https://effemm2.de/spectragryph/down_databases.html>), [S0121](<https://effemm2.de/spectragryph/down_databases.html>), [S0154](<https://figshare.com/articles/dataset/Raman_spectroscopic_techniques_to_detect_ovarian_cancer_biomarkers_in_blood_plasma/6744206>), [S0155](<https://effemm2.de/spectragryph/down_databases.html>), [S0157](<https://figshare.com/articles/dataset/ComFilE_/28107431>), [S0163](<https://effemm2.de/spectragryph/down_databases.html>), [S0181](<https://zenodo.org/records/17079480>), [S0188](<https://gitlab.git.nrw/rwth-avt-svt/public/manifold-learning-dmaps-and-target-determination-with-y-ae>), [S0189](<https://gitlab.git.nrw/rwth-avt-svt/public/manifold-learning-dmaps-and-target-determination-with-y-ae>), [S0202](<https://effemm2.de/spectragryph/down_databases.html>), [S0211](<https://github.com/autonomybot/Near-Infrared-Dataset>), [S0279](<https://github.com/mlesnoff/JchemoData.jl/tree/main/data>), [S0280](<https://github.com/mlesnoff/JchemoData.jl/tree/main/data>), [S0282](<https://github.com/mlesnoff/JchemoData.jl/tree/main/data>), [S0434](<https://doi.org/10.6084/m9.figshare.19450916.v1>), [S0493](<https://doi.org/10.6084/m9.figshare.24235333>), [S0507](<https://swgdrug.org/ir.htm>), [S0531](<https://github.com/AaronFlanagan20/Analysis-of-Data-Synthesis-for-Raman-Spectroscopy>), [S0586](<https://doi.org/10.6084/m9.figshare.7427393>), [S0592](<https://github.com/MoWenbo19/Coronavirus-Raman>), [S0601](<https://figshare.com/articles/dataset/pnas_dataset_csv/19426739>), [S0602](<https://osf.io/7cqv4>)
- **partial** (30) · Identify which files and derived displays are covered. [S0001](<https://zenodo.org/records/17835636>), [S0050](<https://ehu.eus/ccwintco/index.php/Hyperspectral_Remote_Sensing_Scenes>), [S0065](<https://zenodo.org/records/18785306>), [S0077](<https://zenodo.org/records/15774784>), [S0078](<https://zenodo.org/records/20061281>), [S0082](<https://zenodo.org/records/21679929>), [S0098](<https://zenodo.org/records/13893110>), [S0104](<https://zenodo.org/records/7032460>), [S0109](<https://docs.soilspectroscopy.org/datasets/CAF.html>), [S0113](<https://docs.soilspectroscopy.org/datasets/NEON.html>), [S0128](<https://zenodo.org/records/13850936>), [S0132](<https://simple-plastics.eu/download.html>), [S0133](<https://simple-plastics.eu/download.html>), [S0160](<https://zenodo.org/records/14524676>), [S0177](<https://microplasticsolution.com/microplastic-raman-spectral-library>), [S0238](<https://github.com/danikagupta/DeepTextile>), [S0255](<https://zenodo.org/records/7673496>), [S0265](<https://zenodo.org/records/18373508>), [S0281](<https://github.com/mlesnoff/JchemoData.jl/tree/main/data>), [S0283](<https://github.com/mlesnoff/JchemoData.jl/tree/main/data>), [S0305](<https://zenodo.org/records/7187242>), [S0456](<https://zenodo.org/records/21993883>), [S0482](<https://zenodo.org/records/8010006>), [S0484](<https://zenodo.org/records/17092587>), [S0532](<https://zenodo.org/records/21899094>), [S0545](<https://zenodo.org/records/8382512>), [S0589](<https://github.com/ml-lab-htw/raman_data/blob/main/croissant_files/marine_pathogens_binary.json>), [S0590](<https://github.com/ml-lab-htw/raman_data/blob/main/croissant_files/marine_pathogens.json>), [S0593](<https://zenodo.org/records/15391264>), [S0706](<https://zenodo.org/records/24117617>)
- **software** (15) · Locate data-specific terms separately from the software license. [S0009](<https://github.com/lucascavone/Near-Infrared_Material_Identification>), [S0019](<https://rdrr.io/cran/ppls/man/cookie.html>), [S0022](<https://rdrr.io/cran/chemometrics/man/NIR.html>), [S0045](<https://zenodo.org/records/15600558>), [S0108](<https://zenodo.org/records/13681778>), [S0141](<https://zenodo.org/records/19226627>), [S0194](<https://zenodo.org/records/20338417>), [S0195](<https://zenodo.org/records/20042934>), [S0372](<https://zenodo.org/records/4263842>), [S0413](<https://zenodo.org/records/16024594>), [S0480](<https://zenodo.org/records/3240419>), [S0504](<https://zenodo.org/records/19221360>), [S0576](<https://github.com/AzyroSH/CNN_liver-cancer_Raman>), [S0621](<https://github.com/jianlin-cheng/SERSFormer2>), [S0670](<https://github.com/QiuXunDHU/FabricSpec-RAG/blob/main/README.en.md>)
- **secondary** (5) · Confirm the original provider and its license. [S0440](<https://research-collection.ethz.ch/items/19f97d0d-3847-4c02-bdd6-9661f1cd10be>), [S0539](<https://figshare.com/articles/dataset/SERS_and_Raman_spectra_of_WT_and_mutant_cytochromes_c/4903091>), [S0552](<https://doi.org/10.6084/m9.figshare.12159924.v1>), [S0554](<https://doi.org/10.6084/m9.figshare.28777172.v1>), [S0631](<https://doi.org/10.6084/m9.figshare.22682512.v2>)
- **notice_only** (1) · Locate the full terms behind the notice. [S0076](<https://zenodo.org/records/18132130>)

## 3. Scientific disagreements

Check each field against the cited source edition. Record both scopes when the disagreement reflects different populations, instruments or processing stages. The source register has 44 disputed fields on 32 records including the six access fields above.

| ID | Dataset | Fields to reconcile |
| --- | --- | --- |
| [S0016](<https://chemproject.org/fr/chemdata>) | Pech-Rouge grapes | `material.organ_anatomy` |
| [S0028](<https://ehu.eus/ccwintco/index.php/Hyperspectral_Remote_Sensing_Scenes>) | Kennedy Space Center | `design.counts_by_level` |
| [S0041](<https://ehu.eus/ccwintco/index.php/Hyperspectral_Remote_Sensing_Scenes>) | Pavia Centre | `imaging.spatial_structure` |
| [S0042](<https://ehu.eus/ccwintco/index.php/Hyperspectral_Remote_Sensing_Scenes>) | Pavia University | `imaging.spatial_structure` |
| [S0054](<https://zenodo.org/records/8362947>) · `new_dec26_s0054` | SpectroFood dataset | `acquisition.axis`, `variables.unit_and_basis` |
| [S0123](<https://zenodo.org/records/14754940>) · `kristianopel` | Kristianopel church samples | `acquisition.spectroscopy_family`, `acquisition.axis` |
| [S0124](<https://zenodo.org/records/7355017>) · `cellulose_lacquer` | Cellulose lacquer conservation samples | `acquisition.spectroscopy_family`, `acquisition.axis` |
| [S0125](<https://zenodo.org/records/18430797>) · `dalecarlia` | Dalecarlia door finishes | `acquisition.spectroscopy_family`, `acquisition.axis` |
| [S0126](<https://zenodo.org/records/18432054>) · `kiruna` | Kiruna altarpiece and references | `acquisition.spectroscopy_family`, `acquisition.axis` |
| [S0227](<https://dataverse.ird.fr/dataset.xhtml?persistentId=doi%3A10.23708%2FXROLNI>) · `new_dec26_s0227` | Vis-NIR / NIR Spectral data for soil organic carbon prediction - Châteaudun/Melle (France) -… | `variables.unit_and_basis` |
| [S0302](<https://zenodo.org/records/20180898>) · `plastic_fractions` | Plastic particle reflectance library | `acquisition.spectroscopy_family`, `acquisition.axis` |
| [S0351](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2F3H6LKU>) | NIRS Database on cassava flour for Dry Matter & starch at NRCRI, Nigeria - RTBfoods Project | `identity.study_links`, `material.sample_type`, `acquisition.spectroscopy_family`, `acquisition.session_context`, `design.counts_by_level` |
| [S0354](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FAIKPJV>) | RTBfoods intact yam at CIRAD Guadeloupe | `identity.study_links` |
| [S0365](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FY6QZBZ>) | Improved NIRS Calibration for Hardness, Resilience, Cohesiveness, Springiness and… | `validation.support_and_limitations` |
| [S0368](<https://zenodo.org/records/15838272>) · `grainit_cereals_nir` | GraiNit spectra of barley, maize and wheat | `variables.reference_method` |
| [S0382](<https://zenodo.org/records/10302426>) | SpectroFood dataset Leek | `acquisition.spectroscopy_family` |
| [S0417](<https://data.mendeley.com/datasets/p39cd74rwv/1>) · `huila_dry_coffee_mir` | Green and parchment coffee, dry process | `identity.origin_version` |
| [S0481](<https://data.mendeley.com/datasets/gwgn2th6mg/1>) · `chilli_sudan_iv_atr` | Pure and Sudan IV adulterated red chilli powders | `acquisition.spectroscopy_family` |
| [S0494](<https://zenodo.org/records/18350876>) · `boglosa` | Boglosa church door finishes | `acquisition.spectroscopy_family`, `acquisition.axis` |
| [S0686](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FFLOLCC>) | NIRS Database on cassava un-milled Gari at IITA, Nigeria - RTBfoods Project | `design.counts_by_level` |
| [S0717](<https://sdbs.db.aist.go.jp>) | SDBS • AIST | `acquisition.detector_light_source` |
| `figshare_uva_illicit_drugs_avg_nir` | Illicit drugs — NIR, five instruments, sample means (UvA) | `material.specimen_lineage`, `acquisition.model` |
| `flanagan_api_compounds_raman` | Pharmaceutical API compounds — Raman (Flanagan) | `acquisition.axis` |
| `mendeley_agricultural_soil_fertility_nir` | Agricultural soils — fertility, NIR (Mendeley) | `variables.reference_method` |
| `mendeley_animal_feed_quality_nir` | Animal feed — quality, NIR | `acquisition.integration_and_coadds` |
| `recherche_data_gouv_raw_manure_nir_e1ji8u` | Cattle + poultry + pig manure — raw NIR | `acquisition.axis` |

## 4. Documentary or auxiliary records with a local receipt

Confirm whether a separate measurement deposit exists. Keep supplementary tables and calculations identifiable even if the answer is no.

| ID | Dataset | Check |
| --- | --- | --- |
| [S0029](<https://zenodo.org/records/7789985>) | Molecular Absorption Cross Sections for H2-He Dominated Substellar Atmospheres (using… | Keep calculated cross sections separate from measured spectra. |
| [S0060](<https://catalogue.ceh.ac.uk/documents/ab9f47f9-9faf-4403-a57e-25e31f581ed0>) | Peatland vegetation: field and laboratory measurements of carbon dioxide fluxes and spectral… | Locate the original reflectance behind NDVI and NDWI, if available. |
| [S0132](<https://simple-plastics.eu/download.html>) | siMPle reference for automated IR analysis | Confirm the authorized access route for the encrypted RAR library. |
| [S0133](<https://simple-plastics.eu/download.html>) | siMPle single IR spectra v1.02 | Confirm the authorized access route for the encrypted ZIP library. |
| [S0174](<https://archive.materialscloud.org/record/2024.116>) | High-throughput computation of Raman spectra from first principles | Confirm whether a measured grid exists alongside the Raman tensors and eigenmodes. |
| [S0208](<https://zenodo.org/records/21775459>) | fNIRS standstill: frontal near-infrared spectroscopy with synchronous head IMU (single… | Confirm the time unit and the 96 trace roles. Preserve the time counter. |
| [S0299](<https://cris.fau.de/datasets/370444152>) | Multispectral Household Plastic Material Database (MHPM) - FAU CRIS | Locate numerical sources for the seven PNG plots. |
| [S0321](<https://physionet.org/content/motion-artifact/1.0.0>) | Motion Artifact Contaminated fNIRS and EEG Data v1.0.0 | Confirm WFDB trace units and event alignment for the time-series record. |
| [S0447](<https://data.mendeley.com/datasets/jthr9y6chm/2>) | Gao InAsSbN semiconductors v2 | Confirm the plotted axes and units for the 857 coordinates and locate the instrument export. |
| [S0491](<https://data.mendeley.com/datasets/zp4kd4zwyr/1>) | Data for: High-temperature infrared absorption cross-sections to facilitate the study of… | Identify the spectral measurement units and a key to the composition workbook. Preserve missing flags. |
| [S0506](<https://zenodo.org/records/8415393>) | data for "A machine-learned approach to monitor chemical reaction via in-situ infrared… | Confirm the scope of the calculation files and any independent observations. |
| [S0681](<https://data.mendeley.com/datasets/hs6bcw5gkt/1>) | Trait prediction in rare marsh plants: a PLSR modeling framework using dominant families and… | Locate reflectance and specimen keys. Keep the 41 predicted rows outside observed traits. |
| [S0683](<https://data.mendeley.com/datasets/hhstdw96ft/1>) | Soil water retention in Iran | Confirm the soil variable units and check retention values for soils 93 and 101. |
| [S0695](<https://data.mendeley.com/datasets/978hspfmfk/1>) | FTIR Plots of Automotive Shredder Residue (ASR) Plastics | Locate the numeric FTIR export behind the PDF plots. |
| [S0696](<https://researchdata.bath.ac.uk/1709>) | Bath membranes and gas permeability | Resolve the six orphan references and the missing polymer keys before joining curves. |
| [S0703](<https://data.mendeley.com/datasets/8v52zfnxnm/1>) | Supplementary Data - Development of prediction equations for immunoglobulin A, G, and M… | Request the FTIR milk spectra and immunoglobulin measurements with matching specimen IDs. |
| [S0706](<https://zenodo.org/records/24117617>) | IRexp band lists | Confirm whether original intensities exist for the IR band lists. |
| [S0710](<https://zenodo.org/records/12532860>) | Confocal Raman, ATR-FTIR and Mass Spectrometry based metabolomics analysis of Meningioma… | Check sensitive containers in place and identify permitted aggregate outputs. |
| [S0724](<https://acs.figshare.com/articles/dataset/Probing_Field_Cancerization_in_the_Gastrointestinal_Tract_Using_a_Hybrid_Raman_and_Partial_Wave_Spectroscopy_Microscope/29291193>) | Digestive tract carcinogenesis | Confirm whether the workbook summaries have corresponding native scans. |
| [S0737](<https://data.mendeley.com/datasets/778rcgfymj/1>) | Supplemental material_Use of Raman spectroscopy as a rapid tool to discriminate milk… | Locate Raman exports and the specimen, diet, breed and lactation keys. |
| [S0740](<https://zenodo.org/records/10020760>) | Public data for nonlinear optical computational histology | Keep the geometry and fingerprint index separate. Confirm whether original spectral observations exist. |

Three discrete calculations now have frequency and intensity histograms. Confirm the units for S0185 and S0586 and verify the applied frequency scale for S0700. Preserve the original unbroadened lines.

Three duplicate references already point to an existing record. Keep a single set of measurements per selection.

- [S0197](<https://zenodo.org/records/18984961>) → S0156
- [S0216](<https://data.mendeley.com/datasets/56t4x7gv3x/1>) → S0215
- [S0747](<https://zenodo.org/records/15175357>) → S0752

## 5. Missing complete source receipts

The next 195 notices have no complete local receipt in the reviewed edition. A missing receipt alone says nothing about whether the source is public. Prioritize a verified version and file list. Flag a notice as documentation-only if it has no reusable measurements.

### Embargo (14)

Recheck the provider after the reported embargo date.

| ID | Dataset | Reported end |
| --- | --- | --- |
| [S0345](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FLXN6H0&version=1.0>) | RTBfoods cassava water absorption at CIAT | 2027-04-10 |
| [S0348](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FINNHSI>) | NIR Hyperspectral imaging for Hardness of Gari/Eba (cooked dough), at IITA, Ibadan, Nigeria… | 2027-04-10 |
| [S0357](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FAJDZCP>) | NIRS Calibration for Starch yield and DMC on fresh whole root at NaCRRI, Uganda. - RTBfoods… | 2027-04-11 |
| [S0360](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FAPGRFN>) | NIRS Calibration for sensory attributes on raw fresh intact sweetpotato at CIP, Uganda. -… | 2027-04-01 |
| [S0362](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FXARVPV>) | Boiled sweet potato NIRS spectral database with lab reference data on maltose for 100… | 2027-04-01 |
| [S0365](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FY6QZBZ>) | Improved NIRS Calibration for Hardness, Resilience, Cohesiveness, Springiness and… | 2027-04-10 |
| [S0769](<https://data.mendeley.com/datasets/4m4bxgkckm/1>) | Non-Destructive Prediction of Protein and Moisture Content in Lupin Flour Using… | 2028-10-20 |
| [S0770](<https://zenodo.org/records/15263458>) | FTIR-ATR spectra of biomass | 2026-12-31 |
| [S0771](<https://zenodo.org/records/22902789>) | Diffuse reflectance mid-infrared (MIR) spectra for the USGS North American Soil Geochemical… | 2027-06-30 |
| [S0772](<https://zenodo.org/records/17360768>) | Data of the Jade project (project identifyer RAÄ-2020-1806) | 2027-12-31 |
| [S0773](<https://zenodo.org/records/17525235>) | Data of the Hilma af Klint project (project number RAÄ-2024-1242) | 2027-12-31 |
| [S0774](<https://zenodo.org/records/17273968>) | Dataset For Assessing Microcentrifugal Filter Reusability Using ATR-FTIR Spectroscopy of… | 2026-12-31 |
| [S0775](<https://dataverse.ird.fr/dataset.xhtml?persistentId=doi%3A10.23708%2FR2JE1L>) | MIR spectral data for soil organic and inorganic prediction - EJP Soil SICSOCDYN project -… |  |
| [S0776](<https://zenodo.org/records/18989676>) | Raman spectra of rat thymus tissue | 2026-12-31 |

### Withdrawn (1)

Look for a replacement version or retain the withdrawal notice.

| ID | Dataset | Provider |
| --- | --- | --- |
| [S0319](<https://data.mendeley.com/datasets/vtvzfj4dr3/1>) | Poplar anthracnose and black spot | data.mendeley.com |

### Request (31)

Verify the application page and the conditions for displaying summaries.

<details>
<summary>Show source records</summary>

| ID | Dataset | Provider |
| --- | --- | --- |
| [S0346](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FULYT6J&version=1.0>) | NIRS Database on intact fresh cassava using portable device for starch at NRCRI, Nigeria -… | dataverse.cirad.fr |
| [S0347](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FSH5FG7>) | NIRS Database on Dried Grounded Cassava Flour for Moisture, Ash, Fat, Protein, Sugar, Starch… | dataverse.cirad.fr |
| [S0349](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FK7XOQO>) | NIRS Database on Fresh Cassava for Dry Matter Calibration at NaCRRI, Uganda - RTBfoods Project | dataverse.cirad.fr |
| [S0350](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FPHBQUY>) | NIRS Database on Dried Grounded Cassava Flour for Ash & Protein at IITA, Nigeria - RTBfoods… | dataverse.cirad.fr |
| [S0351](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2F3H6LKU>) | NIRS Database on cassava flour for Dry Matter & starch at NRCRI, Nigeria - RTBfoods Project | dataverse.cirad.fr |
| [S0352](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FJIQLFY&version=1.0>) | NIRS Database on yam flour for protein, starch & sugar at INRAe, Guadeloupe - RTBfoods Project | dataverse.cirad.fr |
| [S0353](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2F0ZRLOY>) | NIRS Database on cassava milled Gari at IITA, Nigeria - RTBfoods Project | dataverse.cirad.fr |
| [S0354](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FAIKPJV>) | RTBfoods intact yam at CIRAD Guadeloupe | dataverse.cirad.fr |
| [S0355](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FKUYHDR>) | RTBfoods intact yam at IITA | dataverse.cirad.fr |
| [S0356](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FRDNUYF>) | NIRS Database on fresh blended Yam for good and bad genotypes for pounded yam at IITA,… | dataverse.cirad.fr |
| [S0358](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FH83HHX>) | NIRS Database on Fresh Grounded Cassava for Dry Matter Calibration at IITA, Nigeria -… | dataverse.cirad.fr |
| [S0359](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2F6LEFW6>) | RTBfoods intact cassava dry matter at IITA | dataverse.cirad.fr |
| [S0361](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FFK6FKH>) | NIRS Database on cooked sweetpotato for texture & cooking time at CIP, Uganda - RTBfoods Project | dataverse.cirad.fr |
| [S0363](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FRP9EOS>) | NIRS Database on milled Gari for Water Absorption Capacity, Bulk Density, Dispersibility,… | dataverse.cirad.fr |
| [S0364](<https://dataverse.cirad.fr/file.xhtml?fileId=17863&version=1.0>) | RTBfoods_Spectral database_NIRS_Texture_Fresh Yam_CIRAD_Guadeloupe_2022.xlsx - RTBfoods Project | dataverse.cirad.fr |
| [S0686](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FFLOLCC>) | NIRS Database on cassava un-milled Gari at IITA, Nigeria - RTBfoods Project | dataverse.cirad.fr |
| [S0754](<https://zenodo.org/records/10430313>) | 3067 leaf reflectance spectra data from all leaves of a single tree | zenodo.org |
| [S0755](<https://zenodo.org/records/15737066>) | Coastal spectral library of beach sand and rocks from Ria de Vigo (Spain) pilot site | zenodo.org |
| [S0756](<https://zenodo.org/records/17223867>) | SMARTEX Textile Hyperspectral Classification Dataset | zenodo.org |
| [S0757](<https://zenodo.org/records/20026322>) | Pixel-wise Reflectance Spectra of Ex Vivo Porcine Tissues via Hyperspectral Imaging… | zenodo.org |
| [S0758](<https://drugcheckingbc.ca/bccsu-ftir-atr-library>) | BCCSU FTIR-ATR Library • BCCSU Drug Checking | drugcheckingbc.ca |
| [S0759](<https://irug.org>) | IRUG | irug.org |
| [S0760](<https://zenodo.org/records/15097504>) | Dataset for the paper "Submicron infrared spectroscopy assessment of single-cell phenotypic… | zenodo.org |
| [S0761](<https://zenodo.org/records/22101848>) | Data set 1. FTIR spectra | zenodo.org |
| [S0762](<https://zenodo.org/records/17241303>) | RAÄ Viking Age amber from Gotland | zenodo.org |
| [S0763](<https://zenodo.org/records/12567153>) | RAÄ Nationalmuseum miniature | zenodo.org |
| [S0764](<https://zenodo.org/records/21341876>) | Fluorescence and Raman spectra of urine samples from control and bladder tumour patients | zenodo.org |
| [S0765](<https://zenodo.org/records/10990152>) | Dataset of Raman spectroscopy responses for over-the-counter drugs in Paraguay, including… | zenodo.org |
| [S0766](<https://scidb.cn/en/detail?dataSetId=519590afba874e1fbc91f4cfe83aebe4>) | Associated Data for the Article "Irradiation-induced lattice swelling in SiC and its… | scidb.cn |
| [S0767](<https://zenodo.org/records/23372983>) | Multi-Instrument SERS Dataset | zenodo.org |
| [S0768](<https://zenodo.org/records/15458604>) | SRS Imaging Data and Analysis Scripts for Stress and Temperature Characterization of Silicon | zenodo.org |

</details>

### Provider (149)

Check for an authorized acquisition path and a verifiable payload.

<details>
<summary>Show source records</summary>

| ID | Dataset | Provider |
| --- | --- | --- |
| [S0008](<https://ehu.eus/ccwintco/index.php/Hyperspectral_Remote_Sensing_Scenes>) | Botswana | ehu.eus |
| [S0012](<https://chemproject.org/fr/chemdata>) | INRA apricots | chemproject.org |
| [S0013](<https://chemproject.org/fr/chemdata>) | Butter and margarine | chemproject.org |
| [S0014](<https://chemproject.org/fr/chemdata>) | Wheat flour | chemproject.org |
| [S0015](<https://chemproject.org/fr/chemdata>) | Aix-Marseille olive oils | chemproject.org |
| [S0016](<https://chemproject.org/fr/chemdata>) | Pech-Rouge grapes | chemproject.org |
| [S0017](<https://chemproject.org/fr/chemdata>) | Apple scab | chemproject.org |
| [S0024](<https://search.r-project.org/CRAN/refmans/pls/html/gasoline.html>) | R: Octane numbers and NIR spectra of gasoline | search.r-project.org |
| [S0026](<https://rdrr.io/cran/waves/man/ikeogu.2017.html>) | ikeogu.2017: Example vis-NIRS and reference dataset in waves: Vis-NIR Spectral Analysis Wrapper | rdrr.io |
| [S0027](<https://ehu.eus/ccwintco/index.php/Hyperspectral_Remote_Sensing_Scenes>) | Indian Pines | ehu.eus |
| [S0028](<https://ehu.eus/ccwintco/index.php/Hyperspectral_Remote_Sensing_Scenes>) | Kennedy Space Center | ehu.eus |
| [S0032](<https://chemproject.org/fr/chemdata>) | Mayonnaise | chemproject.org |
| [S0034](<https://search.r-project.org/CRAN/refmans/rrcov/html/octane.html>) | R: Octane data | search.r-project.org |
| [S0041](<https://ehu.eus/ccwintco/index.php/Hyperspectral_Remote_Sensing_Scenes>) | Pavia Centre | ehu.eus |
| [S0042](<https://ehu.eus/ccwintco/index.php/Hyperspectral_Remote_Sensing_Scenes>) | Pavia University | ehu.eus |
| [S0058](<https://search.r-project.org/CRAN/refmans/MBCbook/html/NIR.html>) | R: The chemometrics near-infrared (NIR) data set | search.r-project.org |
| [S0063](<https://rdrr.io/cran/kohonen/man/nir.html>) | nir: Near-infrared data with temperature effects in kohonen: Supervised and Unsupervised… | rdrr.io |
| [S0064](<https://search.r-project.org/CRAN/refmans/pls/html/yarn.html>) | R: NIR spectra and density measurements of PET yarns | search.r-project.org |
| [S0074](<https://plastiverse.org/tools/milne-and-rochman-2026-the-bioplastic-library-of-p>) | BLoP – Bioplastic Raman/FTIR Spectral Library » Plastiverse | plastiverse.org |
| [S0076](<https://zenodo.org/records/18132130>) | Quantum Cascade Laser (QCL) Hyperspectral Penile Cancer Sample Dataset with Paired H&E Whole… | zenodo.org |
| [S0079](<https://chemproject.org/fr/chemdata>) | Cheese | chemproject.org |
| [S0100](<https://archive.materialscloud.org/records/bc27j-y6f82>) | Molecular vibration explorer: an online database and toolbox for surface-enhanced frequency… | archive.materialscloud.org |
| [S0101](<https://archive.materialscloud.org/record/2024.49>) | Automated all-functionals infrared and Raman spectra | archive.materialscloud.org |
| [S0161](<https://github.com/ml-lab-htw/raman_data/blob/main/croissant_files/organic_compounds_preprocess.json>) | DTU multi-excitation organic compounds | github.com |
| [S0179](<https://datadryad.org/dataset/doi:10.5061/dryad.s5h20>) | Specificity and strain-typing capabilities of Nanorod Array-Surface Enhanced Raman… | datadryad.org |
| [S0184](<https://datadryad.org/dataset/doi:10.5061/dryad.mr677g8>) | Portable bacteria-capturing chip for direct surface-enhanced Raman scattering identification… | datadryad.org |
| [S0190](<https://github.com/ml-lab-htw/raman_data/blob/main/croissant_files/microgel_size_lf_fingerprint.json>) | RWTH microgel diameter | github.com |
| [S0191](<https://github.com/ml-lab-htw/raman_data/blob/main/croissant_files/microgel_synthesis.json>) | RWTH microgel monitoring calibration | github.com |
| [S0192](<https://github.com/ml-lab-htw/raman_data/blob/main/croissant_files/flow_microgel_synthesis.json>) | RWTH continuous reactor microgels | github.com |
| [S0193](<https://github.com/ml-lab-htw/raman_data/blob/main/croissant_files/acetic_acid_species.json>) | RWTH acid solution titrations | github.com |
| [S0204](<https://rdr.kuleuven.be/dataset.xhtml?persistentId=doi%3A10.48804%2FFTUITU>) | KU Leuven powdered beef adulteration | rdr.kuleuven.be |
| [S0217](<https://doi.org/10.25919/jpvh-fn18>) | Boorowa — CSIRO BARS | doi.org |
| [S0232](<https://doi.org/10.25919/2he3-ar12>) | CSIRO C4S demonstration | doi.org |
| [S0233](<https://doi.org/10.25919/e11n-q040>) | CSIRO — Mid Infrared Spectral Reference Library | doi.org |
| [S0234](<https://openneuro.org/datasets/ds008892/versions/1.0.0>) | CuBiAAD auditory attention | openneuro.org |
| [S0237](<https://cogsys.cs.uni-tuebingen.de/webprojects/DeepHS-Fruit-2023-Datasets>) | DeepHS-Fruit 2023 | cogsys.cs.uni-tuebingen.de |
| [S0262](<https://entrepot.recherche.data.gouv.fr/dataset.xhtml?persistentId=doi%3A10.57745%2FQTLG7X>) | HSI-AgriFoodAnomaly | entrepot.recherche.data.gouv.fr |
| [S0264](<https://doi.org/10.25919/5eaadae091d8f>) | HyLogger3 — Olympic Dam | doi.org |
| [S0271](<https://datadryad.org/dataset/doi:10.5061/dryad.cfxpnvxdc>) | Rapid species discrimination of similar insects using hyperspectral imaging and lightweight… | datadryad.org |
| [S0272](<https://cnirs.org/content.aspx?club_id=409746&module_id=159234&page_id=22>) | IDRC 2014 Shootout Data and Rules - The Council For Near-Infrared Spectroscopy | cnirs.org |
| [S0273](<https://cnirs.org/content.aspx?club_id=409746&module_id=239453&page_id=22>) | IDRC 2016 Shootout (traditional) no presentations - The Council For Near-Infrared Spectroscopy | cnirs.org |
| [S0274](<https://cnirs.org/content.aspx?club_id=409746&module_id=276203&page_id=22>) | IDRC 2018 Shootout - The Council For Near-Infrared Spectroscopy | cnirs.org |
| [S0322](<https://physionet.org/content/mental-fnirs/1.0/NIRS_data>) | Mental workload during n-back task captured by TransCranial Doppler (TCD) sonography and… | physionet.org |
| [S0342](<https://doi.org/10.17189/1519032>) | RELAB • Brown University | doi.org |
| [S0366](<https://scidb.cn/en/detail?dataSetId=4414c72c89134f53b49933f099d3b094>) | Convective Self-Assembly of 2D Non-Close-Packed Binary Au Nanoparticle Array with Tunable… | scidb.cn |
| [S0386](<https://pureportal.strath.ac.uk/en/datasets/data-for-a-robotic-assisted-nir-spectroscopy-workflow-for-control>) | Data for "A Robotic-assisted NIR Spectroscopy Workflow for a Programmable Effective Sampling… | pureportal.strath.ac.uk |
| [S0387](<https://pureportal.strath.ac.uk/en/datasets/data-for-comparison-of-raman-and-near-infrared-chemical-mapping-f>) | Strathclyde chemical maps | pureportal.strath.ac.uk |
| [S0388](<https://pureportal.strath.ac.uk/en/datasets/data-for-evaluation-of-laser-direct-infrared-imaging-for-rapid-an>) | Strathclyde direct laser imaging | pureportal.strath.ac.uk |
| [S0391](<https://doi.org/10.25919/0wdq-wj36>) | TERN Surveillance — AusPlots | doi.org |
| [S0397](<https://data.mendeley.com/datasets/hgmzk9f3gf/1>) | ULPGC plastic identification | data.mendeley.com |
| [S0398](<https://doi.org/10.5066/f7rr1wdj>) | USGS Spectral Library v7 | doi.org |
| [S0407](<https://datadryad.org/dataset/doi:10.5061/dryad.f4v0s>) | Characterizing aeroallergens by infrared spectroscopy of fungal spores and pollen | datadryad.org |
| [S0410](<https://datadryad.org/dataset/doi:10.5061/dryad.rn8pk0pgt>) | Raw FTIR Data for retraction of: An Eocene army ant | datadryad.org |
| [S0423](<https://datadryad.org/dataset/doi:10.5061/dryad.cnp5hqcbj>) | Charcoal analysis for temperature reconstruction with infrared spectroscopy | datadryad.org |
| [S0431](<https://doi.org/10.25919/6mnd-d658>) | CSIRO — MIR spectral library | doi.org |
| [S0446](<https://zenodo.org/records/11176740>) | FTIR-Plastics C4 et C8 v2 | zenodo.org |
| [S0453](<https://datadryad.org/dataset/doi:10.5061/dryad.jsxksn0dw>) | Fourier transform infrared spectroscopy as a non-destructive method for analysing herbarium… | datadryad.org |
| [S0472](<https://radar4chem.radar-service.eu/radar/en/dataset/HPSpxPwxRFlPVNFr>) | MicroPlastiX SpecDB | radar4chem.radar-service.eu |
| [S0477](<https://atmos.nmsu.edu/PDS/data/PDS4/lab.hydrocarbon_spectra/data>) | NASA PDS atmospheric hydrocarbons | atmos.nmsu.edu |
| [S0485](<https://datadryad.org/dataset/doi:10.5061/dryad.nvx0k6drv>) | Evaluating the use of Fourier transform Raman spectroscopy for pollen chemical characterization | datadryad.org |
| [S0486](<https://datadryad.org/dataset/doi:10.5061/dryad.b7g8p>) | A multiscale vibrational spectroscopic approach for identification and biochemical… | datadryad.org |
| [S0500](<https://scidb.cn/en/detail?dataSetId=36645daf8b2944dbaec14933ff5932d9>) | A dataset for electromagnetic wave absorption properties of polypyrrole/biomass-derived… | scidb.cn |
| [S0501](<https://scidb.cn/en/detail?dataSetId=7f5cc2433c584901988a94a146ba3d94>) | XRD and FTIR data of zeolite, modified zeolite, chitosan, pickled hides, and pickled hides… | scidb.cn |
| [S0511](<https://redu.unicamp.br/dataset.xhtml?persistentId=doi%3A10.25824%2Fredu%2F7PXMKE>) | Unicamp activated carbon characterization | redu.unicamp.br |
| [S0512](<https://redu.unicamp.br/dataset.xhtml?persistentId=doi%3A10.25824%2Fredu%2F65CFWJ>) | Dados referentes às caracterizações fisico-químicas de complexos de Pt(II), dos quais quatro… | redu.unicamp.br |
| [S0536](<https://datadryad.org/dataset/doi:10.5061/dryad.dv41ns22t>) | Raw Raman data of Mycobacterium bovis BCG, Rhodococcus erythropolis, & Corynebacterium… | datadryad.org |
| [S0550](<https://figshare.com/articles/dataset/ComFilE_for_AD/28107578>) | ComFilE Alzheimer’s disease and cognitive impairment | figshare.com |
| [S0551](<https://figshare.com/articles/dataset/ComFilE_for_PCa/28107395>) | ComFilE prostate | figshare.com |
| [S0578](<https://github.com/IBM/uRaman-Dataset>) | IBM µRaman metal-organic frameworks | github.com |
| [S0579](<https://databank.illinois.edu/datasets/IDB-9950442>) | Illinois haematopoietic stem cells | databank.illinois.edu |
| [S0598](<https://data.mendeley.com/datasets/68rybbbdj5/3>) | Raman spectra of particles from Juara using a Raman spectrometer | data.mendeley.com |
| [S0605](<https://data.mendeley.com/datasets/58kh33fckt/1>) | Data and Algorithm for: Bayesian Modeling and Computation for Analyte Quantification in… | data.mendeley.com |
| [S0609](<https://github.com/VeronicaNava/RamanMP>) | GitHub - VeronicaNava/RamanMP: Pre-processing and polymer identification of Raman spectra of… | github.com |
| [S0613](<https://github.com/piazzam/Robust-SVM-Raman>) | Robust-SVM saliva and Alzheimer’s disease | github.com |
| [S0614](<https://github.com/piazzam/Robust-SVM-Raman>) | Robust-SVM saliva and COVID-19 | github.com |
| [S0615](<https://github.com/piazzam/Robust-SVM-Raman>) | Robust-SVM saliva and Parkinson’s disease | github.com |
| [S0618](<https://doi.org/10.7910/dvn/ngezpa>) | Soft tissue sarcomas | doi.org |
| [S0627](<https://dataverse.tdl.org/dataset.xhtml?persistentId=doi%3A10.18738%2FT8%2F6TBMGJ>) | Texas A&M biomolecular hyper-Raman | dataverse.tdl.org |
| [S0633](<https://cmi.ga.gov.au/data-products/dea/643/australian-national-spectral-database>) | Australian National Spectral Database | cmi.ga.gov.au |
| [S0634](<https://aviris.jpl.nasa.gov/data/free_data.html>) | AVIRIS - Airborne Visible / Infrared Imaging Spectrometer - Data | aviris.jpl.nasa.gov |
| [S0635](<https://doi.org/10.5067/emit/emitl2arfl.001>) | EMIT L2A reflectance | doi.org |
| [S0636](<https://e.geoservice.dlr.de/web/datasets/enmap>) | EnMAP global hyperspectral products | e.geoservice.dlr.de |
| [S0637](<https://eso.org/sci/observing/tools/standards/IR_spectral_library.html>) | ESO - IR Spectral Library | eso.org |
| [S0638](<https://data.mendeley.com/datasets/t9699fv4t2/1>) | GlucoQuantSpec: A Curated, Quantum-Annotated, Multi-Source Glucose Spectroscopy Dataset with… | data.mendeley.com |
| [S0639](<https://webbook.nist.gov/chemistry/silmarils-liquids-n-k>) | IARPA / PNNL Liquid Phase IR Spectra | webbook.nist.gov |
| [S0640](<https://irsa.ipac.caltech.edu/data/IRTF_Extra/SpectralLibrary/overview.html>) | IRTF Spectral Libraries | irsa.ipac.caltech.edu |
| [S0641](<https://data.neonscience.org/data-products/DP3.30006.002>) | NEON orthorectified reflectance | data.neonscience.org |
| [S0642](<https://resources.nsw.gov.au/geological-survey/drillcore-libraries/hylogger>) | HyLogger &#124; NSW Resources | resources.nsw.gov.au |
| [S0643](<https://github.com/FuSiry/Open-Nirs-Datasets>) | GitHub - FuSiry/Open-Nirs-Datasets: Open source data set for quantitative and qualitative… | github.com |
| [S0644](<https://openneuro.org/search/modality/nirs>) | OpenNeuro fNIRS index | openneuro.org |
| [S0645](<https://zenodo.org/records/23815431>) | Open Soil Spectral Library (OSSL) | zenodo.org |
| [S0646](<https://pds-geosciences.wustl.edu/spectrallibrary/default.htm>) | PDS Geosciences Node: Spectral Library | pds-geosciences.wustl.edu |
| [S0647](<https://sgu.se/en/mineral-resources/mineral-exploration-in-sweden/drill-core-collection/drill-core-scanning-at-sgu>) | Drill core scanning at SGU | sgu.se |
| [S0648](<https://cass.ucsd.edu/~ajb/browndwarfs/spexprism/library.html>) | SpeX Prism Spectral Libraries | cass.ucsd.edu |
| [S0649](<http://libra.orgchm.bas.bg>) | Bulgarian Spectral Database for Painting Materials | libra.orgchm.bas.bg |
| [S0650](<https://webbook.nist.gov/chemistry/silmarils-solids-hrf-drf>) | IARPA / PNNL Solid Phase IR Spectra | webbook.nist.gov |
| [S0651](<https://icedb.strw.leidenuniv.nl>) | LIDA Leiden Ice Database | icedb.strw.leidenuniv.nl |
| [S0652](<https://nairdb.genesilico.pl>) | NAIRDB - The Nucleic Acid InfraRed spectroscopy DataBase | nairdb.genesilico.pl |
| [S0653](<https://science.gsfc.nasa.gov/691/cosmicice/spectra.html>) | science.gsfc.nasa.gov | science.gsfc.nasa.gov |
| [S0654](<https://webbook.nist.gov/chemistry/name-ser>) | Chemical Name Search | webbook.nist.gov |
| [S0655](<https://raman-db.streamlit.app>) | Raman DB inorganic crystals | raman-db.streamlit.app |
| [S0656](<https://infra-art.eu>) | Join the INFRA-ART Community | infra-art.eu |
| [S0657](<https://odr.io/MLROD>) | MLROD Martian analogues | odr.io |
| [S0658](<https://github.com/ml-lab-htw/raman_data>) | GitHub - ml-lab-htw/raman_data: Python access to public Raman spectroscopy datasets · GitHub | github.com |
| [S0659](<https://wurm.info/index.php?id=2>) | WURM - AllSpectra | wurm.info |
| [S0660](<https://daac.ornl.gov/cgi-bin/dsviewer.pl>) | ABoVE: Ground-based Reflectance Spectra of Vegetation at Multiple Sites Across Alaska | daac.ornl.gov |
| [S0662](<https://datadryad.org/dataset/doi:10.5061/dryad.vq83bk41s>) | Non-invasive estimation of absorbed ionizing radiation dose in mice using Near-Infrared… | datadryad.org |
| [S0663](<https://datadryad.org/dataset/doi:10.5061/dryad.vdncjszbg>) | Hyperspectral profiles of wild oat (Avena fatua L.) inbred lines | datadryad.org |
| [S0665](<https://datadryad.org/dataset/doi:10.5061/dryad.2bvq83c60>) | Using a planted tree biodiversity experiment to evaluate imaging spectroscopy for species… | datadryad.org |
| [S0667](<https://datadryad.org/dataset/doi:10.5061/dryad.5mkkwh7dh>) | CABO forest inventory survey data: Canopy-level spectra, species abundances, and… | datadryad.org |
| [S0668](<https://github.com/datamole-ai/NirSpectra>) | GitHub - datamole-ai/NirSpectra · GitHub | github.com |
| [S0669](<https://datadryad.org/dataset/doi:10.5061/dryad.gxd2547gd>) | Title: Partitioning plant spectral diversity into alpha and beta components | datadryad.org |
| [S0671](<https://datadryad.org/dataset/doi:10.5061/dryad.v15dv429d>) | From colour to heat: Linking visible and near-infrared reflectance in birds using… | datadryad.org |
| [S0672](<https://hitran.org/xsc>) | HITRANonline - Absorption Cross Section Search | hitran.org |
| [S0682](<https://datadryad.org/dataset/doi:10.5061/dryad.8nc444t>) | The microstructure of white feathers predicts their visible and near-infrared reflectance… | datadryad.org |
| [S0685](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FVJ0NTP>) | RTBfoods starch in ground cassava at IITA | dataverse.cirad.fr |
| [S0687](<https://dataverse.cirad.fr/dataset.xhtml?persistentId=doi%3A10.18167%2FDVN1%2FJUV9IY>) | Hyperspectral calibration database on fresh yam to predict dry matter content - RTBfoods Project | dataverse.cirad.fr |
| [S0689](<https://daac.ornl.gov/cgi-bin/dsviewer.pl>) | SHIFT: Pseudo-invariant Targets, ASD Field Spectrometer Measurements, 2022 | daac.ornl.gov |
| [S0690](<https://datadryad.org/dataset/doi:10.5061/dryad.h9w0vt4w3>) | Consistent spectral reflectance signatures of photosystem II thermal tolerance in… | datadryad.org |
| [S0692](<https://datadryad.org/dataset/doi:10.5061/dryad.cfxpnvxp1>) | Data for: Single-kernel near-infrared spectroscopy enables haploid kernel sorting in field… | datadryad.org |
| [S0694](<https://speclib.asu.edu>) | Spectral Library v1.1 | speclib.asu.edu |
| [S0698](<https://datadryad.org/dataset/doi:10.5061/dryad.6wwpzgncd>) | Janus Mn single atoms for triggering efficient photothermal catalytic CO2 methanation… | datadryad.org |
| [S0699](<https://datadryad.org/dataset/doi:10.25338/B8NP9P>) | Time and spatially-resolved Fourier-Transform Infrared (FTIR) Spectromicroscopy of cellulose… | datadryad.org |
| [S0702](<https://huggingface.co/datasets/lycaoduong/FTIR>) | lycaoduong/FTIR · Datasets at Hugging Face | huggingface.co |
| [S0704](<https://datadryad.org/dataset/doi:10.5061/dryad.v15dv421w>) | An infrared, Raman, and X-ray database of battery interphase components | datadryad.org |
| [S0707](<https://datadryad.org/dataset/doi:10.5061/dryad.f1vhhmh59>) | uFTIR test spectra for known synthetic and natural materials | datadryad.org |
| [S0711](<https://astrochemistry.org/pahdb/anharmonic/1.00/download/view>) | NASA Ames PAH IR Spectroscopic Database | astrochemistry.org |
| [S0717](<https://sdbs.db.aist.go.jp>) | SDBS • AIST | sdbs.db.aist.go.jp |
| [S0718](<https://zenodo.org/records/17610806>) | Supplementary material for the manuscript titled "Microplastic characterization and removal… | zenodo.org |
| [S0719](<https://spectra.chem.ut.ee>) | Database of ATR-FT-IR spectra of various materials – ATR-FT-IR spectra of… | spectra.chem.ut.ee |
| [S0720](<https://huggingface.co/datasets/yusentan/UltraIR>) | UltraIR pretraining | huggingface.co |
| [S0721](<https://github.com/AIT-brainlab/raman-for-glucose-measurement>) | AIT blood glucose | github.com |
| [S0726](<https://datadryad.org/dataset/doi:10.6086/D1XH5H>) | Animal brain tissues and vessels | datadryad.org |
| [S0727](<https://www.kaggle.com/datasets/codina/raman-spectroscopy-of-diabetes>) | Codina type 2 diabetes | www.kaggle.com |
| [S0728](<https://datadryad.org/dataset/doi:10.5061/dryad.b24p647>) | Photocatalysis of thin titanium dioxide films | datadryad.org |
| [S0730](<https://www.kaggle.com/datasets/andriitrelin/cells-raman-spectra>) | Erzina cell culture media | www.kaggle.com |
| [S0732](<https://datadryad.org/dataset/doi:10.5061/dryad.7wm37pw8w>) | Iron(III) and sulfates in solution | datadryad.org |
| [S0733](<https://drive.google.com/drive/folders/1CNAwZa3H22FQtprSRXwHXsJ8FdazIUBd>) | Glioma IDH and methylation | drive.google.com |
| [S0734](<https://datadryad.org/dataset/doi:10.5061/dryad.5qfttdzm9>) | Strained graphene at the water interface | datadryad.org |
| [S0735](<https://www.kaggle.com/datasets/sergioalejandrod/raman-spectroscopy>) | Hiramatsu amino acid mixtures | www.kaggle.com |
| [S0736](<https://dropbox.com/sh/gmgduvzyl5tken6/AABtSWXWPjoUBkKyC2e7Ag6Da>) | Ho – Bacteria-ID | dropbox.com |
| [S0739](<https://datadryad.org/dataset/doi:10.5061/dryad.z612jm6nb>) | Data for: Majority of potable water microplastics are smaller than the 20 µm EU methodology… | datadryad.org |
| [S0743](<https://plasticramandatabase.phys.ubbcluj.ro>) | Plastic Raman Database – A Raman spectral database of aged plastics | plasticramandatabase.phys.ubbcluj.ro |
| [S0744](<https://datadryad.org/dataset/doi:10.5061/dryad.cjsxksn3p>) | Intraductal prostate carcinoma | datadryad.org |
| [S0745](<https://datadryad.org/dataset/doi:10.5061/dryad.ns1rn8q00>) | Raman spectra and SEM EDX analyses of artifacts resembling Ediacaran / Cambrian fossils | datadryad.org |
| [S0746](<https://datadryad.org/dataset/doi:10.5061/dryad.6djh9w13m>) | LIBS and raman spectral data in the qaidam analog | datadryad.org |
| [S0748](<https://scidb.cn/en/detail?dataSetId=22ac28a07e6d44a4934f4b8a04a64499>) | Probing High-Resolution Spectra with Scanning Raman Gain Modulated Dual-Comb Spectroscopy | scidb.cn |
| [S0749](<https://soprano.kikirpa.be>) | SOPRANO synthetic organic pigments | soprano.kikirpa.be |
| [S0751](<https://datadryad.org/dataset/doi:10.5061/dryad.9s4mw6mj0>) | Innovative ochre processing and tool-use in China 40,000 years ago | datadryad.org |

</details>

The 35 records with spectral curves and fewer than three rows per source need no PCA correction. Preserve the existing source boundaries.
