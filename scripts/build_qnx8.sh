#!/usr/bin/env bash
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
echo "Pass the BAZEL targets as arguments, e.g.: //src/... "

# Exit immediately if any command fails
set -e


# QNX SDP 8.0.5 is a private GitHub release asset (eclipse-score/qnx_sdp_pkg). Its download
# needs a GitHub token with read access: SCORE_GITHUB_TOKEN, GITHUB_TOKEN or GH_TOKEN, or a
# netrc entry for api.github.com or github.com.
if [[ -z "${SCORE_GITHUB_TOKEN}${GITHUB_TOKEN}${GH_TOKEN}" ]] \
  && ! grep -qsE 'machine +(api\.)?github\.com' "${NETRC:-$HOME/.netrc}"; then
  echo "Error: set SCORE_GITHUB_TOKEN, GITHUB_TOKEN or GH_TOKEN, or add a github.com entry to ~/.netrc."
  echo "The token needs read access to eclipse-score/qnx_sdp_pkg."
  exit 1
fi

# The QNX tools need a license at the default path of the toolchain.
if [[ ! -d /opt/score_qnx/license/licenses ]]; then
  echo "Warning: no QNX license found at /opt/score_qnx/license/licenses; compiling with qcc will fail."
fi

# Use default argument //src/... if none provided
if [ $# -eq 0 ]; then
  set -- //src/...
fi

bazel build --config=build_qnx8 --credential_helper=*.qnx.com=%workspace%/scripts/internal/qnx_creds.py "$@"
