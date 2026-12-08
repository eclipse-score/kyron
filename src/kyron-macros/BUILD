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
load("@rules_rust//rust:defs.bzl", "rust_proc_macro", "rust_test")

rust_proc_macro(
    name = "runtime_macros",
    srcs = glob(["src/**/*.rs"]),
    crate_name = "kyron_macros",
    edition = "2021",
    visibility = ["//visibility:public"],
    deps = [
        "@score_crates//:proc_macro2",
        "@score_crates//:quote",
        "@score_crates//:syn",
    ],
)

# Unit tests of the expansion (expand_main). A procedural macro runs on the build
# host, so its tests do too: QNX builds skip them.
rust_test(
    name = "tests",
    crate = ":runtime_macros",
    target_compatible_with = ["@platforms//os:linux"],
)
