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

.. _kyron_safety_plan:

Kyron Safety Plan
=================

.. document:: Kyron Safety Plan
   :id: doc__kyron_safety_plan
   :status: valid
   :version: 3
   :safety: QM
   :security: YES
   :realizes: wp__module_safety_plan

:note: The module safety plan is maintained continuously during the project. Deviations from
       it are documented in :ref:`kyron_safety_package_deviations`.

Functional Safety Management Context
====================================

This safety plan adds the work products of the Kyron module to the project's
:need:`wp__platform_safety_plan`.

Kyron is developed and released as a **QM** element. It is designed for safety-critical use,
and ASIL B is the long-term target, but the current release makes no ASIL claim. This
includes the safety worker and every other feature designed for safety use: an integrator
must not rely on them to achieve a safety goal.

Kyron implements the executor of the orchestration feature. The platform architecture listed
it as the ASIL_B component ``comp__orch_executor`` of ``mod__orchestrator``. The change request
`eclipse-score/score#3552 <https://github.com/eclipse-score/score/issues/3552>`_ removes that
component from the platform architecture
(`eclipse-score/score#3554 <https://github.com/eclipse-score/score/pull/3554>`_): the executor
is documented here as :need:`mod__kyron`, classified QM. Its requirements derive from the
executor feature requirements of ``feat__orchestration``, which stay in the platform.

Functional Safety Management Scope
==================================

This safety plan covers the Kyron module, :need:`mod__kyron`. The module consists of two SW
components:

* :need:`comp__kyron_runtime`: ``src/kyron`` (engines, scheduler and workers, safety worker,
  I/O driver, TCP/UDP networking, time, channels, futures and ``select!``, iceoryx2 IPC) and
  ``src/kyron-macros`` (the ``#[kyron::main]`` attribute macro).
* :need:`comp__kyron_foundation`: ``src/kyron-foundation`` (containers, synchronisation and
  threading primitives).

``src/kyron-testing``, ``src/kyron-testing-macros``, ``src/logging_tracing`` and
``src/xtask`` are test and development support. They are not part of the released element.

For the later ASIL B qualification, Kyron sets the following targets. They are not claims
about the current state:

* Every ``unsafe`` block, function and implementation carries a ``SAFETY`` justification.
  Today many of them do not.
* The dynamic views of the scheduler and the safety worker are detailed enough for the
  ASIL B safety analyses.

The complexity analysis already reports against both the QM and the ASIL B limits, see the
module verification report.

Functional Safety Management Roles
==================================

.. list-table:: Module roles
   :header-rows: 1

   * - Role
     - Assignee

   * - Safety Manager
     - Volker Häussler

   * - Module Project Manager
     - :need:`rl__project_lead` of the S-CORE project (no module-specific assignment yet)

.. _kyron_safety_tailoring:

Tailoring
=========

In addition to the tailoring of the SW platform project in :need:`wp__platform_safety_plan`,
the following tailoring applies at module level.

Kyron is a QM element in the current release. The work products below support an ASIL claim
only, so they are **deferred until Kyron is qualified for ASIL B**, not dropped. Kyron reaches
ASIL B either by further development of its components with the deferred work products, or by
qualifying the existing software based on a software component classification
(:need:`wp__sw_component_class`). Either route is requested through a new component change
request, agreed with the Safety Manager. This safety plan is then updated first and schedules
each deferred work product.

- Excluded for this module are additionally the following work products (and their related
  requirements):

  - :need:`wp__module_safety_package`: no safety argument is made for a QM release.
  - :need:`wp__fdr_reports` (module safety plan): the safety plan contains no ASIL-related
    activities. It is agreed through the pull request review by the Safety Manager.
  - :need:`wp__fdr_reports` (module safety package): there is no safety package to review.
  - :need:`wp__fdr_reports` (module safety analyses and DFA): there are no safety analyses
    to review.
  - :need:`wp__audit_report`: no functional safety audit is performed without an ASIL claim.
  - :need:`wp__module_safety_manual`: no safety-related use is supported. Integrators get the
    QM assumptions of use (:need:`wp__requirements_comp_aou`).
  - :need:`wp__sw_component_fmea` and :need:`wp__sw_component_dfa` (both components): safety
    analyses analyse safety requirements. QM components have none.
  - :need:`wp__sw_component_class` (both components): Kyron contains software developed
    before its contribution to S-CORE. The classification of pre-existing software is needed
    only to support an ASIL claim.
  - OSS (sub-)component qualification: Kyron uses iceoryx2 as a library. No OSS component is
    qualified for safety while Kyron makes no ASIL claim.

Functional Safety Module Work products
======================================

One set of work products for the module and one set for each component of the module.

Module Work products List
-------------------------

.. list-table:: Module Work products
   :header-rows: 1
   :widths: 25 25 15 35

   * - Work product Id
     - Link to process
     - Process status
     - Link to WP

   * - :need:`wp__module_safety_plan`
     - :need:`gd_guidl__saf_plan_definitions`
     - :ndf:`copy('status', need_id='gd_guidl__saf_plan_definitions')`
     - this document

   * - :need:`wp__module_safety_package`
     - :need:`gd_guidl__saf_package`
     - :ndf:`copy('status', need_id='gd_guidl__saf_package')`
     - tailored, see :ref:`kyron_safety_tailoring`

   * - :need:`wp__fdr_reports` (module safety plan)
     - :need:`gd_chklst__safety_plan`
     - :ndf:`copy('status', need_id='gd_chklst__safety_plan')`
     - tailored, see :ref:`kyron_safety_tailoring`

   * - :need:`wp__fdr_reports` (module safety package)
     - :need:`gd_chklst__safety_package`
     - :ndf:`copy('status', need_id='gd_chklst__safety_package')`
     - tailored, see :ref:`kyron_safety_tailoring`

   * - :need:`wp__fdr_reports` (module safety analyses and DFA)
     - :need:`gd_chklst__safety_analysis`
     - :ndf:`copy('status', need_id='gd_chklst__safety_analysis')`
     - tailored, see :ref:`kyron_safety_tailoring`

   * - :need:`wp__audit_report`
     - performed by external experts
     - n/a
     - tailored, see :ref:`kyron_safety_tailoring`

   * - :need:`wp__module_safety_manual`
     - :need:`gd_temp__safety_manual`
     - :ndf:`copy('status', need_id='gd_temp__safety_manual')`
     - tailored, see :ref:`kyron_safety_tailoring`

   * - :need:`wp__verification_module_ver_report`
     - :need:`gd_temp__mod_ver_report`
     - :ndf:`copy('status', need_id='gd_temp__mod_ver_report')`
     - :need:`mod_vrep__kyron__report`

   * - :need:`wp__module_sw_release_note`
     - :need:`gd_temp__rel_mod_rel_note`
     - :ndf:`copy('status', need_id='gd_temp__rel_mod_rel_note')`
     - :need:`doc__kyron_release_note`

   * - :need:`wp__module_user_manual`
     - :need:`gd_temp__rel_mod_user_manual`
     - :ndf:`copy('status', need_id='gd_temp__rel_mod_user_manual')`
     - :need:`doc__kyron_user_manual`

Component Kyron Runtime Work products List
------------------------------------------

.. list-table:: Component Kyron Runtime Work products
   :header-rows: 1
   :widths: 25 25 15 35

   * - Work product Id
     - Link to process
     - Process status
     - Link to WP

   * - :need:`wp__requirements_comp`
     - :need:`gd_temp__req_comp_req`
     - :ndf:`copy('status', need_id='gd_temp__req_comp_req')`
     - :need:`doc__kyron_runtime_requirements` (executor core, plus minimal requirements for timers, channels, networking, reusable spawn, worker thread parameters and the safety API; I/O and IPC pending)

   * - :need:`wp__requirements_comp_aou`
     - :need:`gd_temp__req_aou_req`
     - :ndf:`copy('status', need_id='gd_temp__req_aou_req')`
     - not created yet

   * - :need:`wp__requirements_inspect`
     - :need:`gd_chklst__req_inspection`
     - :ndf:`copy('status', need_id='gd_chklst__req_inspection')`
     - :need:`doc__kyron_runtime_req_inspection` (placeholder, content not written yet)

   * - :need:`wp__component_arch`
     - :need:`gd_temp__arch_comp`
     - :ndf:`copy('status', need_id='gd_temp__arch_comp')`
     - :need:`doc__kyron_runtime_architecture` (static view, three dynamic views and an interface for each runtime part; requirement links and interface operations for the executor core only)

   * - :need:`wp__sw_arch_verification`
     - :need:`gd_chklst__arch_inspection_checklist`
     - :ndf:`copy('status', need_id='gd_chklst__arch_inspection_checklist')`
     - :need:`doc__kyron_runtime_arc_inspection` (placeholder, content not written yet)

   * - :need:`wp__sw_component_fmea`
     - :need:`gd_temp__comp_saf_fmea`
     - :ndf:`copy('status', need_id='gd_temp__comp_saf_fmea')`
     - tailored, see :ref:`kyron_safety_tailoring`

   * - :need:`wp__sw_component_dfa`
     - :need:`gd_temp__comp_saf_dfa`
     - :ndf:`copy('status', need_id='gd_temp__comp_saf_dfa')`
     - tailored, see :ref:`kyron_safety_tailoring`

   * - :need:`wp__sw_implementation`
     - :need:`gd_guidl__implementation`
     - :ndf:`copy('status', need_id='gd_guidl__implementation')`
     - :need:`doc__kyron_runtime_detailed_design` (placeholder, content not written yet) and the code in ``src/kyron`` and ``src/kyron-macros``

   * - :need:`wp__verification_sw_unit_test`
     - :need:`gd_guidl__verification_guide`
     - :ndf:`copy('status', need_id='gd_guidl__verification_guide')`
     - Rust unit tests in ``src/kyron`` and ``src/kyron-macros`` (not linked to requirements; requirement-based verification is done by the component integration tests)

   * - :need:`wp__sw_implementation_inspection`
     - :need:`gd_chklst__impl_inspection_checklist`
     - :ndf:`copy('status', need_id='gd_chklst__impl_inspection_checklist')`
     - :need:`doc__kyron_runtime_impl_inspection` (placeholder, content not written yet)

   * - :need:`wp__verification_comp_int_test`
     - :need:`gd_guidl__verification_guide`
     - :ndf:`copy('status', need_id='gd_guidl__verification_guide')`
     - component integration tests in ``tests/test_cases`` (executor core tests linked to requirements; further areas pending)

   * - :need:`wp__sw_component_class`
     - :need:`gd_guidl__component_classification`
     - :ndf:`copy('status', need_id='gd_guidl__component_classification')`
     - tailored, see :ref:`kyron_safety_tailoring`

Component Kyron Foundation Work products List
---------------------------------------------

.. list-table:: Component Kyron Foundation Work products
   :header-rows: 1
   :widths: 25 25 15 35

   * - Work product Id
     - Link to process
     - Process status
     - Link to WP

   * - :need:`wp__requirements_comp`
     - :need:`gd_temp__req_comp_req`
     - :ndf:`copy('status', need_id='gd_temp__req_comp_req')`
     - :need:`doc__kyron_foundation_requirements` (no component requirements yet)

   * - :need:`wp__requirements_comp_aou`
     - :need:`gd_temp__req_aou_req`
     - :ndf:`copy('status', need_id='gd_temp__req_aou_req')`
     - not created yet

   * - :need:`wp__requirements_inspect`
     - :need:`gd_chklst__req_inspection`
     - :ndf:`copy('status', need_id='gd_chklst__req_inspection')`
     - :need:`doc__kyron_foundation_req_inspection` (placeholder, content not written yet)

   * - :need:`wp__component_arch`
     - :need:`gd_temp__arch_comp`
     - :ndf:`copy('status', need_id='gd_temp__arch_comp')`
     - :need:`doc__kyron_foundation_architecture` (static view, dynamic view and interface; no requirement links yet)

   * - :need:`wp__sw_arch_verification`
     - :need:`gd_chklst__arch_inspection_checklist`
     - :ndf:`copy('status', need_id='gd_chklst__arch_inspection_checklist')`
     - :need:`doc__kyron_foundation_arc_inspection` (placeholder, content not written yet)

   * - :need:`wp__sw_component_fmea`
     - :need:`gd_temp__comp_saf_fmea`
     - :ndf:`copy('status', need_id='gd_temp__comp_saf_fmea')`
     - tailored, see :ref:`kyron_safety_tailoring`

   * - :need:`wp__sw_component_dfa`
     - :need:`gd_temp__comp_saf_dfa`
     - :ndf:`copy('status', need_id='gd_temp__comp_saf_dfa')`
     - tailored, see :ref:`kyron_safety_tailoring`

   * - :need:`wp__sw_implementation`
     - :need:`gd_guidl__implementation`
     - :ndf:`copy('status', need_id='gd_guidl__implementation')`
     - :need:`doc__kyron_foundation_detailed_design` (placeholder, content not written yet) and the code in ``src/kyron-foundation``

   * - :need:`wp__verification_sw_unit_test`
     - :need:`gd_guidl__verification_guide`
     - :ndf:`copy('status', need_id='gd_guidl__verification_guide')`
     - Rust unit tests in ``src/kyron-foundation`` (not yet linked to requirements)

   * - :need:`wp__sw_implementation_inspection`
     - :need:`gd_chklst__impl_inspection_checklist`
     - :ndf:`copy('status', need_id='gd_chklst__impl_inspection_checklist')`
     - :need:`doc__kyron_foundation_impl_inspection` (placeholder, content not written yet)

   * - :need:`wp__verification_comp_int_test`
     - :need:`gd_guidl__verification_guide`
     - :ndf:`copy('status', need_id='gd_guidl__verification_guide')`
     - component integration tests in ``tests/test_cases`` (not yet linked to requirements)

   * - :need:`wp__sw_component_class`
     - :need:`gd_guidl__component_classification`
     - :ndf:`copy('status', need_id='gd_guidl__component_classification')`
     - tailored, see :ref:`kyron_safety_tailoring`

OSS (sub-)component qualification plan
--------------------------------------

Not planned for the current release. See :ref:`kyron_safety_tailoring`.

Link to project planning
------------------------

* `eclipse-score/score#2445 <https://github.com/eclipse-score/score/issues/2445>`_:
  Kyron – S-CORE Release v1.0
* `eclipse-score/score#2029 <https://github.com/eclipse-score/score/issues/2029>`_:
  Kyron shall close the requirements gap

Module Safety Package
=====================

The module safety package (:need:`wp__module_safety_package`) is tailored for the current
release. The status of the documents and work products that are planned is listed below.

Module Documents Status
-----------------------

.. needtable::
   :filter: docname is not None and docname.startswith("module/")
   :style: table
   :types: document
   :columns: id;status;safety;security
   :colwidths: 40,20,20,20
   :sort: id

Component Documents Status
--------------------------

.. needtable::
   :filter: docname is not None and docname.startswith("components/")
   :style: table
   :types: document
   :columns: id;status;safety;security
   :colwidths: 40,20,20,20
   :sort: id

Component Kyron Runtime Requirements Status
-------------------------------------------

.. needtable::
   :filter: docname is not None and "components/kyron_runtime/requirements/" in docname
   :style: table
   :types: comp_req
   :columns: id;status;safety;tags
   :colwidths: 40,20,20,20
   :sort: id

Component Kyron Runtime AoU Status
----------------------------------

.. needtable::
   :filter: docname is not None and "components/kyron_runtime/safety_analysis/" in docname
   :style: table
   :types: aou_req
   :columns: id;status;safety;tags
   :colwidths: 40,20,20,20
   :sort: id

Component Kyron Runtime Architecture Status
-------------------------------------------

.. needtable::
   :filter: docname is not None and "components/kyron_runtime/architecture/" in docname
   :style: table
   :types: comp_arc_sta; comp_arc_dyn
   :columns: id;status;safety;tags
   :colwidths: 40,20,20,20
   :sort: id

Component Kyron Foundation Requirements Status
----------------------------------------------

.. needtable::
   :filter: docname is not None and "components/kyron_foundation/requirements/" in docname
   :style: table
   :types: comp_req
   :columns: id;status;safety;tags
   :colwidths: 40,20,20,20
   :sort: id

Component Kyron Foundation AoU Status
-------------------------------------

.. needtable::
   :filter: docname is not None and "components/kyron_foundation/safety_analysis/" in docname
   :style: table
   :types: aou_req
   :columns: id;status;safety;tags
   :colwidths: 40,20,20,20
   :sort: id

Component Kyron Foundation Architecture Status
----------------------------------------------

.. needtable::
   :filter: docname is not None and "components/kyron_foundation/architecture/" in docname
   :style: table
   :types: comp_arc_sta; comp_arc_dyn
   :columns: id;status;safety;tags
   :colwidths: 40,20,20,20
   :sort: id

.. _kyron_safety_package_deviations:

Deviations from Module Safety Plan
----------------------------------

* **Component requirements without a parent feature requirement.** Some
  :need:`comp__kyron_runtime` requirements (worker thread parameters, reusable spawn, TCP, UDP,
  safety API and safety worker error handling) have no ``derived_from`` link, which
  :need:`gd_req__req_linkage` requires. The platform has no feature requirement for these areas
  yet. They are listed in :ref:`kyron_runtime_reqs_without_parent` and are linked when the
  platform adds parents
  (`eclipse-score/score#2029 <https://github.com/eclipse-score/score/issues/2029>`_).
