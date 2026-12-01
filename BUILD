# *******************************************************************************
# Copyright (c) 2025 Contributors to the Eclipse Foundation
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
load("@score_docs_as_code//:docs.bzl", "docs")
load("@score_sbom//:defs.bzl", "sbom")
load("@score_tooling//:defs.bzl", "copyright_checker", "dash_license_checker", "setup_starpls")
load("@score_tooling//third_party/format:macros.bzl", "use_format_targets")
load("//:project_config.bzl", "PROJECT_CONFIG")

setup_starpls(
    name = "starpls_server",
    visibility = ["//visibility:public"],
)

copyright_checker(
    name = "copyright",
    srcs = [
        ".github",
        "BUILD",
        "MODULE.bazel",
        "docs",
        "internal_docs",
        "project_config.bzl",
        "scripts",
        "src",
        "tests",
        "virtualization",
    ],
    config = "@score_tooling//cr_checker/resources:config",
    exclusion = "//:cr_checker_exclusion",
    template = "@score_tooling//cr_checker/resources:templates",
    visibility = ["//visibility:public"],
)

# Needed for Dash tool to check python dependency licenses.
# This is a workaround to filter out local packages from the Cargo.lock file.
# The tool is intended for third-party content.
genrule(
    name = "filtered_cargo_lock",
    srcs = ["Cargo.lock"],
    outs = ["Cargo.lock.filtered"],
    cmd = """
    awk '
    BEGIN { skip = 0; data = "" }
    /^\\[\\[package\\]\\]/ {
        if (data != "" && !skip) print data;
        skip = 1;
        data = $$0;
        next;
    }
    data != "" { data = data "\\n" $$0 }
    # any package that has a "source = " line will not be skipped.
    /^source = / { skip = 0 }
    END { if (data != "" && !skip) print data }
    ' $(location Cargo.lock) > $@
    """,
)

dash_license_checker(
    src = ":filtered_cargo_lock",
    file_type = "",  # let it auto-detect based on project_config
    project_config = PROJECT_CONFIG,
    visibility = ["//visibility:public"],
)

# Add target for formatting checks
use_format_targets()

exports_files([
    "MODULE.bazel",
    "pyproject.toml",
])

# Creates all documentation targets:
# - `:docs` for building documentation at build-time
docs(
    bundles = [
        {
            "bundle": "//src/kyron:docs",
            "mount_at": "components/kyron_runtime",
        },
        {
            "bundle": "//src/kyron-foundation:docs",
            "mount_at": "components/kyron_foundation",
        },
    ],
    external_needs = [
        "@score_platform//:needs_json_file",
        "@score_process_description//:needs_json_file",
    ],
    project = "S-CORE Kyron",
    project_url = "https://eclipse-score.github.io/kyron/",
    source_dir = "docs",
    test_sources = ["tests/test_cases"],
)

# Product SBOM (SPDX 2.3 + CycloneDX 1.6) of the released crates.
# Rust crate licenses and suppliers come from the crates.io API (network access at build time).
sbom(
    name = "sbom_product",
    component_name = "score_kyron",
    module_lockfiles = [":MODULE.bazel.lock"],
    targets = [
        "//src/kyron:libkyron",
        "//src/kyron-foundation:libkyron_foundation",
        "//src/kyron-macros:runtime_macros",
    ],
    visibility = ["//visibility:public"],
)

# Test suites
test_suite(
    name = "unit_tests",
    testonly = True,
    tests = [
        "//src/kyron:tests",
        "//src/kyron-foundation:tests",
        "//src/kyron-testing:tests",
    ],
)

test_suite(
    name = "cit_tests",
    testonly = True,
    tests = [
        "//tests/test_cases:cit",
    ],
)

test_suite(
    name = "miri_tests",
    testonly = True,
    tests = [
        "//src/kyron:tests_miri",
        "//src/kyron-foundation:tests_miri",
        "//src/kyron-testing:tests_miri",
    ],
)
