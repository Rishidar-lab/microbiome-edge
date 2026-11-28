# Research plan — proposed 12-month phase

## Objective
Establish the prerequisites for valid dietary-pattern gut microbiome classification across populations. The existing Study 2 audit does not establish model performance; do not generalize its conclusions beyond the audited cohort and curation files.

## Scientific gates
1. Define operational dietary exposures (eggs, dairy, fish, poultry, meat), measurement units and instruments. Do not pool incompatible exposures.
2. Check both classes exist within relevant sites; inspect age and other recorded covariates. Stop if an intended discrimination estimand is undefined.
3. Establish stable sample identifiers; intersect run accessions and screen duplicates before creating splits. Do not join ambiguous records.
4. Prespecify compositional preprocessing, including zero handling, and fit transforms/feature selection only on training data.
5. Use independent cohort holdouts, non-microbial baselines, confidence intervals and prospective precision assessment. Report null or infeasible results.

## Work packages
| Months | Work | Deliverable |
| --- | --- | --- |
| 1–2 | Confirm faculty responsibilities, approvals and data rights; reproduce audit | Versioned protocol and verification log |
| 3–4 | Assess eligibility and harmonize exposure definitions | Data manifest and decision records |
| 5–8 | Conditional within-Western benchmark (penalized logistic regression and tree-based comparators) | Reproducible code, uncertainty and resource measurements |
| 9–10 | Independent rerun and sensitivity analyses | Replication report and discrepancies |
| 11–12 | Prepare research outputs and future cohort specification | Review-ready methods and permitted artifacts |

Indian external validation is deferred pending suitable independent cohort data, measurement design and approvals. Raw sequencing is optional and requires a feasible pilot and authorization. Do not train a model merely to fill a milestone.

## Governance
Faculty review and thesis feasibility acknowledgment have been reported by the project team; further departmental consideration is ongoing. Signed documents are not public. Any experiments require applicable authorization. Report AI assistance and independent verification. No participant-level data, credentials or faculty personal information should enter this repository.
