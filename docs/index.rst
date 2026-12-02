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

.. toctree::
   :maxdepth: 1
   :hidden:

   module/index
   components/index
   verification_report/module_verification_report

Overview
--------

Kyron is an ``async/await`` runtime for Rust, built with Bazel and Cargo. Its configurable
execution engines give fine-grained control over scheduling, thread management and
workload isolation.

Safety Classification
---------------------

Kyron is designed for safety-critical use, with ASIL B as the long-term target. Its current
classification in the S-CORE release is **QM**: Kyron makes no ASIL claim yet, and that
includes the safety worker. The classification, the tailoring of the safety work products
and the conditions that re-activate them are documented in :ref:`kyron_safety_plan`. The
security work products are planned in :ref:`kyron_security_plan`.

Module Documentation
--------------------

The module view, the manuals, the release note and the safety and security management
documents are described in :ref:`kyron_module`.

.. needtable::
   :filter: docname is not None and docname.startswith("module/")
   :style: table
   :types: document
   :columns: title;id;safety;security;status
   :colwidths: 25,35,15,15,15
   :sort: title

Component Documentation
-----------------------

Requirements, architecture, detailed design and the safety and security analyses are
documented per component in :ref:`kyron_components`.

.. needtable::
   :filter: docname is not None and docname.startswith("components/")
   :style: table
   :types: document
   :columns: title;id;safety;security;status
   :colwidths: 25,35,15,15,15
   :sort: title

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
