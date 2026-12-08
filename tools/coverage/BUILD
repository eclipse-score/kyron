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

load("@score_coverage//:defs.bzl", "score_coverage_reporter", "score_coverage_scope")

# Coverage scope: ALL production Rust crates of the kyron runtime, listed
# explicitly (the same surface the legacy rust_coverage_report measured).
# testonly targets (libkyron_mocked) and the xtask dev tool are out.
# When a crate is added under //src/..., add it here - otherwise its files
# are silently absent from the coverage report (no 0% baseline).
# The released element (docs/module/safety_mgt/module_safety_plan.rst):
# kyron, kyron-foundation and kyron-macros. Test and development support
# (kyron-testing, kyron-testing-macros, logging_tracing and kyron's own
# src/testing, see //src/kyron:libkyron) is not in scope.
score_coverage_scope(
    name = "coverage_scope",
    testonly = True,
    visibility = ["//visibility:private"],
    deps = [
        "//src/kyron:libkyron",
        "//src/kyron-foundation:libkyron_foundation",
        "//src/kyron-macros:runtime_macros",
    ],
)

score_coverage_reporter(
    name = "reporter_wrapper",
    testonly = True,
    coverage_scope = ":coverage_scope",
    llvm_cov = "@llvm_toolchain//:llvm-cov",
    llvm_cxxfilt = "@llvm_toolchain_llvm//:bin/llvm-cxxfilt",
    llvm_profdata = "@llvm_toolchain//:llvm-profdata",
    visibility = ["//visibility:public"],
)
