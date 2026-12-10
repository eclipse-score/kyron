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

.. _kyron_release_note:

Kyron Release Note
==================

.. document:: Kyron Release Note
   :id: doc__kyron_release_note
   :status: valid
   :version: 4
   :safety: QM
   :security: YES
   :realizes: wp__module_sw_release_note

| **Module Name:** Kyron
| **Release Tag:** v1.0.1
| **Origin Release Tag:** v1.0.0
| **Release Date:** the date of the GitHub release

Overview
^^^^^^^^

This document lists the changes in Kyron v1.0.1 compared with the origin release v1.0.0.
It is a documentation release: the module verification report is declared as the module's
verification report work product, so that tools looking for it find it. The source code, the
public API and the behaviour are unchanged. Updating is optional.

Disclaimer
----------

This release note does not "release for production", as it does not come with a safety
argumentation and a performed safety assessment. The work products are created with care
according to a process satisfying standards, but the project, being a non-profit and open
source organization, cannot take over any liability for their content.

Changes to the Module
^^^^^^^^^^^^^^^^^^^^^

New Features
------------

None.

Improvements
------------

- **Module verification report:** the report is a ``mod_ver_report`` Need with the ID
  ``mod_vrep__kyron__report``, status ``valid`` and ``applies_to_module_version`` v1.0, like
  the reports of the other modules. Before, it was a generic document Need, so the
  verification overview of the platform did not find it. The module safety plan, the module
  security plan and this release note reference the new ID (#262).

Bug Fixes
---------

None.

Other changes by Label
----------------------

None.

Compatibility
^^^^^^^^^^^^^

- **Public API:** unchanged since v1.0.0.
- **Behaviour:** unchanged since v1.0.0.
- **Dependencies:** unchanged since v1.0.0.
- **Documentation:** links to the old Need ID ``doc__kyron_verification_report`` must use
  ``mod_vrep__kyron__report``.

Performed Verification
^^^^^^^^^^^^^^^^^^^^^^

This release note is based on the verification documented in the module verification report
:need:`mod_vrep__kyron__report`. The release run also runs the unit tests on QNX 8
(x86_64, aarch64). Its results are attached to the GitHub release: coverage archive with the
unit test results, component integration test results, Miri report, static analysis report,
vulnerability scan results, SBOM and the documentation.

Known Issues
------------

- **Safety spawn after a safety error:** a task that awaited a failed safety task continues
  on the safety worker. If that task then calls a ``safety::spawn*`` function, the call fails
  with the non-recoverable error "Cannot do safety spawn on dedicated worker", because the
  safety worker counts as a dedicated worker. Spawn further safety tasks from a task that
  stays on the async workers.

Other known issues are tracked in the
`Kyron issue tracker <https://github.com/eclipse-score/kyron/issues>`_.

Known Vulnerabilities
---------------------

- **RUSTSEC-2026-0574 to RUSTSEC-2026-0582 (heapless 0.7.17):** ``heapless`` reaches the
  product only through ``score_crates`` ``iceoryx2-cal-qnx8`` and the default features of
  ``postcard`` 1.1.3. ``iceoryx2-cal`` calls only ``postcard::to_allocvec`` and
  ``postcard::from_bytes``, which use none of the affected ``heapless`` types, and Kyron does
  not use ``heapless``. The advisories are ignored with this justification in
  ``osv-scanner.toml`` until 2027-02-28; the fix is requested in ``score_crates``.

Upgrade Instructions
^^^^^^^^^^^^^^^^^^^^

1. **Bazel users:** update ``bazel_dep(name = "score_kyron", ...)``. No code changes are
   needed.
2. **Cargo users:** no change to the dependencies.

For any questions or support, please contact the *Project lead* or raise an issue/discussion.
