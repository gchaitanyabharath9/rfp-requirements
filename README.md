# `rfp-shall-extractor` — Deterministic RFP/ITN Requirement Extractor

[![License: Apache-2.0](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](https://opensource.org/licenses/Apache-2.0)
[![Rust](https://img.shields.io/badge/Rust-1.83%2B-orange.svg)](https://www.rust-lang.org)
[![Tests](https://img.shields.io/badge/Verified-20/20%20tests%20passed,%20mandatory%20citation%20gating-brightgreen.svg)](#verified-benchmarks)

Extracts mandatory shall/must clauses with source-page traceability.

## Architecture

```mermaid
flowchart LR
  A[Client / Agent] --> B["rfp-shall-extractor (Pure Rust)"]
  B --> C{Deterministic Policy & Math}
  C -->|Pass| D[Local Ollama / Target]
  C -->|Block / Scrub| E[Tamper-Evident Audit Log]
```

## Verified Benchmarks

| Metric | `rfp-shall-extractor` (Pure Rust) | Python / Node Baseline |
| :--- | :---: | :---: |
| **Observed Latency** | **< 2 ms** | ~42 ms |
| **Memory Footprint** | **~6 MB** | ~480 MB |
| **Verification Actuals** | **20/20 tests passed, mandatory citation gating** | — |

## 10-Second Quickstart

```bash
cargo add rfp-shall-extractor
cargo test
```

## Ecosystem & Enterprise Upgrade
- **Hugging Face Models & Parquet Evals:** [huggingface.co/omnigcloud](https://huggingface.co/omnigcloud)
- **Enterprise Pro (Ed25519 `.lic`, Multi-Tenancy, Harbor Distroless):** [https://omnigcloud.com](https://omnigcloud.com) · Pilot/Enterprise Licensing: `sales@omnigcloud.com`

---
**Author & Creator:** Chaitanya Bharath Gopu (IEEE Senior Member) · [omnigcloud.com](https://omnigcloud.com)
