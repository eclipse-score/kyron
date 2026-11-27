..
   # *******************************************************************************
   # Copyright (c) 2024 Contributors to the Eclipse Foundation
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

.. _kyron_documentation:

Kyron
=====

This documentation describes **Kyron**, an async runtime for Rust designed for functional
safety.

.. contents:: Table of Contents
   :depth: 2
   :local:

Overview
--------

Kyron is an ``async/await`` runtime for Rust, built with Bazel and Cargo. Its configurable
execution engines give fine-grained control over scheduling, thread management and
workload isolation.

Requirements
------------

The feature requirements of the orchestration executor are maintained in the
`S-CORE platform <https://eclipse-score.github.io/score/main/features/index.html>`_.
Kyron does not document component requirements yet.

Quick Start
-----------

To build the module for the host platform:

.. code-block:: bash

   bazel build //src/...

To build the module for QNX8:

.. code-block:: bash

   ./scripts/build_qnx8.sh

To run the unit tests:

.. code-block:: bash

   bazel test //:unit_tests

To run the component integration tests:

.. code-block:: bash

   ./scripts/run_component_tests.sh
