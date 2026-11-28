# MICROBIOME-EDGE

**Beyond Vegetarian and Omnivore** — methodological feasibility and reproducible cross-population gut microbiome classification in Indian cohorts.

[Research programme and infrastructure proposal](https://microbiome-edge-research.vercel.app)

## Academic status

As reported by the project team on 28 November 2026, the academic lead (an associate professor in nutrition and dietetics) has reviewed the manuscript, and the Head of Department has signed an acknowledgment of its feasibility as thesis work. Departmental consideration is ongoing. The signed record is not published or independently verified here. This is not a claim of final thesis acceptance, formal institutional affiliation, ethics clearance, experimental authorization, peer review or AMD funding.

## Scientific scope

Study 2 (manuscript v1.1, 26 November 2026) is a metadata and literature feasibility audit of PRJNA397112 and selected curation files. It is not a trained or validated microbial classifier. No sequencing reads or microbial abundance profiles were analyzed. Study 1 is a conditional within-Western benchmark; Study 3 is deferred until suitable independent Indian cohort measurements and approvals are available.

Core gates: exposure equivalence, within-site positivity, covariate confounding, accession-level independence, compositional analysis and external evaluation precision.

## Repository contents

| Path | Purpose |
| --- | --- |
| [docs/RESEARCH_PLAN.md](docs/RESEARCH_PLAN.md) | Proposed work packages, decision gates, governance and deliverables |
| [docs/INFRASTRUCTURE.md](docs/INFRASTRUCTURE.md) | Proposed AMD dual-node infrastructure and resource measurements |
| [src/lib.rs](src/lib.rs) | Dependency-free Rust starter for accession-level overlap screening |
| [analysis/audit_example.py](analysis/audit_example.py) | Python standard-library aggregate contingency-table demonstration |
| [Cargo.toml](Cargo.toml) | Rust package configuration |

## Reproduce starter examples

```sh
cargo test
python3 analysis/audit_example.py
```

Rust provides deterministic provenance and performance-oriented infrastructure; Python/R remain the primary statistical and modeling environments. This starter uses synthetic examples, not the original Study 2 data or scripts. No accelerator speedup, biological discovery or validated performance is asserted. The original manuscript, detailed unpublished results, participant-level records and original reproducibility archive are intentionally withheld pending release authorization.

## Sources

- [NCBI BioProject PRJNA397112](https://www.ncbi.nlm.nih.gov/bioproject/PRJNA397112)
- [curatedMetagenomicData](https://github.com/waldronlab/curatedMetagenomicData)
- [Dhakan et al., GigaScience (2019)](https://doi.org/10.1093/gigascience/giz004)
- [Fackelmann et al., Nature Microbiology (2025)](https://doi.org/10.1038/s41564-024-01870-z)
- [Topçuoğlu et al., mBio (2020)](https://doi.org/10.1128/mBio.00434-20)

## Governance and release

Non-commercial academic research proposed. Future data access and experiments require applicable authorization, ethics determination and data-use review. No clinical claims. AI assistance must be disclosed and independently checked. No software or data license is granted by this repository at present; licensing and artifact release remain subject to rights-holder review.
