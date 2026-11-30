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

.. _kyron_security_plan:

Kyron Security Plan
===================

.. document:: Kyron Security Plan
   :id: doc__kyron_security_plan
   :status: valid
   :version: 1
   :safety: QM
   :security: YES
   :realizes: wp__module_security_plan

Security Management Context
===========================

This security plan adds the work products of the Kyron module, needed for ISO SAE 21434
conformity, to the process security management guidance.

Kyron is security relevant: it provides TCP and UDP networking and iceoryx2-based
inter-process communication. Its functional safety classification (QM in the current release)
does not relax any security work product.

Security Management Scope
=========================

This security plan covers the Kyron module, :need:`mod__kyron`, with its components
:need:`comp__kyron_runtime` (``src/kyron``, ``src/kyron-macros``) and
:need:`comp__kyron_foundation` (``src/kyron-foundation``). The module is developed and
qualified as a Component Out-of-Context (OoC).

Security Management Roles
=========================

.. list-table:: Module roles
   :header-rows: 1

   * - Role
     - Assignee

   * - Security Manager
     - :need:`rl__security_manager` of the S-CORE project (no module-specific assignment yet)

   * - Project Manager
     - Naveen Mohanan

Tailoring
=========

No additional tailoring at module level. Every security work product in the process security
management guidance is planned for Kyron. The formal security reviews
(:need:`wp__fdr_reports_security`) follow the process-level status of
:need:`wf__p_formal_security_rv`.

Component Out-of-Context Assumptions
====================================

Kyron is developed and qualified as a Component Out-of-Context. The following assumptions on
its intended use, context and external interfaces are the basis for its cybersecurity
requirements. They are validated when Kyron is integrated into an item or a higher-level
component:

- Kyron is a library linked into an application process. It runs with the privileges of that
  process and provides no isolation between tasks of the same process.
- The operating system (Linux, QNX 8) is trusted and provides process memory protection.
- Kyron opens network sockets only on request of the application. Kyron provides no
  authentication or encryption. Exposure to untrusted networks, authentication and
  encryption are the responsibility of the integrator.
- iceoryx2 IPC uses shared memory between processes on the same host. Every process with
  access to an iceoryx2 service is trusted. The integrator restricts that access with
  operating system permissions.

Off-the-Shelf / OSS Component Qualification
===========================================

Kyron integrates the following OSS components. Their cybersecurity-relevant documentation is
gathered and analysed to determine whether the allocated cybersecurity requirements can be
fulfilled:

- iceoryx2 (Eclipse iceoryx; used through the revision pinned by ``score_crates``) -
  actively maintained Eclipse project, used for IPC and as base library of
  ``kyron-foundation`` - qualification not started.
- libc (rust-lang) - actively maintained, bindings to the operating system C library -
  qualification not started.
- proc-macro2, quote and syn - build-time only, used by ``kyron-macros`` - qualification not
  started.

Gaps in the existing documentation and the activities to close them are identified as part
of :need:`wp__sw_component_security_analysis`.

Cybersecurity Assessment Decision
=================================

- Decision: YES
- Rationale: Kyron exposes TCP/UDP networking and iceoryx2 IPC to its integrators, so it is
  part of the attack surface of every item that uses these interfaces.
- Responsible assessor, independent from the development team: not assigned yet. Tracked in
  `eclipse-score/score#2445 <https://github.com/eclipse-score/score/issues/2445>`_.

Vulnerability Monitoring and Management
=======================================

For this module, the following is defined for the continual cybersecurity activities after
release:

- Sources monitored for new cybersecurity information: the RustSec advisory database for the
  Rust dependencies, and the security advisories of eclipse-iceoryx/iceoryx2.
- SBOM generation: :need:`wp__sw_module_sbom` is generated with the S-CORE platform SBOM
  tooling. Not set up yet.
- Vulnerability scan cadence: on every release. No automated scan runs in CI yet.
- Triage and remediation responsible: the Kyron committers.
- Escalation to the cybersecurity incident response process: the Eclipse Foundation
  vulnerability reporting process (https://www.eclipse.org/security/).

Security Module Work Products
=============================

One set of work products for the module and one set for each component of the module.

.. list-table:: Module Work Products
   :header-rows: 1
   :widths: 20 20 10 10 30 10

   * - Work Product Id
     - Link to process
     - Process status
     - Link to issue
     - Link to WP
     - WP status

   * - :need:`wp__module_security_plan`
     - :need:`gd_guidl__security_plan_definitions`
     - :ndf:`copy('status', need_id='gd_guidl__security_plan_definitions')`
     - none yet
     - this document
     - :ndf:`copy('status', need_id='doc__kyron_security_plan')`

   * - :need:`wp__module_security_package`
     - :need:`gd_guidl__security_package`
     - :ndf:`copy('status', need_id='gd_guidl__security_package')`
     - none yet
     - not created yet
     - n/a

   * - :need:`wp__fdr_reports_security` (module security plan)
     - :need:`gd_chklst__security_plan`
     - :ndf:`copy('status', need_id='gd_chklst__security_plan')`
     - none yet
     - :need:`doc__kyron_security_plan_fdr` (placeholder, content not written yet)
     - :ndf:`copy('status', need_id='doc__kyron_security_plan_fdr')`

   * - :need:`wp__fdr_reports_security` (module security package)
     - :need:`gd_chklst__security_package`
     - :ndf:`copy('status', need_id='gd_chklst__security_package')`
     - none yet
     - :need:`doc__kyron_sec_pkg_fdr` (placeholder, content not written yet)
     - :ndf:`copy('status', need_id='doc__kyron_sec_pkg_fdr')`

   * - :need:`wp__fdr_reports_security` (module security analyses)
     - security analysis FDR not yet defined by the process
     - n/a
     - none yet
     - not created yet
     - n/a

   * - :need:`wp__audit_report_security`
     - performed by external experts
     - n/a
     - none yet
     - not created yet
     - n/a

   * - :need:`wp__module_security_manual`
     - :need:`gd_temp__module_security_manual`
     - :ndf:`copy('status', need_id='gd_temp__module_security_manual')`
     - none yet
     - :need:`doc__kyron_security_manual` (placeholder, content not written yet)
     - :ndf:`copy('status', need_id='doc__kyron_security_manual')`

   * - :need:`wp__verification_module_ver_report`
     - :need:`gd_temp__mod_ver_report`
     - :ndf:`copy('status', need_id='gd_temp__mod_ver_report')`
     - none yet
     - :need:`doc__kyron_verification_report` (placeholder, content not written yet)
     - :ndf:`copy('status', need_id='doc__kyron_verification_report')`

   * - :need:`wp__module_sw_release_note`
     - :need:`gd_temp__rel_mod_rel_note`
     - :ndf:`copy('status', need_id='gd_temp__rel_mod_rel_note')`
     - none yet
     - :need:`doc__kyron_release_note` (placeholder, content not written yet)
     - :ndf:`copy('status', need_id='doc__kyron_release_note')`

   * - :need:`wp__module_user_manual`
     - :need:`gd_temp__rel_mod_user_manual`
     - :ndf:`copy('status', need_id='gd_temp__rel_mod_user_manual')`
     - none yet
     - :need:`doc__kyron_user_manual` (placeholder, content not written yet)
     - :ndf:`copy('status', need_id='doc__kyron_user_manual')`

   * - :need:`wp__sw_module_sbom`
     - :need:`gd_guidl__security_plan_definitions`
     - :ndf:`copy('status', need_id='gd_guidl__security_plan_definitions')`
     - none yet
     - not created yet
     - n/a

.. list-table:: Component Kyron Runtime Work Products
   :header-rows: 1
   :widths: 20 20 10 10 30 10

   * - Work Product Id
     - Link to process
     - Process status
     - Link to issue
     - Link to WP
     - WP status

   * - :need:`wp__requirements_comp`
     - :need:`gd_temp__req_comp_req`
     - :ndf:`copy('status', need_id='gd_temp__req_comp_req')`
     - none yet
     - :need:`doc__kyron_runtime_requirements` (no component requirements yet)
     - :ndf:`copy('status', need_id='doc__kyron_runtime_requirements')`

   * - :need:`wp__requirements_comp_aou`
     - :need:`gd_temp__req_aou_req`
     - :ndf:`copy('status', need_id='gd_temp__req_aou_req')`
     - none yet
     - :need:`doc__kyron_runtime_security_aou` (placeholder, content not written yet)
     - :ndf:`copy('status', need_id='doc__kyron_runtime_security_aou')`

   * - :need:`wp__requirements_inspect`
     - :need:`gd_chklst__req_inspection`
     - :ndf:`copy('status', need_id='gd_chklst__req_inspection')`
     - n/a
     - :need:`doc__kyron_runtime_req_inspection` (placeholder, content not written yet)
     - :ndf:`copy('status', need_id='doc__kyron_runtime_req_inspection')`

   * - :need:`wp__component_arch`
     - :need:`gd_temp__arch_comp`
     - :ndf:`copy('status', need_id='gd_temp__arch_comp')`
     - none yet
     - :need:`doc__kyron_runtime_architecture` (component need only, no static view yet)
     - :ndf:`copy('status', need_id='doc__kyron_runtime_architecture')`

   * - :need:`wp__sw_component_security_analysis`
     - process link not yet defined
     - n/a
     - none yet
     - :need:`doc__kyron_runtime_security_analysis` (placeholder, content not written yet)
     - :ndf:`copy('status', need_id='doc__kyron_runtime_security_analysis')`

   * - :need:`wp__sw_arch_verification`
     - :need:`gd_chklst__arch_inspection_checklist`
     - :ndf:`copy('status', need_id='gd_chklst__arch_inspection_checklist')`
     - none yet
     - :need:`doc__kyron_runtime_arc_inspection` (placeholder, content not written yet)
     - :ndf:`copy('status', need_id='doc__kyron_runtime_arc_inspection')`

   * - :need:`wp__sw_implementation`
     - :need:`gd_guidl__implementation`
     - :ndf:`copy('status', need_id='gd_guidl__implementation')`
     - none yet
     - :need:`doc__kyron_runtime_detailed_design` (placeholder, content not written yet) and the code in ``src/kyron`` and ``src/kyron-macros``
     - :ndf:`copy('status', need_id='doc__kyron_runtime_detailed_design')`

   * - :need:`wp__verification_sw_unit_test`
     - :need:`gd_guidl__verification_guide`
     - :ndf:`copy('status', need_id='gd_guidl__verification_guide')`
     - none yet
     - Rust unit tests in ``src/kyron`` and ``src/kyron-macros`` (not yet linked to requirements)
     - n/a

   * - :need:`wp__sw_implementation_inspection`
     - :need:`gd_chklst__impl_inspection_checklist`
     - :ndf:`copy('status', need_id='gd_chklst__impl_inspection_checklist')`
     - none yet
     - :need:`doc__kyron_runtime_impl_inspection` (placeholder, content not written yet)
     - :ndf:`copy('status', need_id='doc__kyron_runtime_impl_inspection')`

   * - :need:`wp__verification_comp_int_test`
     - :need:`gd_guidl__verification_guide`
     - :ndf:`copy('status', need_id='gd_guidl__verification_guide')`
     - none yet
     - component integration tests in ``tests/test_cases`` (not yet linked to requirements)
     - n/a

.. list-table:: Component Kyron Foundation Work Products
   :header-rows: 1
   :widths: 20 20 10 10 30 10

   * - Work Product Id
     - Link to process
     - Process status
     - Link to issue
     - Link to WP
     - WP status

   * - :need:`wp__requirements_comp`
     - :need:`gd_temp__req_comp_req`
     - :ndf:`copy('status', need_id='gd_temp__req_comp_req')`
     - none yet
     - :need:`doc__kyron_foundation_requirements` (no component requirements yet)
     - :ndf:`copy('status', need_id='doc__kyron_foundation_requirements')`

   * - :need:`wp__requirements_comp_aou`
     - :need:`gd_temp__req_aou_req`
     - :ndf:`copy('status', need_id='gd_temp__req_aou_req')`
     - none yet
     - :need:`doc__kyron_foundation_security_aou` (placeholder, content not written yet)
     - :ndf:`copy('status', need_id='doc__kyron_foundation_security_aou')`

   * - :need:`wp__requirements_inspect`
     - :need:`gd_chklst__req_inspection`
     - :ndf:`copy('status', need_id='gd_chklst__req_inspection')`
     - n/a
     - :need:`doc__kyron_foundation_req_inspection` (placeholder, content not written yet)
     - :ndf:`copy('status', need_id='doc__kyron_foundation_req_inspection')`

   * - :need:`wp__component_arch`
     - :need:`gd_temp__arch_comp`
     - :ndf:`copy('status', need_id='gd_temp__arch_comp')`
     - none yet
     - :need:`doc__kyron_foundation_architecture` (component need only, no static view yet)
     - :ndf:`copy('status', need_id='doc__kyron_foundation_architecture')`

   * - :need:`wp__sw_component_security_analysis`
     - process link not yet defined
     - n/a
     - none yet
     - :need:`doc__kyron_foundation_security_analysis` (placeholder, content not written yet)
     - :ndf:`copy('status', need_id='doc__kyron_foundation_security_analysis')`

   * - :need:`wp__sw_arch_verification`
     - :need:`gd_chklst__arch_inspection_checklist`
     - :ndf:`copy('status', need_id='gd_chklst__arch_inspection_checklist')`
     - none yet
     - :need:`doc__kyron_foundation_arc_inspection` (placeholder, content not written yet)
     - :ndf:`copy('status', need_id='doc__kyron_foundation_arc_inspection')`

   * - :need:`wp__sw_implementation`
     - :need:`gd_guidl__implementation`
     - :ndf:`copy('status', need_id='gd_guidl__implementation')`
     - none yet
     - :need:`doc__kyron_foundation_detailed_design` (placeholder, content not written yet) and the code in ``src/kyron-foundation``
     - :ndf:`copy('status', need_id='doc__kyron_foundation_detailed_design')`

   * - :need:`wp__verification_sw_unit_test`
     - :need:`gd_guidl__verification_guide`
     - :ndf:`copy('status', need_id='gd_guidl__verification_guide')`
     - none yet
     - Rust unit tests in ``src/kyron-foundation`` (not yet linked to requirements)
     - n/a

   * - :need:`wp__sw_implementation_inspection`
     - :need:`gd_chklst__impl_inspection_checklist`
     - :ndf:`copy('status', need_id='gd_chklst__impl_inspection_checklist')`
     - none yet
     - :need:`doc__kyron_foundation_impl_inspection` (placeholder, content not written yet)
     - :ndf:`copy('status', need_id='doc__kyron_foundation_impl_inspection')`

   * - :need:`wp__verification_comp_int_test`
     - :need:`gd_guidl__verification_guide`
     - :ndf:`copy('status', need_id='gd_guidl__verification_guide')`
     - none yet
     - component integration tests in ``tests/test_cases`` (not yet linked to requirements)
     - n/a
