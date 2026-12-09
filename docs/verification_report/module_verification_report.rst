..
   # *******************************************************************************
   # Copyright (c) 2026 Contributors to the Eclipse Foundation
   #
   # See the NOTICE file(s) distributed with this work for additional
   # information regarding copyright ownership.
   #
   # This program and the accompanying materials are made available under the
   # terms of the Apache License Version 2.0 which is available at
   # https://www.apache.org/licenses/LICENSE-2.0
   #
   # SPDX-License-Identifier: Apache-2.0
   # *******************************************************************************

.. _kyron_verification_report:

Kyron Module Verification Report
================================

.. mod_ver_report:: Kyron Module Verification Report
   :id: mod_vrep__kyron__report
   :status: valid
   :version: 1
   :safety: QM
   :security: YES
   :verification_method: test_and_inspection
   :applies_to_module_version: v1.0
   :realizes: wp__verification_module_ver_report
   :belongs_to: mod__kyron[version==1]
   :post_template: module_verification_report

   Verification report of the Kyron module. The requirement and architecture
   traceability, the linked tests and the structural coverage below are generated from the
   documentation build. The sections after them describe the verification methods and where
   the results of each run and each release are kept.

Verification Methods
--------------------

.. list-table::
   :header-rows: 1
   :widths: 20 30 30 20

   * - Method
     - Tool
     - CI workflow
     - Result handling
   * - Build for all supported targets
     - Bazel: Linux x86_64 (Ferrocene), QNX 8 x86_64 and aarch64
     - ``build.yml``, ``build_qnx8.yml``
     - must pass
   * - Unit tests
     - Rust ``#[test]`` (Bazel ``//:unit_tests``, Cargo); on QNX 8 x86_64 and aarch64 the same
       tests in a QEMU microVM (``rust_test_qnx``, ``score_qnx_unit_tests``)
     - ``tests.yml``, ``cargo_required.yml``, ``build_qnx8.yml``
     - must pass
   * - Component integration tests
     - pytest scenarios in ``tests/test_cases``, driving Rust test scenarios
     - ``component_integration_tests_bazel.yml``
     - must pass; results are linked to the requirements in this report
   * - Concurrency and undefined-behaviour checks
     - Loom (atomics), Miri
     - ``cargo_required.yml``
     - must pass; skipped on draft pull requests. Miri skips four multi-threaded queue tests,
       which are listed in its report
   * - Structural coverage
     - LLVM source-based coverage (``@score_coverage``), lines and branches
     - ``rust_coverage.yml`` (gate), ``coverage_report.yml`` (archive for documentation and
       release)
     - line coverage gate of 86 %, with justifications in
       ``tools/coverage/coverage_justifications.yaml``
   * - Static code analysis
     - clippy (``-D warnings``), rustfmt
     - ``lint_fmt_clippy.yml`` (gate), ``static_analysis_report.yml`` (report)
     - must pass
   * - Complexity analysis
     - lizard, with the limits below
     - ``static_analysis_report.yml``
     - reported, not gated
   * - Vulnerability scan
     - cargo-audit (RustSec) on ``Cargo.lock``; osv-scanner on the product SBOM
     - ``vulnerability_scan.yml``
     - fails on a known vulnerability

Complexity Analysis
-------------------

The complexity analysis follows :need:`gd_req__impl_complexity_analysis`. Exceedances of the
following limits are reported for both safety levels:

.. list-table::
   :header-rows: 1
   :widths: 40 15 15 30

   * - Measure
     - ASIL B
     - QM
     - Measured by
   * - Lines of code per function
     - 100
     - 200
     - lizard
   * - Lines of code per file
     - 2000
     - 4000
     - ``tools/complexity/complexity_report.py``
   * - Cyclomatic complexity per function
     - 10
     - 20
     - lizard
   * - Number of parameters per function
     - 5
     - 7
     - lizard
   * - Number of public interfaces per component
     - 3
     - 10
     - not measured yet

The analysis covers ``src/kyron``, ``src/kyron-foundation`` and ``src/kyron-macros``. It
includes the unit tests that are part of these source files.

Results
-------

* **Pull requests and main:** each workflow writes its results to the summary of its CI run
  and uploads them as a workflow artifact.
* **Releases:** ``release.yml`` verifies the head of the release branch (``main`` by
  default) to be released. The QNX 8
  build and unit tests, the Cargo tests, Miri, Loom, the component integration tests, the
  documentation build, the static analysis and the vulnerability scan must pass. Only then does it create
  the tag and a draft release with the evidence as assets: the coverage archive (including
  the unit test results), the component integration test results, the Miri report, the static
  analysis report (clippy and complexity), the vulnerability scan results, the product SBOM
  (SPDX 2.3 and CycloneDX 1.6, ``//:sbom_product``), the documentation and SHA256 checksums.
  A maintainer reviews and publishes the draft.

Known Limitations
-----------------

* The Rust unit tests are not linked to requirements. Requirement-based verification is done
  by the component integration tests.
* The number of public interfaces per component is not measured yet.
* Ignored vulnerability advisories are listed with their justification in
  ``.cargo/audit.toml`` (cargo-audit) and ``osv-scanner.toml`` (SBOM scan). The SBOM scan
  ignores expire, so the scan fails again unless the justification is renewed.
* The iceoryx2 crates are built from the ``score_crates`` git source. Their package URLs in
  the SBOM point to crates.io, so the SBOM scan cannot match advisories for them.
