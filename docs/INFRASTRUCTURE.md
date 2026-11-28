# Proposed AMD research infrastructure

Requested: two complete AMD Ryzen AI-powered Mini PCs, preferably Ryzen AI Max+ 395, 128 GB memory and 1 TB SSD each, or equivalent available configurations. No award or specific configuration is guaranteed.

- Node A: approved preprocessing, statistical workflows and conditional benchmark execution.
- Node B: independent environment replication, parallel sensitivity analysis and resource comparison.
- One-unit fallback: run the workflows sequentially with separate environments. The metadata audit itself does not require two systems.

| Resource | Intended use | Record |
| --- | --- | --- |
| CPU and memory | Statistical analysis, tabular preprocessing, conditional training | Elapsed time, peak memory, completion |
| Integrated GPU | Only supported workloads after pilot profiling | Backend, driver, correctness parity, speedup |
| NPU | Optional compatible inference feasibility | Operators, fallback, latency |
| Storage | Versioned authorized inputs, manifests and outputs | Checksums, capacity and I/O |

## Acceptance criteria
Record hardware, OS, toolchain, package versions, dataset manifest and seeds. Repeat identical approved workloads on independently configured environments; report agreement within prespecified tolerances, failures and execution resource use. Measure wall energy only where metering is available. No speedup or energy-saving claim is made in advance.

All use is proposed for non-commercial academic research under institutional oversight. The faculty lead is the reported institutional recipient. Hardware custody and use remain subject to applicable donation terms and institutional authorization.
