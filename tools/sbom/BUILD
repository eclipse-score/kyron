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
load("@score_sbom//:defs.bzl", "sbom")

# Product SBOM (SPDX 2.3 + CycloneDX 1.6) of the released crates, built via //:sbom_product.
# Rust crate licenses and suppliers come from the crates.io API (network access at build time).
# score_sbom is a dev dependency, so this target is only available when Kyron is the root module.
sbom(
    name = "sbom_product",
    component_name = "score_kyron",
    module_lockfiles = ["//:MODULE.bazel.lock"],
    targets = [
        "//src/kyron:libkyron",
        "//src/kyron-foundation:libkyron_foundation",
        "//src/kyron-macros:runtime_macros",
    ],
    visibility = ["//visibility:public"],
)
