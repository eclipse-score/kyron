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
   :version: 3
   :safety: QM
   :security: YES
   :realizes: wp__module_sw_release_note

| **Module Name:** Kyron
| **Release Tag:** v1.0.0
| **Origin Release Tag:** v0.2.1
| **Release Date:** the date of the GitHub release

Overview
^^^^^^^^

This document lists the changes in Kyron v1.0.0 compared with the origin release v0.2.1.
It fixes two lost or wrong wake-ups of a ``JoinHandle``: a handle moved to another task, and a
safety task error awaited through a waker of another executor. It completes the architecture
with dynamic views and interfaces, adds component requirements for the remaining runtime
areas, raises the unit test coverage and removes an unused dependency from the product. The
public API is unchanged. Updating is recommended for all users.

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

- **Architecture:** the runtime and the foundation have static, dynamic and interface views.
  The dynamic views cover the task life cycle, the I/O wait and wake-up, the safety worker
  error handling and the task queues (#204).
- **Component requirements:** ten requirements for the runtime areas that the component
  integration tests exercise: sleep, SPSC and broadcast channels, dedicated worker affinity,
  worker thread parameters, reusable spawn, TCP, UDP, the safety API and the safety worker
  error handling. Six have no platform parent yet, which the module safety plan records as a
  deviation. Test cases linked to requirements go from 103 to 311 of 340 (#207).
- **Unit test coverage:** the coverage scope is the released element (``kyron``,
  ``kyron-foundation``, ``kyron-macros``); test support code is no longer counted (#254).
  ``kyron-macros`` has unit tests of the ``#[kyron::main]`` expansion (#255), and the public
  runtime and safety API is unit-tested on a real runtime with async, dedicated and safety
  workers (#258). The line coverage gate goes from 72% to 86%.

Bug Fixes
---------

- **JoinHandle wake-up:** a ``JoinHandle`` registers the waker of every poll. Before, it kept
  the waker of its first poll, so a handle moved to another task after a ``Pending`` poll
  woke the first task and the new owner was never woken (#215, closes #39).
- **Safety worker:** when a safety task finishes with an error and its ``JoinHandle`` is
  awaited through a waker not created by the runtime (for example ``FuturesUnordered``,
  ``join_all`` over more than 30 handles, or another executor), that waker is woken through
  its own implementation and a warning is logged. Before, the waker was read as a Kyron task
  and the worker that completed the task could crash (#259).
- **``#[kyron::main]``:** a setting that must be an integer literal (``task_queue_size``,
  ``worker_threads``, ``safety_worker_task_queue_size``, ``priority``) but is given as another
  expression is reported as a compile error on that expression. Before, the macro panicked
  (#255).

Other changes by Label
----------------------

- **ci:** the shared Rust setup action no longer checks out the repository a second time,
  which failed with two authorization headers, and the gitlint workflow is removed (#214).
- **ci:** the unit test coverage gate is 86% (#254, #255, #258).
- **dependencies:** ``kyron-foundation`` no longer lists ``tracing_subscriber`` in its Bazel
  dependencies: it never used it, and it brought ``serde_json`` and ten other crates into
  the product SBOM. ``serde_json`` in ``Cargo.lock`` is updated to 1.0.157
  (RUSTSEC-2026-0649, -0650, -0659) (#260).
- **repository:** a ``CODEOWNERS`` file assigns the reviewers (#192).

Compatibility
^^^^^^^^^^^^^

- **Public API:** unchanged since v0.2.1.
- **Behaviour:**

  - A ``JoinHandle`` wakes the task that polled it last (#215).
  - The ``SafetyWorker`` wake-up for a safety task error applies only when the
    ``JoinHandle`` is awaited with a waker of the runtime. Otherwise the error reaches the
    awaiting task through the regular wake-up, and a warning is logged (#259).

- **Dependencies:** the product no longer depends on ``tracing_subscriber``. Applications
  choose and install their ``tracing`` subscriber, as before. Rust 1.90.0 for Cargo builds and
  for Bazel builds without a platform configuration; the platform configurations use the
  Ferrocene toolchains.

Performed Verification
^^^^^^^^^^^^^^^^^^^^^^

This release note is based on the verification documented in the module verification report
:need:`doc__kyron_verification_report`. The release run also runs the unit tests on QNX 8
(x86_64, aarch64). Its results are attached to the GitHub release: coverage archive with the
unit test results, component integration test results, Miri report, static analysis report,
vulnerability scan results, SBOM and the documentation.

Known Issues
------------

- **Safety wake-up through foreign wakers:** a ``JoinHandle`` of a safety task that is
  awaited through a waker not created by the runtime does not get the ``SafetyWorker``
  wake-up on an error. Await such handles directly from a task.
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
   needed. If a target of yours uses ``tracing_subscriber``, it must list
   ``@score_crates//:tracing_subscriber`` in its own ``deps``, as Bazel already requires.
2. **Cargo users:** no change to the dependencies. Kyron needs Rust 1.87.0 or newer; it is
   tested with 1.90.0.
3. **Safety API users:** if you await safety ``JoinHandle`` values through combinators such
   as ``FuturesUnordered`` or ``join_all``, await them directly from a task to keep the
   ``SafetyWorker`` wake-up on errors.

For any questions or support, please contact the *Project lead* or raise an issue/discussion.
